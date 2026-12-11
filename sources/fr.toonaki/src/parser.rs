//! Pure URL routing, series slug validation, and card builders for Toonaki.

pub use crate::details::{
    apply_jsonld_details, build_chapter, extract_reader_pages, finalize_chapters,
};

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

pub const BASE_URL: &str = "https://toonaki.com";
pub const LANG_BASE_URL: &str = "https://toonaki.com/fr";
pub const SITE_NAME: &str = "Toonaki";

/// Builds the Toonaki URL for a search query or filter selection.
pub fn build_search_url(query: Option<&str>, filters: &[FilterValue]) -> String {
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        return format!("{LANG_BASE_URL}/search?q={}", encode_uri_component(q));
    }

    let mut genre = None;
    let mut origine = None;
    for filter in filters {
        if let FilterValue::Select { id, value } = filter
            && !value.is_empty()
        {
            if id == "genre" {
                genre = Some(value.clone());
            } else if id == "origine" {
                origine = Some(value.clone());
            }
        }
    }

    if let Some(g) = genre {
        format!("{LANG_BASE_URL}/genre/{g}")
    } else if let Some(o) = origine {
        format!("{LANG_BASE_URL}/origine/{o}")
    } else {
        format!("{LANG_BASE_URL}/tops")
    }
}

/// Builds the Toonaki URL for a listing tab (`tops` or `updates`).
pub fn build_listing_url(listing_id: &str) -> String {
    if listing_id == "updates" {
        format!("{LANG_BASE_URL}/updates")
    } else {
        format!("{LANG_BASE_URL}/tops")
    }
}

fn clean_fr_segments(href: &str) -> Vec<&str> {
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

fn is_series_slug(slug: &str) -> bool {
    let Some((prefix, suffix)) = slug.rsplit_once('-') else {
        return false;
    };
    !prefix.is_empty() && !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit())
}

/// Extracts `<slug>-<id>` from `/fr/<slug>-<id>`, rejecting chapters, blogs, and genres.
pub fn extract_series_slug(href: &str) -> Option<String> {
    let segs = clean_fr_segments(href);
    if segs.len() != 2 || segs[0] != "fr" || !is_series_slug(segs[1]) {
        return None;
    }
    Some(segs[1].to_string())
}

/// Extracts `<slug>-<id>/<chapter>` from `/fr/<slug>-<id>/<chapter>`.
pub fn extract_chapter_key(href: &str) -> Option<String> {
    let segs = clean_fr_segments(href);
    if segs.len() != 3 || segs[0] != "fr" || !is_series_slug(segs[1]) {
        return None;
    }
    if segs[2].parse::<f32>().is_err() {
        return None;
    }
    Some(format!("{}/{}", segs[1], segs[2]))
}

/// Builds a deduplicated [Manga] card from a series anchor, title, and cover image.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let slug = extract_series_slug(href)?;
    let title = normalize_whitespace(&decode_html_entities(raw_title));
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: slug.clone(),
        title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(format!("{LANG_BASE_URL}/{slug}")),
        ..Default::default()
    })
}

/// Resolves a Toonaki series deep link URL into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.starts_with(BASE_URL) {
        return None;
    }
    let slug = extract_series_slug(url)?;
    Some(DeepLinkResult::Manga { key: slug })
}
