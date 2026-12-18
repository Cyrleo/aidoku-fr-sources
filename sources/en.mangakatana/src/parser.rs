//! Pure URL builders and HTML/JS parsers for MangaKatana (mangakatana.com).

use aidoku::{
    Chapter, DeepLinkResult, Manga, MangaPageResult, MangaStatus, Page, PageContent,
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

pub const BASE_URL: &str = "https://mangakatana.com";

pub fn build_search_url(query: Option<&str>, page: i32, listing_id: Option<&str>) -> String {
    let p = page.max(1);
    if let Some(q) = query.map(str::trim).filter(|s| !s.is_empty()) {
        let mut qs = QueryParameters::new();
        qs.push("search", Some(q));
        qs.push("search_by", Some("book_name"));
        if p > 1 {
            return format!("{BASE_URL}/page/{p}?{qs}");
        }
        return format!("{BASE_URL}/?{qs}");
    }
    match listing_id.unwrap_or("Latest") {
        "Directory" => {
            if p > 1 {
                format!("{BASE_URL}/manga/page/{p}")
            } else {
                format!("{BASE_URL}/manga")
            }
        }
        _ => {
            if p > 1 {
                format!("{BASE_URL}/latest/page/{p}")
            } else {
                format!("{BASE_URL}/latest")
            }
        }
    }
}

pub fn extract_manga_slug(href: &str) -> Option<String> {
    let path = href.trim().strip_prefix(BASE_URL).unwrap_or(href.trim());
    let rest = path.strip_prefix("/manga/")?;
    let slug = rest.split(['/', '?', '#']).next()?.trim();
    if slug.is_empty() {
        return None;
    }
    Some(slug.to_string())
}

pub fn extract_chapter_key(href: &str) -> Option<String> {
    let path = href.trim().strip_prefix(BASE_URL).unwrap_or(href.trim());
    let rest = path.strip_prefix("/manga/")?;
    let mut parts = rest.split(['/', '?', '#']).filter(|s| !s.is_empty());
    let slug = parts.next()?;
    let ch = parts.next()?;
    Some(format!("{slug}/{ch}"))
}

pub fn parse_manga_list(doc: &Document) -> MangaPageResult {
    let mut entries = Vec::new();
    if let Some(items) = doc.select("#book_list .item") {
        for item in items {
            let Some(link) = item.select_first(".title a") else {
                continue;
            };
            let Some(href) = link.attr("href") else {
                continue;
            };
            let Some(key) = extract_manga_slug(&href) else {
                continue;
            };
            let title = link
                .text()
                .map(|t| normalize_whitespace(&t))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| key.clone());
            let cover = item
                .select_first(".wrap_img img")
                .and_then(|img| img.attr("data-src").or_else(|| img.attr("src")))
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
    let has_next_page = doc.select_first("a.next.page-numbers, ul.uk-pagination li.uk-active + li a").is_some();
    MangaPageResult {
        entries,
        has_next_page,
    }
}

pub fn parse_manga_details(doc: &Document, slug: &str) -> Manga {
    let title = doc
        .select_first("h1.heading")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .unwrap_or_else(|| slug.to_string());
    let cover = doc
        .select_first(".cover img")
        .and_then(|el| el.attr("src"))
        .map(|s| join_url(BASE_URL, &s));
    let description = doc
        .select_first(".summary p")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .filter(|t| !t.is_empty());

    let mut authors = Vec::new();
    if let Some(links) = doc.select(".meta .authors a") {
        for a in links {
            if let Some(name) = a.text().map(|t| normalize_whitespace(&t))
                && !name.is_empty()
            {
                authors.push(name);
            }
        }
    }

    let mut tags = Vec::new();
    if let Some(links) = doc.select(".genres a") {
        for a in links {
            if let Some(tag) = a.text().map(|t| normalize_whitespace(&t))
                && !tag.is_empty()
            {
                tags.push(tag);
            }
        }
    }

    let status_text = doc
        .select_first(".meta .value.status, .meta .status")
        .and_then(|el| el.text())
        .map(|t| t.to_ascii_lowercase())
        .unwrap_or_default();
    let status = if status_text.contains("ongoing") {
        MangaStatus::Ongoing
    } else if status_text.contains("completed") {
        MangaStatus::Completed
    } else if status_text.contains("hiatus") {
        MangaStatus::Hiatus
    } else {
        MangaStatus::Unknown
    };

    Manga {
        key: slug.to_string(),
        title,
        cover,
        authors: if authors.is_empty() {
            None
        } else {
            Some(authors)
        },
        description,
        url: Some(format!("{BASE_URL}/manga/{slug}")),
        tags: if tags.is_empty() { None } else { Some(tags) },
        status,
        ..Default::default()
    }
}

pub fn parse_chapters(doc: &Document) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    if let Some(links) = doc.select(".chapters table tbody tr td a") {
        for a in links {
            let Some(href) = a.attr("href") else {
                continue;
            };
            let Some(key) = extract_chapter_key(&href) else {
                continue;
            };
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
                language: Some(String::from("en")),
                ..Default::default()
            });
        }
    }
    chapters
}

pub fn extract_chapter_image_urls_js(html: &str) -> Vec<String> {
    for marker in ["var thzq=[", "var ytaw=[", "thzq=[", "ytaw=["] {
        let Some(start) = html.find(marker) else {
            continue;
        };
        let rest = &html[start + marker.len()..];
        let Some(end) = rest.find(']') else {
            continue;
        };
        let array_body = &rest[..end];
        let urls: Vec<String> = array_body
            .split(',')
            .map(|s| s.trim().trim_matches('\'').trim_matches('"').trim())
            .filter(|s| s.starts_with("http"))
            .map(ToString::to_string)
            .collect();
        if !urls.is_empty() {
            return urls;
        }
    }
    Vec::new()
}

pub fn parse_chapter_images_js(html: &str) -> Vec<Page> {
    extract_chapter_image_urls_js(html)
        .into_iter()
        .map(|url| Page {
            content: PageContent::url(url),
            ..Default::default()
        })
        .collect()
}

pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let slug = extract_manga_slug(url)?;
    Some(DeepLinkResult::Manga { key: slug })
}
