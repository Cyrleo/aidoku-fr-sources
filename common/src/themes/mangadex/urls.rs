//! URL builders and deep link parsing for MangaDex v5 API.

use super::models::{API_BASE_URL, CHAPTER_LIMIT, PAGE_LIMIT, WEB_BASE_URL};
use aidoku::{
    DeepLinkResult,
    alloc::{
        format,
        string::{String, ToString},
    },
    helpers::uri::QueryParameters,
};

pub fn build_search_url(lang: &str, page: i32, query: Option<&str>, sort: Option<&str>) -> String {
    let offset = usize::try_from(page.saturating_sub(1)).unwrap_or(0) * PAGE_LIMIT;
    let mut qs = QueryParameters::new();
    qs.push("limit", Some(&PAGE_LIMIT.to_string()));
    qs.push("offset", Some(&offset.to_string()));
    qs.push("includes[]", Some("cover_art"));
    qs.push("includes[]", Some("author"));
    qs.push("includes[]", Some("artist"));
    qs.push("availableTranslatedLanguage[]", Some(lang));
    qs.push("contentRating[]", Some("safe"));
    qs.push("contentRating[]", Some("suggestive"));
    qs.push("contentRating[]", Some("erotica"));

    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        qs.push("title", Some(q));
    }

    match sort.unwrap_or("Popular") {
        "Latest" => qs.push("order[latestUploadedChapter]", Some("desc")),
        "Rating" => qs.push("order[rating]", Some("desc")),
        _ => qs.push("order[followedCount]", Some("desc")),
    }

    format!("{API_BASE_URL}/manga?{qs}")
}

pub fn build_detail_url(manga_id: &str) -> String {
    format!(
        "{API_BASE_URL}/manga/{manga_id}?includes[]=cover_art&includes[]=author&includes[]=artist"
    )
}

pub fn build_chapters_url(manga_id: &str, lang: &str, offset: usize) -> String {
    let mut qs = QueryParameters::new();
    qs.push("limit", Some(&CHAPTER_LIMIT.to_string()));
    qs.push("offset", Some(&offset.to_string()));
    qs.push("translatedLanguage[]", Some(lang));
    qs.push("includes[]", Some("scanlation_group"));
    qs.push("order[volume]", Some("desc"));
    qs.push("order[chapter]", Some("desc"));
    qs.push("contentRating[]", Some("safe"));
    qs.push("contentRating[]", Some("suggestive"));
    qs.push("contentRating[]", Some("erotica"));
    format!("{API_BASE_URL}/manga/{manga_id}/feed?{qs}")
}

pub fn build_at_home_url(chapter_id: &str) -> String {
    format!("{API_BASE_URL}/at-home/server/{chapter_id}")
}

pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let path = url.trim().strip_prefix(WEB_BASE_URL)?;
    let rest = path.strip_prefix("/title/")?;
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        return None;
    }
    Some(DeepLinkResult::Manga {
        key: id.to_string(),
    })
}
