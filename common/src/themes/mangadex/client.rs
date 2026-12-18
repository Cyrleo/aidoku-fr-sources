//! Aidoku HTTP adapter for MangaDex v5 API, parameterized by language.

use super::mapper::{map_chapters, map_manga, map_manga_list, map_pages};
use super::models::{
    AtHomeResponse, CHAPTER_LIMIT, ChapterFeedResponse, MANGADEX_USER_AGENT, MangaListResponse,
    MangaSingleResponse,
};
use super::urls::{build_at_home_url, build_chapters_url, build_detail_url, build_search_url};
use crate::{constants::DEFAULT_ACCEPT_JSON, http::send_json};
use aidoku::{
    Chapter, Manga, MangaPageResult, Page, Result,
    alloc::{String, Vec},
    imports::net::Request,
};

const MAX_CHAPTER_PAGES: usize = 5;

fn api_get(url: &str) -> Result<Request> {
    Ok(Request::get(url)?
        .header("User-Agent", MANGADEX_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_JSON))
}

pub fn fetch_search(
    lang: &str,
    site_name: &str,
    query: Option<String>,
    page: i32,
) -> Result<MangaPageResult> {
    let url = build_search_url(lang, page, query.as_deref(), None);
    let resp: MangaListResponse = send_json(api_get(&url)?, site_name)?;
    Ok(map_manga_list(resp, lang))
}

pub fn fetch_listing(
    lang: &str,
    site_name: &str,
    listing_id: &str,
    page: i32,
) -> Result<MangaPageResult> {
    let url = build_search_url(lang, page, None, Some(listing_id));
    let resp: MangaListResponse = send_json(api_get(&url)?, site_name)?;
    Ok(map_manga_list(resp, lang))
}

pub fn fetch_manga_update(
    lang: &str,
    site_name: &str,
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    if needs_details {
        let url = build_detail_url(&manga.key);
        let resp: MangaSingleResponse = send_json(api_get(&url)?, site_name)?;
        manga.copy_from(map_manga(resp.data, lang));
    }

    if needs_chapters {
        let mut all_chapters = Vec::new();
        for page_idx in 0..MAX_CHAPTER_PAGES {
            let offset = page_idx * CHAPTER_LIMIT;
            let url = build_chapters_url(&manga.key, lang, offset);
            let resp: ChapterFeedResponse = send_json(api_get(&url)?, site_name)?;
            let total = resp.total.unwrap_or(0);
            all_chapters.extend(map_chapters(resp.data, lang));
            if offset + CHAPTER_LIMIT >= total {
                break;
            }
        }
        manga.chapters = Some(all_chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(site_name: &str, chapter: Chapter) -> Result<Vec<Page>> {
    let url = build_at_home_url(&chapter.key);
    let resp: AtHomeResponse = send_json(api_get(&url)?, site_name)?;
    Ok(map_pages(resp))
}
