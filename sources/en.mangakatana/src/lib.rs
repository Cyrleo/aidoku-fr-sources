#![cfg_attr(target_family = "wasm", no_std)]

extern crate alloc;

pub mod parser;

use aidoku::{
    Chapter, DeepLinkHandler, DeepLinkResult, FilterValue, ImageRequestProvider, Listing,
    ListingProvider, Manga, MangaPageResult, Page, PageContext, Result, Source,
    alloc::{String, Vec, format},
    imports::net::Request,
    register_source,
};
use common::http::{get_request, image_request, send_html, send_string};
use parser::{
    BASE_URL, build_search_url, parse_chapter_images_js, parse_chapters, parse_deep_link,
    parse_manga_details, parse_manga_list,
};

const SITE_NAME: &str = "MangaKatana";

struct MangaKatana;

impl Source for MangaKatana {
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
        Ok(parse_manga_list(&doc))
    }

    fn get_manga_update(
        &self,
        mut manga: Manga,
        needs_details: bool,
        needs_chapters: bool,
    ) -> Result<Manga> {
        if needs_details || needs_chapters {
            let url = format!("{BASE_URL}/manga/{}", manga.key);
            let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
            if needs_details {
                manga.copy_from(parse_manga_details(&doc, &manga.key));
            }
            if needs_chapters {
                manga.chapters = Some(parse_chapters(&doc));
            }
        }
        Ok(manga)
    }

    fn get_page_list(&self, _manga: Manga, chapter: Chapter) -> Result<Vec<Page>> {
        let url = format!("{BASE_URL}/manga/{}", chapter.key);
        let html = send_string(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        Ok(parse_chapter_images_js(&html))
    }
}

impl ListingProvider for MangaKatana {
    fn get_manga_list(&self, listing: Listing, page: i32) -> Result<MangaPageResult> {
        let url = build_search_url(None, page, Some(&listing.id));
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        Ok(parse_manga_list(&doc))
    }
}

impl ImageRequestProvider for MangaKatana {
    fn get_image_request(&self, url: String, _context: Option<PageContext>) -> Result<Request> {
        image_request(&url, &format!("{BASE_URL}/"), Some(BASE_URL))
    }
}

impl DeepLinkHandler for MangaKatana {
    fn handle_deep_link(&self, url: String) -> Result<Option<DeepLinkResult>> {
        Ok(parse_deep_link(&url))
    }
}

register_source!(
    MangaKatana,
    ListingProvider,
    ImageRequestProvider,
    DeepLinkHandler
);
