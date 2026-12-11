//! Pure parsing and URL builders for WordPress MangaThemesia sites.

use crate::text::extract_balanced_json;
use aidoku::{
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::QueryParameters,
};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
struct TsReaderPayload {
    #[serde(default)]
    sources: Vec<TsReaderSource>,
}

#[derive(Debug, Clone, Deserialize)]
struct TsReaderSource {
    #[serde(default)]
    images: Vec<String>,
}

/// Filter and pagination parameters for a MangaThemesia catalog query.
#[derive(Debug, Clone, Default)]
pub struct MangaThemesiaCatalogParams<'a> {
    pub page: i32,
    pub query: Option<&'a str>,
    pub order: Option<&'a str>,
    pub status: Option<&'a str>,
    pub manga_type: Option<&'a str>,
    pub genres: &'a [String],
}

/// Extracts ordered page image URLs from an HTML script containing `ts_reader.run(...)`.
pub fn extract_ts_reader_images(script_or_html: &str) -> Vec<String> {
    let Some(json_slice) = extract_balanced_json(script_or_html, "ts_reader.run(") else {
        return Vec::new();
    };
    let Ok(payload) = serde_json::from_str::<TsReaderPayload>(json_slice) else {
        return Vec::new();
    };

    for source in payload.sources {
        let images: Vec<String> = source
            .images
            .into_iter()
            .map(|url| url.trim().to_string())
            .filter(|url| !url.is_empty())
            .collect();
        if !images.is_empty() {
            return images;
        }
    }
    Vec::new()
}

/// Builds a MangaThemesia catalog/search URL with pagination, sort, and filters.
pub fn build_catalog_url(
    base_url: &str,
    directory: &str,
    params: &MangaThemesiaCatalogParams<'_>,
) -> String {
    let mut qs = QueryParameters::new();
    let effective_page = if params.page > 0 { params.page } else { 1 };
    qs.push("page", Some(&effective_page.to_string()));

    if let Some(q) = params.query.map(str::trim).filter(|q| !q.is_empty()) {
        qs.push("title", Some(q));
    }
    if let Some(ord) = params.order.map(str::trim).filter(|v| !v.is_empty()) {
        qs.push("order", Some(ord));
    }
    if let Some(st) = params.status.map(str::trim).filter(|v| !v.is_empty()) {
        qs.push("status", Some(st));
    }
    if let Some(ty) = params.manga_type.map(str::trim).filter(|v| !v.is_empty()) {
        qs.push("type", Some(ty));
    }
    for genre in params.genres {
        let trimmed = genre.trim();
        if !trimmed.is_empty() {
            qs.push("genre[]", Some(trimmed));
        }
    }

    let base = base_url.trim_end_matches('/');
    let dir = directory.trim_matches('/');
    if dir.is_empty() {
        format!("{base}/?{qs}")
    } else {
        format!("{base}/{dir}/?{qs}")
    }
}
