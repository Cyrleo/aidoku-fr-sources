//! URL builders and ID extractors for Weeb Central (weebcentral.com).

use aidoku::{
    DeepLinkResult,
    alloc::{
        format,
        string::{String, ToString},
    },
    helpers::uri::QueryParameters,
};

pub const BASE_URL: &str = "https://weebcentral.com";
pub const PAGE_LIMIT: usize = 32;

pub fn build_search_url(query: Option<&str>, page: i32, sort: Option<&str>) -> String {
    let offset = usize::try_from(page.saturating_sub(1)).unwrap_or(0) * PAGE_LIMIT;
    let mut qs = QueryParameters::new();
    qs.push("limit", Some(&PAGE_LIMIT.to_string()));
    qs.push("offset", Some(&offset.to_string()));
    let sort_param = match sort.unwrap_or("Popular") {
        "Latest" => "Latest Updates",
        "Alphabetical" => "Alphabetical",
        _ => "Popularity",
    };
    qs.push("sort", Some(sort_param));
    qs.push(
        "order",
        Some(if sort_param == "Alphabetical" {
            "Ascending"
        } else {
            "Descending"
        }),
    );
    qs.push("official", Some("Any"));
    qs.push("anime", Some("Any"));
    qs.push("adult", Some("Any"));
    qs.push("display_mode", Some("Full Display"));
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        qs.push("text", Some(q));
    }
    format!("{BASE_URL}/search/data?{qs}")
}

pub fn build_series_url(series_id: &str) -> String {
    format!("{BASE_URL}/series/{series_id}")
}

pub fn build_chapters_url(series_id: &str) -> String {
    format!("{BASE_URL}/series/{series_id}/full-chapter-list")
}

pub fn build_images_url(chapter_id: &str) -> String {
    format!("{BASE_URL}/chapters/{chapter_id}/images?is_prev=False&current_page=1&reading_style=long_strip")
}

pub fn extract_series_id(href: &str) -> Option<String> {
    let idx = href.find("/series/")?;
    let rest = &href[idx + "/series/".len()..];
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        return None;
    }
    Some(id.to_string())
}

pub fn extract_chapter_id(href: &str) -> Option<String> {
    let idx = href.find("/chapters/")?;
    let rest = &href[idx + "/chapters/".len()..];
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        return None;
    }
    Some(id.to_string())
}

pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let id = extract_series_id(url)?;
    Some(DeepLinkResult::Manga { key: id })
}
