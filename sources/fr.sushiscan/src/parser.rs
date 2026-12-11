//! Pure URL, filter, metadata, chapter, and page parsing for SushiScan.

use aidoku::{
    Chapter, DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer,
    alloc::{format, string::String, vec::Vec},
};
use common::{
    chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc},
    date::parse_french_date,
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
    themes::mangathemesia::{
        MangaThemesiaCatalogParams, build_catalog_url, extract_ts_reader_images,
    },
};

pub const BASE_URL: &str = "https://sushiscan.net";
pub const SITE_NAME: &str = "SushiScan";
const CATALOG_DIR: &str = "catalogue";

#[derive(Debug, Default)]
pub struct SearchParams {
    pub order: Option<String>,
    pub status: Option<String>,
    pub manga_type: Option<String>,
    pub genres: Vec<String>,
}

/// Maps Aidoku [FilterValue] items to SushiScan query parameters.
pub fn collect_search_params(filters: &[FilterValue]) -> SearchParams {
    let mut out = SearchParams::default();
    for filter in filters {
        match filter {
            FilterValue::Sort { index, .. } => {
                let ord = match index {
                    0 => "popular",
                    1 => "update",
                    2 => "latest",
                    3 => "title",
                    4 => "titlereverse",
                    _ => "popular",
                };
                out.order = Some(String::from(ord));
            }
            FilterValue::Select { id, value } if !value.is_empty() => {
                if id == "status" {
                    out.status = Some(value.clone());
                } else if id == "type" {
                    out.manga_type = Some(value.clone());
                }
            }
            FilterValue::MultiSelect { id, included, .. } if id == "genre" => {
                out.genres.extend(included.iter().cloned());
            }
            _ => {}
        }
    }
    out
}

/// Builds a SushiScan catalog/search URL.
pub fn build_search_url(query: Option<&str>, page: i32, params: &SearchParams) -> String {
    let cfg = MangaThemesiaCatalogParams {
        page,
        query,
        order: params.order.as_deref(),
        status: params.status.as_deref(),
        manga_type: params.manga_type.as_deref(),
        genres: &params.genres,
    };
    build_catalog_url(BASE_URL, CATALOG_DIR, &cfg)
}

/// Builds a listing URL from an Aidoku listing identifier.
pub fn build_listing_url(listing_id: &str, page: i32) -> String {
    let order = match listing_id {
        "update" => "update",
        "latest" => "latest",
        _ => "popular",
    };
    let params = SearchParams {
        order: Some(String::from(order)),
        ..Default::default()
    };
    build_search_url(None, page, &params)
}

/// Normalizes a SushiScan series or chapter URL into a relative `/.../` key.
pub fn normalize_key(href: &str) -> String {
    let stripped = href
        .trim()
        .strip_prefix(BASE_URL)
        .or_else(|| href.trim().strip_prefix("https://sushiscan.fr"))
        .unwrap_or(href.trim());
    let path = stripped.split(['?', '#']).next().unwrap_or(stripped);
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() {
        String::from("/")
    } else {
        format!("/{trimmed}/")
    }
}

/// Builds a [Manga] summary entry from card attributes.
pub fn build_card_manga(href: &str, title: &str, cover: Option<String>) -> Option<Manga> {
    let clean_title = normalize_whitespace(&decode_html_entities(title));
    if clean_title.is_empty() {
        return None;
    }
    let key = normalize_key(href);
    if key == "/" {
        return None;
    }
    let url = join_url(BASE_URL, &key);
    Some(Manga {
        key,
        title: clean_title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(url),
        ..Default::default()
    })
}

/// Applies parsed metadata key-value rows (`table.infotable` / `.imptdt`) onto a [Manga].
pub fn apply_metadata_rows(manga: &mut Manga, rows: &[(String, String)], genres: Vec<String>) {
    let mut manga_type = String::new();
    for (label, val) in rows {
        let key = label.trim().to_lowercase();
        let value = normalize_whitespace(&decode_html_entities(val));
        if value.is_empty() || value == "-" {
            continue;
        }
        if key.contains("statut") || key.contains("status") {
            manga.status = parse_french_status(&value);
        } else if key.contains("auteur") || key.contains("author") {
            manga.authors = Some(split_people(&value));
        } else if key.contains("artiste") || key.contains("dessin") || key.contains("artist") {
            manga.artists = Some(split_people(&value));
        } else if key.contains("type") {
            manga_type = value;
        }
    }
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }
    let clean_genres: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    manga.content_rating = infer_content_rating(&clean_genres);
    manga.viewer = infer_viewer(&manga_type);
    if !clean_genres.is_empty() {
        manga.tags = Some(clean_genres);
    }
}

fn split_people(raw: &str) -> Vec<String> {
    raw.split([',', '/'])
        .map(normalize_whitespace)
        .filter(|p| !p.is_empty())
        .collect()
}

fn infer_viewer(manga_type: &str) -> Viewer {
    let lower = manga_type.to_lowercase();
    if lower.contains("manhwa") || lower.contains("manhua") || lower.contains("webtoon") {
        Viewer::Webtoon
    } else if lower.contains("bd") || lower.contains("comic") {
        Viewer::LeftToRight
    } else {
        Viewer::RightToLeft
    }
}

fn extract_chapter_subtitle(label: &str) -> Option<String> {
    let (_, rest) = label.split_once(" - ")?;
    let clean = normalize_whitespace(rest);
    if clean.is_empty() { None } else { Some(clean) }
}

/// Builds a [Chapter] from SushiScan chapter row strings and sorts a list cleanly.
pub fn build_chapter(href: &str, raw_name: &str, raw_date: Option<&str>, now_ts: i64) -> Option<Chapter> {
    let key = normalize_key(href);
    if key == "/" {
        return None;
    }
    let clean_name = normalize_whitespace(&decode_html_entities(raw_name));
    let chapter_number = parse_chapter_number(&clean_name);
    let volume_number = parse_volume_number(&clean_name);
    let title = if chapter_number.is_none() && volume_number.is_none() {
        Some(clean_name)
    } else {
        extract_chapter_subtitle(&clean_name)
    };
    let date_uploaded = raw_date.and_then(|d| parse_french_date(d, Some(now_ts)));
    Some(Chapter {
        key: key.clone(),
        title,
        chapter_number,
        volume_number,
        date_uploaded,
        url: Some(join_url(BASE_URL, &key)),
        ..Default::default()
    })
}

/// Sorts parsed chapters in descending order.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}

/// Extracts ordered chapter page URLs from SushiScan `ts_reader.run(...)` or fallback attributes.
pub fn extract_page_urls(html: &str, fallback_imgs: &[String]) -> Vec<String> {
    let reader_urls = extract_ts_reader_images(html);
    let raw = if reader_urls.is_empty() {
        fallback_imgs.to_vec()
    } else {
        reader_urls
    };
    raw.into_iter()
        .filter(|u| {
            let trimmed = u.trim();
            !trimmed.is_empty() && !trimmed.starts_with("data:")
        })
        .map(|u| join_url(BASE_URL, u.trim()))
        .collect()
}

/// Resolves a SushiScan deep link URL into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let key = normalize_key(url);
    if key.starts_with("/catalogue/") && key.len() > "/catalogue/".len() {
        return Some(DeepLinkResult::Manga { key });
    }
    None
}
