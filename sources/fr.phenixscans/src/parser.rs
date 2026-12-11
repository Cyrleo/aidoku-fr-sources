//! Pure endpoint resolution, catalog JSON parsing, and URL helpers for PhenixScans.

pub use crate::details::{parse_chapter_pages_json, parse_details_and_chapters_json};

use crate::models::{LatestMangaDto, SearchResultsDto, TopMangaDto};
use aidoku::{
    DeepLinkResult, FilterValue, Manga, MangaPageResult,
    alloc::{
        format,
        string::{String, ToString},
    },
    helpers::uri::QueryParameters,
};
use common::text::{decode_html_entities, join_url, normalize_whitespace};

pub const DEFAULT_BASE_URL: &str = "https://phenix-scans.co";
pub const DEFAULT_API_BASE_URL: &str = "https://api.phenix-scans.co/api";
pub const SITE_NAME: &str = "PhenixScans";

/// Resolved PhenixScans web, API, and media origins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointConfig {
    pub base_url: String,
    pub api_base_url: String,
    pub media_base_url: String,
}

/// Resolves active web/API endpoints from optional user settings.
pub fn resolve_endpoints(base_opt: Option<&str>, api_opt: Option<&str>) -> EndpointConfig {
    let base_url = base_opt
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_BASE_URL)
        .trim_end_matches('/')
        .to_string();

    let api_base_url = api_opt
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_API_BASE_URL)
        .trim_end_matches('/')
        .to_string();

    let media_base_url = api_base_url
        .strip_suffix("/api")
        .unwrap_or(&api_base_url)
        .to_string();

    EndpointConfig {
        base_url,
        api_base_url,
        media_base_url,
    }
}

pub(crate) fn cover_url(cfg: &EndpointConfig, rel: &str) -> Option<String> {
    let clean = rel.trim().trim_start_matches('/');
    if clean.is_empty() {
        None
    } else {
        Some(join_url(&cfg.media_base_url, clean))
    }
}

fn summary_manga(cfg: &EndpointConfig, slug: &str, title: &str, cover_rel: &str) -> Manga {
    let clean_slug = slug.trim().trim_matches('/').to_string();
    Manga {
        key: clean_slug.clone(),
        title: normalize_whitespace(&decode_html_entities(title)),
        cover: cover_url(cfg, cover_rel),
        url: Some(format!("{}/manga/{clean_slug}", cfg.base_url)),
        ..Default::default()
    }
}

/// Builds the PhenixScans search or filtered catalog API URL.
pub fn build_search_url(
    cfg: &EndpointConfig,
    query: Option<&str>,
    page: i32,
    filters: &[FilterValue],
) -> String {
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        let mut qs = QueryParameters::new();
        qs.push("query", Some(q));
        return format!("{}/front/manga/search?{qs}", cfg.api_base_url);
    }

    let mut qs = QueryParameters::new();
    for filter in filters {
        match filter {
            FilterValue::Sort { index, .. } => {
                let sort = match index {
                    1 => "popular",
                    2 => "title",
                    _ => "updatedAt",
                };
                qs.push("sort", Some(sort));
            }
            FilterValue::Select { id, value } if !value.is_empty() => {
                qs.push(id, Some(value));
            }
            _ => {}
        }
    }
    let effective_page = if page > 0 { page } else { 1 };
    qs.push("limit", Some("18"));
    qs.push("page", Some(&effective_page.to_string()));
    format!("{}/front/manga?{qs}", cfg.api_base_url)
}

/// Parses `/front/homepage?section=top` JSON into a [MangaPageResult].
pub fn parse_top_json(
    raw: &str,
    cfg: &EndpointConfig,
) -> core::result::Result<MangaPageResult, &'static str> {
    let dto: TopMangaDto = serde_json::from_str(raw).map_err(|_| "Invalid PhenixScans top JSON")?;
    let entries = dto
        .top
        .into_iter()
        .map(|item| {
            summary_manga(
                cfg,
                &item.slug,
                &item.title,
                item.cover_image.as_deref().unwrap_or_default(),
            )
        })
        .collect();
    Ok(MangaPageResult {
        entries,
        has_next_page: false,
    })
}

/// Parses `/front/homepage?section=latest` JSON into a [MangaPageResult].
pub fn parse_latest_json(
    raw: &str,
    cfg: &EndpointConfig,
) -> core::result::Result<MangaPageResult, &'static str> {
    let dto: LatestMangaDto =
        serde_json::from_str(raw).map_err(|_| "Invalid PhenixScans latest JSON")?;
    let entries = dto
        .latest
        .into_iter()
        .map(|item| summary_manga(cfg, &item.slug, &item.title, &item.cover_image))
        .collect();
    let has_next_page = dto.pagination.current_page < dto.pagination.total_pages;
    Ok(MangaPageResult {
        entries,
        has_next_page,
    })
}

/// Parses `/front/manga` or `/front/manga/search` JSON into a [MangaPageResult].
pub fn parse_search_json(
    raw: &str,
    cfg: &EndpointConfig,
) -> core::result::Result<MangaPageResult, &'static str> {
    let dto: SearchResultsDto =
        serde_json::from_str(raw).map_err(|_| "Invalid PhenixScans search JSON")?;
    let entries = dto
        .mangas
        .into_iter()
        .map(|item| summary_manga(cfg, &item.slug, &item.title, &item.cover_image))
        .collect();
    let has_next_page = dto.pagination.is_some_and(|p| p.page < p.total_pages);
    Ok(MangaPageResult {
        entries,
        has_next_page,
    })
}

/// Resolves a PhenixScans series deep link (`/manga/<slug>`).
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.contains("phenix") {
        return None;
    }
    let path = url.split("://").nth(1)?.split_once('/')?.1;
    let clean = path.split(['?', '#']).next().unwrap_or(path);
    let slug = clean.strip_prefix("manga/")?.trim_matches('/');
    if slug.is_empty() || slug.contains('/') {
        return None;
    }
    Some(DeepLinkResult::Manga {
        key: slug.to_string(),
    })
}
