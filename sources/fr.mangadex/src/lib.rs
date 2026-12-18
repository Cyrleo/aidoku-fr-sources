#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::http::image_request;
use common::themes::mangadex::{WEB_BASE_URL, client, urls};

const LANG: &str = "fr";
const SITE_NAME: &str = "MangaDex FR";

struct MangaDexFr;

impl Source for MangaDexFr {
    fn new() -> Self {
        Self
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        client::fetch_search(LANG, SITE_NAME, query, page)
    }

    fn get_manga_update(
        &self,
        manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        client::fetch_manga_update(LANG, SITE_NAME, manga, needs_details, needs_chapters)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        client::fetch_page_list(SITE_NAME, chapter)
    }
}

impl ListingProvider for MangaDexFr {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        client::fetch_listing(LANG, SITE_NAME, &listing.id, page)
    }
}

impl ImageRequestProvider for MangaDexFr {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        image_request(&url, &format!("{WEB_BASE_URL}/"), Some(WEB_BASE_URL))
    }
}

impl DeepLinkHandler for MangaDexFr {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(urls::parse_deep_link(&url))
    }
}

register_source!(
    MangaDexFr,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
