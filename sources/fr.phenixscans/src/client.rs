//! Aidoku HTTP adapter for PhenixScans REST API with configurable domain settings.

use crate::parser::{
    EndpointConfig, SITE_NAME, build_search_url, parse_chapter_pages_json,
    parse_details_and_chapters_json, parse_latest_json, parse_search_json, parse_top_json,
    resolve_endpoints,
};
use aidoku::{
    AidokuError, Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{String, Vec, format},
    imports::defaults::defaults_get,
};
use common::http::{get_request, send_string};

pub fn active_endpoints() -> EndpointConfig {
    let base = defaults_get::<String>("baseUrl");
    let api = defaults_get::<String>("apiBaseUrl");
    resolve_endpoints(base.as_deref(), api.as_deref())
}

fn fetch_api_string(url: &str, cfg: &EndpointConfig) -> Result<String> {
    let referer = format!("{}/", cfg.base_url);
    let mut req = get_request(url, Some(&referer))?;
    req.set_header("Accept", "application/json, text/plain, */*");
    send_string(req, SITE_NAME)
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let cfg = active_endpoints();
    let url = build_search_url(&cfg, query.as_deref(), page, &filters);
    let raw = fetch_api_string(&url, &cfg)?;
    parse_search_json(&raw, &cfg).map_err(AidokuError::message)
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    let cfg = active_endpoints();
    if listing_id == "latest" {
        let p = if page > 0 { page } else { 1 };
        let url = format!("{}/front/homepage?page={p}&section=latest&limit=12", cfg.api_base_url);
        let raw = fetch_api_string(&url, &cfg)?;
        return parse_latest_json(&raw, &cfg).map_err(AidokuError::message);
    }
    let url = format!("{}/front/homepage?section=top", cfg.api_base_url);
    let raw = fetch_api_string(&url, &cfg)?;
    parse_top_json(&raw, &cfg).map_err(AidokuError::message)
}

pub fn fetch_manga_update(
    manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let cfg = active_endpoints();
    let slug = manga.key.trim().trim_matches('/');
    let url = format!("{}/front/manga/{slug}", cfg.api_base_url);
    let raw = fetch_api_string(&url, &cfg)?;
    parse_details_and_chapters_json(&raw, &cfg, manga, needs_details, needs_chapters)
        .map_err(AidokuError::message)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let cfg = active_endpoints();
    let Some((slug, ch_num)) = chapter.key.rsplit_once('/') else {
        return Ok(Vec::new());
    };
    let url = format!(
        "{}/front/manga/{slug}/chapter/{ch_num}",
        cfg.api_base_url
    );
    let raw = fetch_api_string(&url, &cfg)?;
    let urls = parse_chapter_pages_json(&raw, &cfg).map_err(AidokuError::message)?;
    Ok(urls
        .into_iter()
        .map(|img| Page {
            content: PageContent::url(img),
            ..Default::default()
        })
        .collect())
}
