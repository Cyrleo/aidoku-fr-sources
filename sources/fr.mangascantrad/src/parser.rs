//! Pure URL builders, slug extractors, card builders, and deep links for Manga-Scantrad.

pub use crate::details::{apply_details, build_chapter, finalize_chapters};

use aidoku::{
    DeepLinkResult, FilterValue, Manga,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::encode_uri_component,
};
use common::text::{decode_html_entities, join_url, normalize_whitespace};

pub const BASE_URL: &str = "https://manga-scantrad.com";
pub const SITE_NAME: &str = "Manga-Scantrad";

fn path_segments(href: &str) -> Vec<&str> {
    let trimmed = href.trim();
    let path = if let Some(pos) = trimmed.find("://") {
        let rest = &trimmed[pos + 3..];
        rest.find('/').map(|idx| &rest[idx..]).unwrap_or("")
    } else {
        trimmed
    };
    let clean = path.split(['?', '#']).next().unwrap_or(path);
    clean.split('/').filter(|s| !s.is_empty()).collect()
}

/// Extracts `<slug>` from `/manga/<slug>/`, ignoring `/manga/feed/` or pagination paths.
pub fn normalize_slug(href_or_key: &str) -> Option<String> {
    let segs = path_segments(href_or_key);
    if let Some(idx) = segs.iter().position(|&s| s == "manga") {
        let slug = segs.get(idx + 1).copied()?;
        if slug.is_empty() || matches!(slug, "feed" | "page") {
            return None;
        }
        return Some(slug.to_string());
    }
    if segs.len() == 1 && !matches!(segs[0], "feed" | "page" | "manga") {
        return Some(segs[0].to_string());
    }
    None
}

/// Extracts `<slug>/<chapter>` from `/manga/<slug>/<chapter>/`.
pub fn extract_chapter_key(href: &str) -> Option<String> {
    let segs = path_segments(href);
    let idx = segs.iter().position(|&s| s == "manga")?;
    let slug = segs.get(idx + 1).copied()?;
    let chapter = segs.get(idx + 2).copied()?;
    if slug.is_empty() || chapter.is_empty() || matches!(slug, "feed" | "page") {
        return None;
    }
    Some(format!("{slug}/{chapter}"))
}

fn map_sort_order(filters: &[FilterValue]) -> &'static str {
    for filter in filters {
        if let FilterValue::Sort { index, .. } = filter {
            return match index {
                1 => "views",
                2 => "new-manga",
                3 => "rating",
                4 => "alphabet",
                _ => "latest",
            };
        }
    }
    "latest"
}

fn extract_genre(filters: &[FilterValue]) -> Option<String> {
    for filter in filters {
        if let FilterValue::Select { id, value } = filter
            && id == "genre"
            && !value.is_empty()
        {
            return Some(value.clone());
        }
    }
    None
}

/// Builds a Manga-Scantrad search, genre, or catalog URL.
pub fn build_catalog_url(query: Option<&str>, page: i32, filters: &[FilterValue]) -> String {
    let p = if page > 1 { page } else { 1 };
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        let encoded = encode_uri_component(q);
        return if p > 1 {
            format!("{BASE_URL}/page/{p}/?s={encoded}&post_type=wp-manga")
        } else {
            format!("{BASE_URL}/?s={encoded}&post_type=wp-manga")
        };
    }

    let order = map_sort_order(filters);
    if let Some(genre) = extract_genre(filters) {
        return if p > 1 {
            format!("{BASE_URL}/manga-genre/{genre}/page/{p}/?m_orderby={order}")
        } else {
            format!("{BASE_URL}/manga-genre/{genre}/?m_orderby={order}")
        };
    }

    if p > 1 {
        format!("{BASE_URL}/manga/page/{p}/?m_orderby={order}")
    } else {
        format!("{BASE_URL}/manga/?m_orderby={order}")
    }
}

/// Builds a listing URL (`latest`, `popular`, or `new`).
pub fn build_listing_url(listing_id: &str, page: i32) -> String {
    let order = match listing_id {
        "popular" => "views",
        "new" => "new-manga",
        _ => "latest",
    };
    if page > 1 {
        format!("{BASE_URL}/manga/page/{page}/?m_orderby={order}")
    } else {
        format!("{BASE_URL}/manga/?m_orderby={order}")
    }
}

/// Builds a [Manga] summary entry from a Madara catalog or search card.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let slug = normalize_slug(href)?;
    let title = normalize_whitespace(&decode_html_entities(raw_title));
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: slug.clone(),
        title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(format!("{BASE_URL}/manga/{slug}/")),
        ..Default::default()
    })
}

/// Resolves a Manga-Scantrad series deep link URL into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.contains("manga-scantrad.com/") {
        return None;
    }
    let slug = normalize_slug(url)?;
    Some(DeepLinkResult::Manga { key: slug })
}
