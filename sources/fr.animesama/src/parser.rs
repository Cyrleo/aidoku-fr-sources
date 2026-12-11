//! Pure URL builders, metadata parsers, and deep-link handlers for Anime-Sama.

pub use crate::chapters::{
    build_count_api_url, build_page_urls, build_panel_chapters, extract_scan_panels,
    finalize_chapters,
};

use aidoku::{
    DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    },
    helpers::uri::QueryParameters,
};
use common::{
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
};

pub const BASE_URL: &str = "https://anime-sama.to";
pub const SITE_NAME: &str = "Anime-Sama";
const KNOWN_HOSTS: [&str; 4] = [
    "https://anime-sama.to",
    "https://anime-sama.si",
    "https://anime-sama.org",
    "https://anime-sama.fr",
];

/// Builds a `/catalogue/?type[]=Scans` URL with search query, genres, and page.
pub fn build_catalog_url(query: Option<&str>, page: i32, filters: &[FilterValue]) -> String {
    let mut qs = QueryParameters::new();
    qs.push("type[]", Some("Scans"));
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        qs.push("search", Some(q));
    }
    for filter in filters {
        if let FilterValue::MultiSelect { id, included, .. } = filter
            && id == "genre"
        {
            for g in included {
                let t = g.trim();
                if !t.is_empty() {
                    qs.push("genre[]", Some(t));
                }
            }
        }
    }
    let effective_page = if page > 0 { page } else { 1 };
    qs.push("page", Some(&effective_page.to_string()));
    format!("{BASE_URL}/catalogue/?{qs}")
}

/// Normalizes an Anime-Sama series or scan URL into `/catalogue/<slug>/`.
pub fn normalize_series_key(href: &str) -> Option<String> {
    let mut path = href.trim();
    for host in KNOWN_HOSTS {
        if let Some(rest) = path.strip_prefix(host) {
            path = rest;
            break;
        }
    }
    let path = path.split(['?', '#']).next().unwrap_or(path);
    let path = path.split("/scan").next().unwrap_or(path);
    let trimmed = path.trim_matches('/');
    if !trimmed.starts_with("catalogue/") || trimmed.len() <= "catalogue/".len() {
        return None;
    }
    Some(format!("/{trimmed}/"))
}

/// Builds a [Manga] summary entry from an `.as-carte` element.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let key = normalize_series_key(href)?;
    let title = normalize_whitespace(&decode_html_entities(raw_title));
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: key.clone(),
        title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(join_url(BASE_URL, &key)),
        ..Default::default()
    })
}

/// Applies scraped series details onto a [Manga].
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    synopsis: Option<&str>,
    author: Option<&str>,
    status_text: Option<&str>,
    genres: Vec<String>,
) {
    if let Some(t) = title {
        let clean = normalize_whitespace(&decode_html_entities(t));
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(c) = cover.filter(|s| !s.trim().is_empty()) {
        manga.cover = Some(join_url(BASE_URL, c));
    }
    if let Some(syn) = synopsis {
        let clean = normalize_whitespace(&decode_html_entities(syn));
        if !clean.is_empty() {
            manga.description = Some(clean);
        }
    }
    if let Some(a) = author {
        let clean = normalize_whitespace(&decode_html_entities(a));
        if !clean.is_empty() && clean != "-" {
            manga.authors = Some(vec![clean]);
        }
    }
    manga.status = status_text
        .map(parse_french_status)
        .unwrap_or(MangaStatus::Ongoing);
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }

    let clean_genres: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    manga.content_rating = infer_content_rating(&clean_genres);
    manga.viewer = if clean_genres
        .iter()
        .any(|g| g.eq_ignore_ascii_case("webcomic"))
    {
        Viewer::Webtoon
    } else {
        Viewer::RightToLeft
    };
    if !clean_genres.is_empty() {
        manga.tags = Some(clean_genres);
    }
    manga.url = Some(join_url(BASE_URL, &manga.key));
}

/// Resolves an Anime-Sama deep link URL into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let key = normalize_series_key(url)?;
    Some(DeepLinkResult::Manga { key })
}
