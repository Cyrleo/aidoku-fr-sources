#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub use common::themes::mangaplus::{client, crypto, detail_models, models};

use aidoku::{
    AidokuError, Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider,
    ImageResponse, Listing, ListingProvider, Manga, MangaPageResult, Page, PageContext,
    PageImageProcessor, Result, Source,
    alloc::{String, Vec, format},
    imports::{canvas::ImageRef, net::Request},
    register_source,
};
use common::http::image_request;
use core::cell::RefCell;
use models::{BASE_URL, Language, Title};

const SITE_NAME: &str = "MANGA Plus FR";

#[derive(Default)]
struct MangaPlusFr {
    directory: RefCell<Vec<Title>>,
}

impl Source for MangaPlusFr {
    fn new() -> Self {
        Self::default()
    }

    fn get_search_manga_list(
        &self,
        query: Option<String>,
        page: i32,
        _filters: Vec<FilterValue>,
    ) -> Result<MangaPageResult> {
        if page <= 1 {
            let titles = client::fetch_search_titles(query, Language::French, SITE_NAME)?;
            *self.directory.borrow_mut() = titles;
        }
        Ok(client::page_result(&self.directory.borrow(), page))
    }

    fn get_manga_update(
        &self,
        manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        client::fetch_manga_update(manga, needs_details, needs_chapters, SITE_NAME)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        client::fetch_page_list(chapter, SITE_NAME)
    }
}

impl ListingProvider for MangaPlusFr {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        if page <= 1 {
            let titles = client::fetch_listing_titles(&listing.id, Language::French, SITE_NAME)?;
            *self.directory.borrow_mut() = titles;
        }
        Ok(client::page_result(&self.directory.borrow(), page))
    }
}

impl ImageRequestProvider for MangaPlusFr {
    fn get_image_request(&self, url: String, context: Option<PageContext>) -> Result<Request> {
        let mut req = image_request(&url, &format!("{BASE_URL}/"), Some(BASE_URL))?;
        if let Some(view_token) = context.and_then(|ctx| ctx.get("view_token").cloned())
            && !view_token.is_empty()
        {
            req.set_header("Plus-Vw-Token", &view_token);
        }
        Ok(req)
    }
}

impl PageImageProcessor for MangaPlusFr {
    fn process_page_image(
        &self,
        response: ImageResponse,
        context: Option<PageContext>,
    ) -> Result<ImageRef> {
        let Some(key) = context.and_then(|ctx| ctx.get("key").cloned()) else {
            return Ok(response.image);
        };
        let decoded =
            crypto::decode_xor_image(&response.image.data(), &key).map_err(AidokuError::message)?;
        Ok(ImageRef::new(&decoded))
    }
}

impl DeepLinkHandler for MangaPlusFr {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(crypto::parse_deep_link(&url))
    }
}

register_source!(
    MangaPlusFr,
    ListingProvider,
    ImageRequestProvider,
    PageImageProcessor,
    DeepLinkHandler
);
