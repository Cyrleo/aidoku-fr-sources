//! Pure URL builders, metadata/chapter/page parsers, and deep-link handlers for Lelscan-VF.

use aidoku::{
    Chapter, DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use common::{
    chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc},
    date::parse_french_date,
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
    themes::fuzzydoodle::{build_search_url as fd_search_url, extract_chapter_key, extract_manga_slug},
};

pub const BASE_URL: &str = "https://www.lelscanfr.com";
pub const SITE_NAME: &str = "Lelscan-VF";

#[derive(Debug, Default)]
pub struct SearchParams {
    pub manga_type: Option<String>,
    pub status: Option<String>,
    pub genres: Vec<String>,
}

/// Maps Aidoku filter values to Lelscan-VF `/manga` query parameters.
pub fn collect_search_params(filters: &[FilterValue]) -> SearchParams {
    let mut out = SearchParams::default();
    for filter in filters {
        match filter {
            FilterValue::Select { id, value } if !value.is_empty() => {
                if id == "type" {
                    out.manga_type = Some(value.clone());
                } else if id == "status" {
                    out.status = Some(value.clone());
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

/// Builds a Lelscan-VF `/manga` catalog/search URL.
pub fn build_catalog_url(query: Option<&str>, page: i32, params: &SearchParams) -> String {
    fd_search_url(
        BASE_URL,
        page,
        query,
        params.manga_type.as_deref(),
        params.status.as_deref(),
        &params.genres,
    )
}

/// Builds a listing URL (`latest` on homepage or `popular` on `/manga`).
pub fn build_listing_url(listing_id: &str, page: i32) -> String {
    let p = if page > 1 { page } else { 1 };
    if listing_id == "latest" {
        if p > 1 {
            format!("{BASE_URL}/?page={p}")
        } else {
            format!("{BASE_URL}/")
        }
    } else if p > 1 {
        format!("{BASE_URL}/manga?page={p}")
    } else {
        format!("{BASE_URL}/manga")
    }
}

/// Strips trailing `[Manga]` / `[Manhwa]` tags from Lelscan-VF H1 titles.
pub fn clean_series_title(raw: &str) -> String {
    let clean = normalize_whitespace(&decode_html_entities(raw));
    if let Some(idx) = clean.rfind('[')
        && clean.ends_with(']')
    {
        return clean[..idx].trim().to_string();
    }
    clean
}

/// Builds a [Manga] summary entry from card attributes, filtering out `/manga/random`.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let slug = extract_manga_slug(href)?;
    let title = clean_series_title(raw_title);
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: slug.clone(),
        title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(format!("{BASE_URL}/manga/{slug}")),
        ..Default::default()
    })
}

/// Applies scraped series metadata, synopsis, alternative titles, and genres onto a [Manga].
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    infos: &[(String, String)],
    synopsis: Option<&str>,
    alt_title: Option<&str>,
    genres: Vec<String>,
) {
    if let Some(t) = title {
        let clean = clean_series_title(t);
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(c) = cover.filter(|s| !s.trim().is_empty()) {
        manga.cover = Some(join_url(BASE_URL, c));
    }

    let mut manga_type = String::new();
    for (label, raw_val) in infos {
        let key = label.trim().to_lowercase();
        let val = normalize_whitespace(&decode_html_entities(raw_val));
        if val.is_empty() || val == "-" {
            continue;
        }
        if key.contains("statut") || key.contains("status") {
            manga.status = parse_french_status(&val);
        } else if key.contains("auteur") || key.contains("author") {
            manga.authors = Some(split_people(&val));
        } else if key.contains("artiste") || key.contains("artist") {
            manga.artists = Some(split_people(&val));
        } else if key.contains("type") {
            manga_type = val;
        }
    }
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }

    let mut desc_parts: Vec<String> = Vec::new();
    if let Some(s) = synopsis {
        let clean_syn = normalize_whitespace(&decode_html_entities(s));
        if !clean_syn.is_empty() {
            desc_parts.push(clean_syn);
        }
    }
    if let Some(alt) = alt_title {
        let clean_alt = normalize_whitespace(&decode_html_entities(alt));
        if !clean_alt.is_empty() && clean_alt != "-" {
            desc_parts.push(format!("Titre alternatif: {clean_alt}"));
        }
    }
    if !desc_parts.is_empty() {
        manga.description = Some(desc_parts.join("\n\n"));
    }

    let mut tags: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    if !manga_type.is_empty() && !tags.iter().any(|t| t.eq_ignore_ascii_case(&manga_type)) {
        tags.push(manga_type.clone());
    }
    manga.content_rating = infer_content_rating(&tags);
    manga.viewer = infer_viewer(&manga_type);
    if !tags.is_empty() {
        manga.tags = Some(tags);
    }
    manga.url = Some(format!("{BASE_URL}/manga/{}", manga.key));
}

fn split_people(raw: &str) -> Vec<String> {
    raw.split([',', '/'])
        .map(normalize_whitespace)
        .filter(|s| !s.is_empty())
        .collect()
}

fn infer_viewer(manga_type: &str) -> Viewer {
    let lower = manga_type.to_lowercase();
    if lower.contains("manhwa") || lower.contains("manhua") || lower.contains("webtoon") {
        Viewer::Webtoon
    } else if lower.contains("bande") || lower.contains("bd") || lower.contains("comic") {
        Viewer::LeftToRight
    } else {
        Viewer::RightToLeft
    }
}

/// Builds a [Chapter] from a `div#chapters-list > a` entry.
pub fn build_chapter(href: &str, raw_name: &str, raw_date: Option<&str>, now_ts: i64) -> Option<Chapter> {
    let key = extract_chapter_key(href)?;
    let clean_name = normalize_whitespace(&decode_html_entities(raw_name));
    let chapter_number = parse_chapter_number(&clean_name);
    let volume_number = parse_volume_number(&clean_name);
    let title = if chapter_number.is_none() && volume_number.is_none() {
        Some(clean_name)
    } else {
        clean_name
            .split_once(" - ")
            .map(|(_, rest)| normalize_whitespace(rest))
            .filter(|s| !s.is_empty())
    };
    let date_uploaded = raw_date.and_then(|d| parse_french_date(d, Some(now_ts)));

    Some(Chapter {
        key: key.clone(),
        title,
        chapter_number,
        volume_number,
        date_uploaded,
        url: Some(format!("{BASE_URL}/manga/{key}")),
        ..Default::default()
    })
}

/// Sorts chapters descending cleanly.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}

/// Normalizes ordered chapter image attributes (`data-src` first, then `src`).
pub fn normalize_page_urls(raw_attrs: &[Option<String>]) -> Vec<String> {
    raw_attrs
        .iter()
        .flatten()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
        .map(|s| join_url(BASE_URL, s))
        .collect()
}

/// Resolves a Lelscan-VF series URL into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.starts_with(BASE_URL) && !url.starts_with("https://lelscanfr.com") {
        return None;
    }
    let slug = extract_manga_slug(url)?;
    Some(DeepLinkResult::Manga { key: slug })
}
