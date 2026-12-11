//! Pure URL builders, metadata cleaners, and deep-link handlers for WEBTOON FR.

pub use crate::episodes::parse_episodes_json;

use aidoku::{
    ContentRating, DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::encode_uri_component,
};
use common::text::{decode_html_entities, join_url, normalize_whitespace};

pub const BASE_URL: &str = "https://www.webtoons.com";
pub const MOBILE_BASE_URL: &str = "https://m.webtoons.com";
pub const IMAGE_CDN_BASE: &str = "https://webtoon-phinf.pstatic.net";
pub const SITE_NAME: &str = "WEBTOON FR";

/// Extracts the numeric `title_no` query parameter from a WEBTOON URL or key.
pub fn extract_title_no(url_or_key: &str) -> Option<String> {
    let idx = url_or_key.find("title_no=")?;
    let tail = &url_or_key[idx + "title_no=".len()..];
    let digits: String = tail.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

/// Normalizes a WEBTOON FR series URL into a path key (`/fr/.../list?title_no=...`).
pub fn normalize_series_key(href: &str) -> Option<String> {
    let trimmed = href.trim();
    let path = trimmed
        .strip_prefix(BASE_URL)
        .or_else(|| trimmed.strip_prefix(MOBILE_BASE_URL))
        .unwrap_or(trimmed);
    let clean = path.split('#').next().unwrap_or(path);
    if !clean.starts_with("/fr/") || extract_title_no(clean).is_none() {
        return None;
    }
    Some(clean.to_string())
}

/// Builds the WEBTOON FR `/fr/genres?sortOrder=...` catalog URL.
pub fn build_genres_url(sort_order: &str) -> String {
    let sort = if sort_order.is_empty() {
        "MANA"
    } else {
        sort_order
    };
    format!("{BASE_URL}/fr/genres?sortOrder={sort}")
}

/// Maps Aidoku [FilterValue] items to `(sort_order, optional_genre_code)`.
pub fn extract_genre_and_sort(filters: &[FilterValue]) -> (&'static str, Option<String>) {
    let mut sort = "MANA";
    let mut genre = None;
    for filter in filters {
        match filter {
            FilterValue::Sort { index, .. } => {
                sort = match index {
                    1 => "LIKEIT",
                    2 => "UPDATE",
                    _ => "MANA",
                };
            }
            FilterValue::Select { id, value } if id == "genre" && !value.is_empty() => {
                genre = Some(value.clone());
            }
            _ => {}
        }
    }
    (sort, genre)
}

/// Builds the WEBTOON FR keyword search URL.
pub fn build_search_url(query: &str, page: i32) -> String {
    let p = if page > 0 { page } else { 1 };
    format!(
        "{BASE_URL}/fr/search/originals?keyword={}&page={p}",
        encode_uri_component(query.trim())
    )
}

/// Builds the mobile episode API endpoint URL for a series `title_no`.
pub fn build_episodes_api_url(title_no: &str) -> String {
    format!("{MOBILE_BASE_URL}/api/v1/webtoon/{title_no}/episodes?pageSize=99999")
}

/// Builds a [Manga] summary entry from a WEBTOON FR catalog or search card.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let key = normalize_series_key(href)?;
    let title = normalize_whitespace(&decode_html_entities(raw_title));
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: key.clone(),
        title,
        cover: cover.map(|c| join_url(IMAGE_CDN_BASE, &c)).filter(|c| !c.is_empty()),
        url: Some(format!("{BASE_URL}{key}")),
        ..Default::default()
    })
}

/// Cleans the `.author_area` text (stripping `"Info Auteur"` button text and ellipses).
pub fn clean_author_area(raw: &str) -> Vec<String> {
    let cleaned = raw
        .replace("Info Auteur", "")
        .replace("...", "")
        .replace('…', "");
    cleaned
        .split([',', '/'])
        .map(|part| normalize_whitespace(&decode_html_entities(part)))
        .filter(|part| !part.is_empty() && part != "-")
        .collect()
}

/// Populates a [Manga] with desktop WEBTOON FR details.
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    author_area: Option<&str>,
    summary: Option<&str>,
    genres: Vec<String>,
    day_info: Option<&str>,
) {
    if let Some(t) = title {
        let clean = normalize_whitespace(&decode_html_entities(t));
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(c) = cover.filter(|s| !s.trim().is_empty()) {
        manga.cover = Some(join_url(IMAGE_CDN_BASE, c));
    }
    if let Some(raw_auth) = author_area {
        let authors = clean_author_area(raw_auth);
        if !authors.is_empty() {
            manga.authors = Some(authors);
        }
    }

    let mut is_mature = false;
    if let Some(syn) = summary {
        let clean = normalize_whitespace(&decode_html_entities(syn));
        is_mature = clean.to_lowercase().contains("contenu mature");
        if !clean.is_empty() {
            manga.description = Some(clean);
        }
    }

    manga.status = if day_info
        .is_some_and(|d| d.to_lowercase().contains("termin"))
    {
        MangaStatus::Completed
    } else {
        MangaStatus::Ongoing
    };
    manga.content_rating = if is_mature {
        ContentRating::Suggestive
    } else {
        ContentRating::Safe
    };
    manga.viewer = Viewer::Webtoon;

    let clean_genres: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    if !clean_genres.is_empty() {
        manga.tags = Some(clean_genres);
    }
    manga.url = Some(format!("{BASE_URL}{}", manga.key));
}

/// Normalizes `#_imageList img._images` attributes into clean CDN URLs.
pub fn normalize_reader_images(raw_urls: &[String]) -> Vec<String> {
    raw_urls
        .iter()
        .map(|u| u.trim())
        .filter(|u| !u.is_empty() && !u.starts_with("data:") && !u.contains("bg_transparency"))
        .map(|u| join_url(IMAGE_CDN_BASE, u))
        .collect()
}

/// Resolves a WEBTOON FR deep link (`www.webtoons.com/fr/...` or `m.webtoons.com/fr/...`).
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.starts_with(BASE_URL) && !url.starts_with(MOBILE_BASE_URL) {
        return None;
    }
    let key = normalize_series_key(url)?;
    Some(DeepLinkResult::Manga { key })
}
