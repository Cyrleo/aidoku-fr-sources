#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub mod client;
pub mod decode;
pub mod parser;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::http::image_request;
use parser::BASE_WEB_URL;

struct ScanManga;

impl Source for ScanManga {
    fn new() -> Self {
        Self
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        client::fetch_search_manga_list(query, page, filters)
    }

    fn get_manga_update(
        &self,
        manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        client::fetch_manga_update(manga, needs_details, needs_chapters)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        client::fetch_page_list(chapter)
    }
}

impl ListingProvider for ScanManga {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        client::fetch_listing(&listing.id, page)
    }
}

impl ImageRequestProvider for ScanManga {
    fn get_image_request(&self, url: String, context: Option<PageContext>) -> Result<Request> {
        let referer = context
            .and_then(|ctx| ctx.get("referer").cloned())
            .unwrap_or_else(|| format!("{BASE_WEB_URL}/"));
        image_request(&url, &referer, None)
    }
}

impl DeepLinkHandler for ScanManga {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parser::parse_deep_link(&url))
    }
}

register_source!(
    ScanManga,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
