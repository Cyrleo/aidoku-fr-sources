//! Shared PizzaReader JSON API models and Aidoku mappers (e.g. FMTeam).

use aidoku::{
    Chapter, ContentRating, DeepLinkResult, Manga, MangaPageResult, MangaStatus, Page,
    PageContent,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ComicsListResponse {
    #[serde(default)]
    pub comics: Vec<PizzaComic>,
}

#[derive(Debug, Deserialize)]
pub struct ComicDetailResponse {
    pub comic: PizzaComic,
}

#[derive(Debug, Deserialize)]
pub struct ReadChapterResponse {
    pub chapter: PizzaChapterPages,
}

#[derive(Debug, Deserialize)]
pub struct PizzaChapterPages {
    #[serde(default)]
    pub pages: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct PizzaComic {
    pub title: String,
    pub slug: String,
    pub thumbnail: Option<String>,
    pub thumbnail_small: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub artist: Option<String>,
    pub status: Option<String>,
    pub adult: Option<u8>,
    #[serde(default)]
    pub genres: Vec<PizzaGenre>,
    #[serde(default)]
    pub chapters: Vec<PizzaChapter>,
}

#[derive(Debug, Deserialize)]
pub struct PizzaGenre {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct PizzaChapter {
    pub title: Option<String>,
    pub full_title: Option<String>,
    pub chapter: Option<f32>,
    pub subchapter: Option<f32>,
    pub volume: Option<f32>,
    pub language: Option<String>,
    pub url: String,
    #[serde(default)]
    pub teams: Vec<Option<PizzaTeam>>,
}

#[derive(Debug, Deserialize)]
pub struct PizzaTeam {
    pub name: String,
}

pub fn build_comics_url(base_url: &str) -> String {
    format!("{}/api/comics", base_url.trim_end_matches('/'))
}

pub fn build_comic_detail_url(base_url: &str, slug: &str) -> String {
    format!("{}/api/comics/{slug}", base_url.trim_end_matches('/'))
}

pub fn build_read_url(base_url: &str, chapter_url: &str) -> String {
    let base = base_url.trim_end_matches('/');
    let path = if chapter_url.starts_with('/') {
        chapter_url
    } else {
        return format!("{base}/api/{chapter_url}");
    };
    format!("{base}/api{path}")
}

pub fn map_comic(comic: &PizzaComic, base_url: &str) -> Manga {
    let base = base_url.trim_end_matches('/');
    let cover = comic
        .thumbnail
        .clone()
        .or_else(|| comic.thumbnail_small.clone());
    let authors = comic
        .author
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| alloc::vec![s.to_string()]);
    let artists = comic
        .artist
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| alloc::vec![s.to_string()]);
    let tags: Vec<String> = comic.genres.iter().map(|g| g.name.clone()).collect();

    let status = match comic
        .status
        .as_deref()
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some(s) if s.contains("cours") || s.contains("ongoing") => MangaStatus::Ongoing,
        Some(s) if s.contains("termin") || s.contains("complet") => MangaStatus::Completed,
        Some(s) if s.contains("pause") || s.contains("hiatus") => MangaStatus::Hiatus,
        Some(s) if s.contains("annul") || s.contains("drop") => MangaStatus::Cancelled,
        _ => MangaStatus::Unknown,
    };

    let content_rating = if comic.adult == Some(1) {
        ContentRating::NSFW
    } else {
        ContentRating::Safe
    };

    Manga {
        key: comic.slug.clone(),
        title: comic.title.clone(),
        cover,
        artists,
        authors,
        description: comic
            .description
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string),
        url: Some(format!("{base}/comics/{}", comic.slug)),
        tags: if tags.is_empty() { None } else { Some(tags) },
        status,
        content_rating,
        ..Default::default()
    }
}

pub fn filter_and_paginate_comics(
    comics: &[PizzaComic],
    base_url: &str,
    query: Option<&str>,
    page: i32,
    page_size: usize,
) -> MangaPageResult {
    let q = query
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let filtered: Vec<&PizzaComic> = comics
        .iter()
        .filter(|c| q.is_empty() || c.title.to_ascii_lowercase().contains(&q))
        .collect();
    let page_idx = usize::try_from(page.saturating_sub(1)).unwrap_or(0);
    let entries = filtered
        .iter()
        .skip(page_idx * page_size)
        .take(page_size)
        .map(|c| map_comic(c, base_url))
        .collect();
    let has_next_page = (page_idx + 1) * page_size < filtered.len();
    MangaPageResult {
        entries,
        has_next_page,
    }
}

pub fn map_chapters(chapters: Vec<PizzaChapter>, base_url: &str) -> Vec<Chapter> {
    let base = base_url.trim_end_matches('/');
    chapters
        .into_iter()
        .map(|ch| {
            let chapter_number = match (ch.chapter, ch.subchapter) {
                (Some(c), Some(sub)) if sub > 0.0 => Some(c + sub / 10.0),
                (Some(c), _) => Some(c),
                _ => None,
            };
            let scanlators: Vec<String> = ch
                .teams
                .into_iter()
                .flatten()
                .map(|t| t.name)
                .filter(|n| !n.trim().is_empty())
                .collect();
            Chapter {
                key: ch.url.clone(),
                title: ch
                    .title
                    .or(ch.full_title)
                    .filter(|s| !s.trim().is_empty()),
                chapter_number,
                volume_number: ch.volume,
                url: Some(format!("{base}{}", ch.url)),
                scanlators: if scanlators.is_empty() {
                    None
                } else {
                    Some(scanlators)
                },
                language: ch.language,
                ..Default::default()
            }
        })
        .collect()
}

pub fn extract_page_urls(resp: ReadChapterResponse) -> Vec<String> {
    resp.chapter
        .pages
        .into_iter()
        .filter(|u| !u.trim().is_empty())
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

pub fn parse_deep_link(url: &str, base_url: &str) -> Option<DeepLinkResult> {
    let base = base_url.trim_end_matches('/');
    let path = url.trim().strip_prefix(base)?;
    let rest = path.strip_prefix("/comics/")?;
    let slug = rest.split(['/', '?', '#']).next()?.trim();
    if slug.is_empty() {
        return None;
    }
    Some(DeepLinkResult::Manga {
        key: slug.to_string(),
    })
}
