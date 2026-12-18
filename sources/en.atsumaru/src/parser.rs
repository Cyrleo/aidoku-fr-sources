//! Pure JSON models, URL builders, and Aidoku mappers for Atsumaru (atsu.moe).

pub use crate::models::{
    AtsuChapter, AtsuMangaPage, MangaPageResponse, ReadChapterResponse, SearchResponse,
};
use aidoku::{
    Chapter, ContentRating, DeepLinkResult, Manga, MangaPageResult, MangaStatus, Page,
    PageContent,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::QueryParameters,
};
use common::text::{join_url, strip_html_tags};

pub const BASE_URL: &str = "https://atsu.moe";
const PER_PAGE: usize = 24;

pub fn build_search_url(query: Option<&str>, page: i32, sort: Option<&str>) -> String {
    let mut qs = QueryParameters::new();
    let q = query
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("*");
    qs.push("q", Some(q));
    qs.push("query_by", Some("title,englishTitle,otherNames"));
    let sort_by = match sort.unwrap_or("Popular") {
        "Trending" => "trending:desc",
        "Latest" => "dateAdded:desc",
        _ => "popularity:desc",
    };
    qs.push("sort_by", Some(sort_by));
    qs.push("page", Some(&page.max(1).to_string()));
    qs.push("per_page", Some(&PER_PAGE.to_string()));
    format!("{BASE_URL}/collections/manga/documents/search?{qs}")
}

pub fn build_manga_page_url(id: &str) -> String {
    format!("{BASE_URL}/api/manga/page?id={id}")
}

pub fn build_read_chapter_url(manga_id: &str, chapter_id: &str) -> String {
    format!("{BASE_URL}/api/read/chapter?mangaId={manga_id}&chapterId={chapter_id}")
}

fn map_status(raw: Option<&str>) -> MangaStatus {
    match raw
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some(s) if s.contains("ongoing") || s.contains("releasing") => MangaStatus::Ongoing,
        Some(s) if s.contains("completed") || s.contains("finished") => MangaStatus::Completed,
        Some(s) if s.contains("hiatus") => MangaStatus::Hiatus,
        Some(s) if s.contains("cancel") => MangaStatus::Cancelled,
        _ => MangaStatus::Unknown,
    }
}

fn resolve_poster(raw: Option<String>) -> Option<String> {
    raw.map(|p| {
        if p.starts_with("http") {
            p
        } else {
            let trimmed = p.trim_start_matches('/');
            if trimmed.starts_with("static/") {
                join_url(BASE_URL, &format!("/{trimmed}"))
            } else {
                join_url(BASE_URL, &format!("/static/{trimmed}"))
            }
        }
    })
}

pub fn map_search_response(resp: SearchResponse, page: i32) -> MangaPageResult {
    let found = resp.found.unwrap_or(0);
    let page_num = usize::try_from(page.max(1)).unwrap_or(1);
    let entries = resp
        .hits
        .into_iter()
        .map(|h| {
            let d = h.document;
            Manga {
                key: d.id.clone(),
                title: d.title,
                cover: resolve_poster(d.poster),
                authors: if d.authors.is_empty() {
                    None
                } else {
                    Some(d.authors)
                },
                description: d.synopsis.map(|s| strip_html_tags(&s)),
                url: Some(format!("{BASE_URL}/manga/{}", d.id)),
                tags: if d.tags.is_empty() { None } else { Some(d.tags) },
                status: map_status(d.status.as_deref()),
                content_rating: if d.is_adult.unwrap_or(false) {
                    ContentRating::NSFW
                } else {
                    ContentRating::Safe
                },
                ..Default::default()
            }
        })
        .collect();
    MangaPageResult {
        entries,
        has_next_page: page_num * PER_PAGE < found,
    }
}

pub fn map_manga_detail(page: &AtsuMangaPage) -> Manga {
    Manga {
        key: page.id.clone(),
        title: page.title.clone(),
        cover: resolve_poster(page.poster.clone()),
        authors: if page.authors.is_empty() {
            None
        } else {
            Some(page.authors.clone())
        },
        description: page.synopsis.as_deref().map(strip_html_tags),
        url: Some(format!("{BASE_URL}/manga/{}", page.id)),
        tags: if page.tags.is_empty() {
            None
        } else {
            Some(page.tags.clone())
        },
        status: map_status(page.status.as_deref()),
        content_rating: if page.is_adult.unwrap_or(false) {
            ContentRating::NSFW
        } else {
            ContentRating::Safe
        },
        ..Default::default()
    }
}

pub fn map_chapters(manga_id: &str, chapters: Vec<AtsuChapter>) -> Vec<Chapter> {
    chapters
        .into_iter()
        .map(|ch| Chapter {
            key: ch.id.clone(),
            title: ch.title.filter(|t| !t.trim().is_empty()),
            chapter_number: ch.number,
            url: Some(format!("{BASE_URL}/read/{manga_id}/{}", ch.id)),
            language: Some(String::from("en")),
            ..Default::default()
        })
        .collect()
}

pub fn extract_page_urls(resp: ReadChapterResponse) -> Vec<String> {
    resp.read_chapter
        .pages
        .into_iter()
        .filter(|p| !p.image.trim().is_empty())
        .map(|p| join_url(BASE_URL, &p.image))
        .collect()
}

pub fn map_pages(resp: ReadChapterResponse) -> Vec<Page> {
    extract_page_urls(resp)
        .into_iter()
        .map(|url| Page {
            content: PageContent::url(url),
            ..Default::default()
        })
        .collect()
}

pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let path = url.trim().strip_prefix(BASE_URL)?;
    let rest = path.strip_prefix("/manga/")?;
    let id = rest.split(['/', '?', '#']).next()?.trim();
    if id.is_empty() {
        return None;
    }
    Some(DeepLinkResult::Manga {
        key: id.to_string(),
    })
}
