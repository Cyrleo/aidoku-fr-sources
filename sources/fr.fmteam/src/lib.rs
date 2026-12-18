#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::constants::{DEFAULT_ACCEPT_JSON, DESKTOP_USER_AGENT};
use common::http::{image_request, send_json};
use common::themes::pizzareader::{
    ComicDetailResponse, ComicsListResponse, PizzaComic, ReadChapterResponse, build_comic_detail_url,
    build_comics_url, build_read_url, filter_and_paginate_comics, map_chapters, map_comic,
    map_pages, parse_deep_link,
};
use core::cell::RefCell;

const BASE_URL: &str = "https://fmteam.fr";
const SITE_NAME: &str = "FMTeam";
const PAGE_SIZE: usize = 24;

#[derive(Default)]
struct FmTeam {
    catalog: RefCell<Vec<PizzaComic>>,
}

fn api_get(url: &str) -> Result<Request> {
    Ok(Request::get(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_JSON)
        .header("Referer", &format!("{BASE_URL}/")))
}

impl FmTeam {
    fn ensure_catalog(&self) -> Result<()> {
        if self.catalog.borrow().is_empty() {
            let url = build_comics_url(BASE_URL);
            let resp: ComicsListResponse = send_json(api_get(&url)?, SITE_NAME)?;
            *self.catalog.borrow_mut() = resp.comics;
        }
        Ok(())
    }
}

impl Source for FmTeam {
    fn new() -> Self {
        Self::default()
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        self.ensure_catalog()?;
        Ok(filter_and_paginate_comics(
            &self.catalog.borrow(),
            BASE_URL,
            query.as_deref(),
            page,
            PAGE_SIZE,
        ))
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if needs_details || needs_chapters {
            let url = build_comic_detail_url(BASE_URL, &manga.key);
            let resp: ComicDetailResponse = send_json(api_get(&url)?, SITE_NAME)?;
            if needs_details {
                manga.copy_from(map_comic(&resp.comic, BASE_URL));
            }
            if needs_chapters {
                manga.chapters = Some(map_chapters(resp.comic.chapters, BASE_URL));
            }
        }
        Ok(manga)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let url = build_read_url(BASE_URL, &chapter.key);
        let resp: ReadChapterResponse = send_json(api_get(&url)?, SITE_NAME)?;
        Ok(map_pages(resp))
    }
}

impl ListingProvider for FmTeam {
    fn get_manga_list(&self, _listing: Listing, page: i32) -> Result<MangaPageResult> {
        self.ensure_catalog()?;
        Ok(filter_and_paginate_comics(
            &self.catalog.borrow(),
            BASE_URL,
            None,
            page,
            PAGE_SIZE,
        ))
    }
}

impl ImageRequestProvider for FmTeam {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        image_request(&url, &format!("{BASE_URL}/"), Some(BASE_URL))
    }
}

impl DeepLinkHandler for FmTeam {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parse_deep_link(&url, BASE_URL))
    }
}

register_source!(
    FmTeam,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
