//! Aidoku HTTP and SwiftSoup DOM adapter for Toonaki.

use crate::parser::{
    BASE_URL, LANG_BASE_URL, SITE_NAME, apply_jsonld_details, build_card_manga, build_chapter,
    build_listing_url, build_search_url, extract_reader_pages, extract_series_slug,
    finalize_chapters,
};
use aidoku::{
    AidokuError, Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    imports::{
        html::{Document, Element, Html},
        std::current_date,
    },
};
use common::http::{get_request, send_html, send_string};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("abs:src")
        .or_else(|| img.attr("src"))
        .or_else(|| img.attr("data-src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn parse_cards_doc(doc: &Document) -> MangaPageResult {
    let mut entries: Vec<Manga> = Vec::new();

    if let Some(links) = doc.select("a[href^=\"/fr/\"]") {
        for link in links {
            let Some(href) = link.attr("href") else {
                continue;
            };
            if extract_series_slug(&href).is_none() {
                continue;
            }
            let title = link
                .select_first("h3, h2")
                .and_then(|el| el.text())
                .or_else(|| link.select_first("img").and_then(|img| img.attr("alt")))
                .or_else(|| link.text())
                .unwrap_or_default();
            let cover = link.select_first("img").and_then(|img| img_attr(&img));

            if let Some(card) = build_card_manga(&href, &title, cover) {
                if let Some(existing) = entries.iter_mut().find(|m| m.key == card.key) {
                    if existing.cover.is_none() && card.cover.is_some() {
                        existing.cover = card.cover;
                    }
                    if existing.title.len() < card.title.len() {
                        existing.title = card.title;
                    }
                } else {
                    entries.push(card);
                }
            }
        }
    }

    MangaPageResult {
        entries,
        has_next_page: false,
    }
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    if page > 1 {
        return Ok(MangaPageResult::default());
    }
    let url = build_search_url(query.as_deref(), &filters);
    let doc = send_html(get_request(&url, Some(LANG_BASE_URL))?, SITE_NAME)?;
    Ok(parse_cards_doc(&doc))
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    if page > 1 {
        return Ok(MangaPageResult::default());
    }
    let url = build_listing_url(listing_id);
    let doc = send_html(get_request(&url, Some(LANG_BASE_URL))?, SITE_NAME)?;
    Ok(parse_cards_doc(&doc))
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let slug = extract_series_slug(&format!("/fr/{}", manga.key))
        .unwrap_or_else(|| manga.key.clone());
    manga.key = slug.clone();
    let series_url = format!("{LANG_BASE_URL}/{slug}");
    let doc = send_html(get_request(&series_url, Some(LANG_BASE_URL))?, SITE_NAME)?;

    if needs_details {
        let jsonld_blocks: Vec<String> = doc
            .select("script[type=\"application/ld+json\"]")
            .map(|scripts| {
                scripts
                    .filter_map(|s| s.data().or_else(|| s.html()))
                    .collect()
            })
            .unwrap_or_default();

        let fallback_title = doc.select_first("h1").and_then(|h| h.text());
        let status_hint = doc
            .select("span, div, p")
            .and_then(|els| {
                els.into_iter().find_map(|el| {
                    let txt = el.own_text()?;
                    let lower = txt.to_lowercase();
                    if matches!(
                        lower.trim(),
                        "en cours" | "terminé" | "termine" | "en pause" | "abandonné"
                    ) {
                        Some(txt)
                    } else {
                        None
                    }
                })
            });

        apply_jsonld_details(
            &mut manga,
            &jsonld_blocks,
            fallback_title.as_deref(),
            status_hint.as_deref(),
        );
    }

    if needs_chapters {
        let now_ts = current_date() as i64;
        let prefix = format!("/fr/{slug}/");
        let selector = format!("a[href^=\"{prefix}\"]");
        let raw_chapters: Vec<Chapter> = doc
            .select(&selector)
            .map(|links| {
                links
                    .filter_map(|a| {
                        let href = a.attr("href")?;
                        let label = a
                            .select_first("span")
                            .and_then(|s| s.text())
                            .or_else(|| a.text())
                            .unwrap_or_default();
                        let date = a.select_first("div.sm\\:block, span.text-xs").and_then(|d| d.text());
                        build_chapter(&href, &label, date.as_deref(), now_ts)
                    })
                    .collect()
            })
            .unwrap_or_default();

        manga.chapters = Some(finalize_chapters(raw_chapters));
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let url = format!("{LANG_BASE_URL}/{}", chapter.key);
    let html = send_string(get_request(&url, Some(LANG_BASE_URL))?, SITE_NAME)?;
    let doc = Html::parse_with_url(&html, &url)?;

    let dom_imgs: Vec<String> = doc
        .select("main img")
        .map(|imgs| imgs.filter_map(|img| img_attr(&img)).collect())
        .unwrap_or_default();

    let urls = extract_reader_pages(&html, &dom_imgs).map_err(AidokuError::message)?;
    Ok(urls
        .into_iter()
        .map(|img_url| Page {
            content: PageContent::url(img_url),
            ..Default::default()
        })
        .collect())
}

pub fn default_referer() -> String {
    format!("{BASE_URL}/")
}
