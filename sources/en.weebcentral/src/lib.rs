#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub mod parser;
pub mod urls;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::http::{get_request, image_request, send_html};
use parser::{
    BASE_URL, build_chapters_url, build_images_url, build_search_url, build_series_url,
    parse_chapters, parse_deep_link, parse_manga_details, parse_page_list, parse_search_results,
};

const SITE_NAME: &str = "Weeb Central";

struct WeebCentral;

impl Source for WeebCentral {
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
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        Ok(parse_search_results(&doc))
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if needs_details {
            let url = build_series_url(&manga.key);
            let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
            manga.copy_from(parse_manga_details(&doc, &manga.key));
        }
        if needs_chapters {
            let url = build_chapters_url(&manga.key);
            let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
            manga.chapters = Some(parse_chapters(&doc));
        }
        Ok(manga)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let url = build_images_url(&chapter.key);
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        Ok(parse_page_list(&doc))
    }
}

impl ListingProvider for WeebCentral {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        let url = build_search_url(None, page, Some(&listing.id));
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        Ok(parse_search_results(&doc))
    }
}

impl ImageRequestProvider for WeebCentral {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        image_request(&url, &format!("{BASE_URL}/"), Some(BASE_URL))
    }
}

impl DeepLinkHandler for WeebCentral {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parse_deep_link(&url))
    }
}

register_source!(
    WeebCentral,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
