//! Aidoku HTTP and SwiftSoup DOM adapter for Manga-Scantrad.

use crate::parser::{
    BASE_URL, SITE_NAME, apply_details, build_card_manga, build_catalog_url, build_chapter,
    build_listing_url, finalize_chapters, normalize_slug,
};
use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    imports::{
        html::{Document, Element},
        std::current_date,
    },
};
use common::http::{get_request, post_form_request, send_html};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-mst-reader-src")
        .or_else(|| img.attr("data-src"))
        .or_else(|| img.attr("data-lazy-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn parse_catalog_doc(doc: &Document) -> MangaPageResult {
    let mut entries: Vec<Manga> = Vec::new();

    if let Some(cards) = doc.select("div.page-item-detail, div.c-tabs-item__content") {
        for card in cards {
            let link = card
                .select_first(".post-title a, .item-thumb a, .tab-thumb a, a[href*=\"/manga/\"]");
            let Some(a) = link else {
                continue;
            };
            let Some(href) = a.attr("href") else {
                continue;
            };
            let img = card.select_first("img");
            let title = a
                .attr("title")
                .filter(|t| !t.trim().is_empty())
                .or_else(|| card.select_first(".post-title a").and_then(|el| el.text()))
                .or_else(|| a.text())
                .unwrap_or_default();
            let cover = img.and_then(|i| img_attr(&i));
            if let Some(manga) = build_card_manga(&href, &title, cover)
                && !entries.iter().any(|existing| existing.key == manga.key)
            {
                entries.push(manga);
            }
        }
    }

    let has_next_page = doc
        .select_first("div.nav-previous a, a.nextpostslink, a.next.page-numbers")
        .is_some()
        || !entries.is_empty();

    MangaPageResult {
        entries,
        has_next_page,
    }
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let url = build_catalog_url(query.as_deref(), page, &filters);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_catalog_doc(&doc))
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    let url = build_listing_url(listing_id, page);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_catalog_doc(&doc))
}

fn parse_chapters_doc(doc: &Document, now_ts: i64) -> Vec<Chapter> {
    doc.select("li.wp-manga-chapter")
        .map(|items| {
            items
                .filter_map(|li| {
                    let link = li.select_first("a")?;
                    let href = link.attr("href")?;
                    let name = link.text().unwrap_or_default();
                    let date = li
                        .select_first("span.chapter-release-date a")
                        .and_then(|a| a.attr("title"))
                        .or_else(|| {
                            li.select_first("span.chapter-release-date")
                                .and_then(|s| s.text())
                        });
                    build_chapter(&href, &name, date.as_deref(), now_ts)
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let slug = normalize_slug(&manga.key).unwrap_or_else(|| manga.key.clone());
    manga.key = slug.clone();
    let series_url = format!("{BASE_URL}/manga/{slug}/");
    let doc = send_html(get_request(&series_url, Some(BASE_URL))?, SITE_NAME)?;

    if needs_details {
        let title = doc
            .select_first("div.post-title h1")
            .and_then(|el| el.text());
        let cover = doc
            .select_first("div.summary_image img")
            .and_then(|img| img_attr(&img));

        let infos: Vec<(String, String)> = doc
            .select("div.post-content_item")
            .map(|items| {
                items
                    .filter_map(|item| {
                        let label = item.select_first(".summary-heading")?.text()?;
                        let value = item.select_first(".summary-content")?.text()?;
                        Some((label, value))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let synopsis = doc
            .select_first("div.summary__content")
            .and_then(|el| el.text());

        let genres: Vec<String> = doc
            .select("div.genres-content a")
            .map(|els| els.filter_map(|e| e.text()).collect())
            .unwrap_or_default();

        apply_details(
            &mut manga,
            title.as_deref(),
            cover.as_deref(),
            &infos,
            synopsis.as_deref(),
            genres,
        );
    }

    if needs_chapters {
        let now_ts = current_date() as i64;
        let ajax_url = format!("{series_url}ajax/chapters/");
        let mut req = post_form_request(&ajax_url, "", Some(&series_url))?;
        req.set_header("Origin", BASE_URL);
        let mut chapters = match send_html(req, SITE_NAME) {
            Ok(ajax_doc) => parse_chapters_doc(&ajax_doc, now_ts),
            Err(_) => Vec::new(),
        };
        if chapters.is_empty() {
            chapters = parse_chapters_doc(&doc, now_ts);
        }
        finalize_chapters(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let url = format!("{BASE_URL}/manga/{}/?style=list", chapter.key);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    let urls: Vec<String> = doc
        .select("div.reading-content img.wp-manga-chapter-img")
        .map(|imgs| imgs.filter_map(|img| img_attr(&img)).collect())
        .unwrap_or_default();

    Ok(urls
        .into_iter()
        .map(|img_url| Page {
            content: PageContent::url(img_url),
            ..Default::default()
        })
        .collect())
}
