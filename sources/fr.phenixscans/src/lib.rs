#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub mod client;
pub mod details;
pub mod models;
pub mod parser;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::http::image_request;

struct PhenixScans;

impl Source for PhenixScans {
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

impl ListingProvider for PhenixScans {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        client::fetch_listing(&listing.id, page)
    }
}

impl ImageRequestProvider for PhenixScans {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        let cfg = client::active_endpoints();
        image_request(&url, &format!("{}/", cfg.base_url), Some(&cfg.base_url))
    }
}

impl DeepLinkHandler for PhenixScans {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parser::parse_deep_link(&url))
    }
}

register_source!(
    PhenixScans,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
