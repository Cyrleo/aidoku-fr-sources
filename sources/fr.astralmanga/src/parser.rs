//! Pure URL builders and HTML parsers for Astral Manga (astral-manga.fr).

use aidoku::{
    Chapter, DeepLinkResult, Manga, MangaPageResult, Page, PageContent,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::QueryParameters,
    imports::html::Document,
};
use common::chapter::parse_chapter_number;
use common::text::{join_url, normalize_whitespace};

pub const BASE_URL: &str = "https://astral-manga.fr";

pub fn build_catalog_url(query: Option<&str>, page: i32) -> String {
    let mut qs = QueryParameters::new();
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        qs.push("q", Some(q));
    }
    if page > 1 {
        qs.push("page", Some(&page.to_string()));
    }
    if qs.is_empty() {
        format!("{BASE_URL}/catalog")
    } else {
        format!("{BASE_URL}/catalog?{qs}")
    }
}

pub fn extract_manga_id(href: &str) -> Option<String> {
    let path = href.trim().strip_prefix(BASE_URL).unwrap_or(href.trim());
    let rest = path.strip_prefix("/manga/")?;
    if rest.contains("/chapter/") {
        return None;
    }
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        return None;
    }
    Some(id.to_string())
}

pub fn extract_chapter_key(href: &str) -> Option<String> {
    let path = href.trim().strip_prefix(BASE_URL).unwrap_or(href.trim());
    let rest = path.strip_prefix("/manga/")?;
    let clean = rest.split(['?', '#']).next()?.trim_matches('/');
    if !clean.contains("/chapter/") {
        return None;
    }
    Some(clean.to_string())
}

pub fn parse_catalog(doc: &Document, query: Option<&str>) -> MangaPageResult {
    let mut entries = Vec::new();
    let needle = query
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();

    if let Some(links) = doc.select("a[href*='/manga/']") {
        for a in links {
            let Some(href) = a.attr("href") else {
                continue;
            };
            let Some(key) = extract_manga_id(&href) else {
                continue;
            };
            if entries.iter().any(|m: &Manga| m.key == key) {
                continue;
            }
            let title = a
                .select_first("h2, h3, p, span")
                .and_then(|el| el.text())
                .or_else(|| a.text())
                .map(|t| normalize_whitespace(&t))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| key.clone());
            if !needle.is_empty() && !title.to_ascii_lowercase().contains(&needle) {
                continue;
            }
            let cover = a
                .select_first("img")
                .and_then(|img| img.attr("src"))
                .map(|s| join_url(BASE_URL, &s));
            entries.push(Manga {
                key,
                title,
                cover,
                url: Some(join_url(BASE_URL, &href)),
                ..Default::default()
            });
        }
    }

    MangaPageResult {
        entries,
        has_next_page: false,
    }
}

pub fn parse_manga_details(doc: &Document, manga_id: &str) -> Manga {
    let title = doc
        .select_first("h1")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .unwrap_or_else(|| manga_id.to_string());
    let cover = doc
        .select_first("img[src*='cdn.astral-manga.fr']")
        .and_then(|el| el.attr("src"))
        .map(|s| join_url(BASE_URL, &s));
    let description = doc
        .select_first("p.text-sm, main p")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .filter(|t| !t.is_empty());

    Manga {
        key: manga_id.to_string(),
        title,
        cover,
        description,
        url: Some(format!("{BASE_URL}/manga/{manga_id}")),
        ..Default::default()
    }
}

pub fn parse_chapters(doc: &Document) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    if let Some(links) = doc.select("a[href*='/chapter/']") {
        for a in links {
            let Some(href) = a.attr("href") else {
                continue;
            };
            let Some(key) = extract_chapter_key(&href) else {
                continue;
            };
            if chapters.iter().any(|c: &Chapter| c.key == key) {
                continue;
            }
            let label = a
                .text()
                .map(|t| normalize_whitespace(&t))
                .unwrap_or_default();
            let chapter_number = parse_chapter_number(&label);
            chapters.push(Chapter {
                key,
                title: if label.is_empty() { None } else { Some(label) },
                chapter_number,
                url: Some(join_url(BASE_URL, &href)),
                language: Some(String::from("fr")),
                ..Default::default()
            });
        }
    }
    chapters
}

pub fn parse_page_list(doc: &Document) -> Vec<Page> {
    let mut pages = Vec::new();
    if let Some(imgs) = doc.select("img[src*='cdn.astral-manga.fr']") {
        for img in imgs {
            let Some(src) = img.attr("src") else {
                continue;
            };
            if src.contains("/cover-") || src.contains("Cover") {
                continue;
            }
            let url = join_url(BASE_URL, &src);
            if !pages.iter().any(|p: &Page| {
                matches!(&p.content, PageContent::Url(existing, _) if existing == &url)
            }) {
                pages.push(Page {
                    content: PageContent::url(url),
                    ..Default::default()
                });
            }
        }
    }
    pages
}

pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let id = extract_manga_id(url)?;
    Some(DeepLinkResult::Manga { key: id })
}
