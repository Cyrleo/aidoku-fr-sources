//! Pure URL builders and HTML parsers for Weeb Central (weebcentral.com).

pub use crate::urls::{
    BASE_URL, PAGE_LIMIT, build_chapters_url, build_images_url, build_search_url, build_series_url,
    extract_chapter_id, extract_series_id, parse_deep_link,
};
use aidoku::{
    Chapter, Manga, MangaPageResult, MangaStatus, Page, PageContent,
    alloc::{
        string::{String, ToString},
        vec::Vec,
    },
    imports::html::Document,
};
use common::chapter::parse_chapter_number;
use common::text::{join_url, normalize_whitespace};

pub fn parse_search_results(doc: &Document) -> MangaPageResult {
    let mut entries = Vec::new();
    if let Some(articles) = doc.select("article.bg-base-300") {
        for article in articles {
            let Some(link) = article.select_first("a[href*='/series/']") else {
                continue;
            };
            let Some(href) = link.attr("href") else {
                continue;
            };
            let Some(key) = extract_series_id(&href) else {
                continue;
            };
            let cover = article
                .select_first("img")
                .and_then(|img| img.attr("src"))
                .map(|src| join_url(BASE_URL, &src));
            let title = article
                .select_first(".text-ellipsis.truncate, a.link.link-hover")
                .and_then(|el| el.text())
                .map(|t| normalize_whitespace(&t))
                .filter(|t| !t.is_empty())
                .or_else(|| {
                    article
                        .select_first("img")
                        .and_then(|img| img.attr("alt"))
                        .map(|alt| alt.trim_end_matches(" cover").trim().to_string())
                })
                .unwrap_or_else(|| key.clone());

            entries.push(Manga {
                key,
                title,
                cover,
                url: Some(join_url(BASE_URL, &href)),
                ..Default::default()
            });
        }
    }
    let has_next_page = doc
        .select_first("button[hx-get*='offset=']")
        .is_some()
        || entries.len() >= PAGE_LIMIT;
    MangaPageResult {
        entries,
        has_next_page,
    }
}

pub fn parse_manga_details(doc: &Document, series_id: &str) -> Manga {
    let title = doc
        .select_first("h1")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .unwrap_or_else(|| series_id.to_string());
    let cover = doc
        .select_first("img[alt$='cover'], section img")
        .and_then(|el| el.attr("src"))
        .map(|s| join_url(BASE_URL, &s));
    let description = doc
        .select_first("p.whitespace-pre-wrap")
        .and_then(|el| el.text())
        .map(|t| normalize_whitespace(&t))
        .filter(|t| !t.is_empty());

    let mut authors = Vec::new();
    let mut tags = Vec::new();
    let mut status = MangaStatus::Unknown;

    if let Some(items) = doc.select("ul li") {
        for li in items {
            let text = li.text().unwrap_or_default();
            if text.contains("Author") {
                if let Some(links) = li.select("a") {
                    for a in links {
                        if let Some(name) = a.text().map(|t| normalize_whitespace(&t))
                            && !name.is_empty()
                        {
                            authors.push(name);
                        }
                    }
                }
            } else if text.contains("Status") {
                let lower = text.to_ascii_lowercase();
                if lower.contains("ongoing") {
                    status = MangaStatus::Ongoing;
                } else if lower.contains("complete") {
                    status = MangaStatus::Completed;
                } else if lower.contains("hiatus") {
                    status = MangaStatus::Hiatus;
                } else if lower.contains("cancel") {
                    status = MangaStatus::Cancelled;
                }
            } else if text.contains("Tags")
                && let Some(links) = li.select("a")
            {
                for a in links {
                    if let Some(tag) = a.text().map(|t| normalize_whitespace(&t))
                        && !tag.is_empty()
                    {
                        tags.push(tag);
                    }
                }
            }
        }
    }

    Manga {
        key: series_id.to_string(),
        title,
        cover,
        authors: if authors.is_empty() {
            None
        } else {
            Some(authors)
        },
        description,
        url: Some(build_series_url(series_id)),
        tags: if tags.is_empty() { None } else { Some(tags) },
        status,
        ..Default::default()
    }
}

pub fn parse_chapters(doc: &Document) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    if let Some(links) = doc.select("a[href*='/chapters/']") {
        for a in links {
            let Some(href) = a.attr("href") else {
                continue;
            };
            let Some(key) = extract_chapter_id(&href) else {
                continue;
            };
            let label = a
                .select_first("span.grow span, span.flex span")
                .and_then(|s| s.text())
                .or_else(|| a.text())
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

pub fn parse_page_list(doc: &Document) -> Vec<Page> {
    let mut pages = Vec::new();
    if let Some(imgs) = doc.select("section#chapter-images img, img") {
        for img in imgs {
            let Some(src) = img.attr("src") else {
                continue;
            };
            if src.trim().is_empty() || src.contains("/static/images/") {
                continue;
            }
            pages.push(Page {
                content: PageContent::url(join_url(BASE_URL, &src)),
                ..Default::default()
            });
        }
    }
    pages
}


