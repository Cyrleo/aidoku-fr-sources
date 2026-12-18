#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub mod models;
pub mod parser;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::constants::{DEFAULT_ACCEPT_JSON, DESKTOP_USER_AGENT};
use common::http::{image_request, send_json};
use parser::{
    BASE_URL, MangaPageResponse, ReadChapterResponse, SearchResponse, build_manga_page_url,
    build_read_chapter_url, build_search_url, map_chapters, map_manga_detail, map_pages,
    map_search_response, parse_deep_link,
};

const SITE_NAME: &str = "Atsumaru";

struct Atsumaru;

fn api_get(url: &str) -> Result<Request> {
    Ok(Request::get(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_JSON)
        .header("Referer", &format!("{BASE_URL}/")))
}

impl Source for Atsumaru {
    fn new() -> Self {
        Self
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        let url = build_search_url(query.as_deref(), page, None);
        let resp: SearchResponse = send_json(api_get(&url)?, SITE_NAME)?;
        Ok(map_search_response(resp, page))
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if needs_details || needs_chapters {
            let url = build_manga_page_url(&manga.key);
            let resp: MangaPageResponse = send_json(api_get(&url)?, SITE_NAME)?;
            if needs_details {
                manga.copy_from(map_manga_detail(&resp.manga_page));
            }
            if needs_chapters {
                manga.chapters = Some(map_chapters(&manga.key, resp.manga_page.chapters));
            }
        }
        Ok(manga)
    }

    fn get_page_list(&self, manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let url = build_read_chapter_url(&manga.key, &chapter.key);
        let resp: ReadChapterResponse = send_json(api_get(&url)?, SITE_NAME)?;
        Ok(map_pages(resp))
    }
}

impl ListingProvider for Atsumaru {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        let url = build_search_url(None, page, Some(&listing.id));
        let resp: SearchResponse = send_json(api_get(&url)?, SITE_NAME)?;
        Ok(map_search_response(resp, page))
    }
}

impl ImageRequestProvider for Atsumaru {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        image_request(&url, &format!("{BASE_URL}/"), Some(BASE_URL))
    }
}

impl DeepLinkHandler for Atsumaru {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parse_deep_link(&url))
    }
}

register_source!(
    Atsumaru,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
