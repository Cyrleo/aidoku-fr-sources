//! Aidoku HTTP and SwiftSoup DOM adapter for Lelscan-VF.

use crate::parser::{
    BASE_URL, SITE_NAME, apply_details, build_card_manga, build_catalog_url, build_chapter,
    build_listing_url, collect_search_params, finalize_chapters, normalize_page_urls,
};
use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        Vec, format,
        string::{String, ToString},
    },
    imports::{
        html::{Document, Element},
        std::current_date,
    },
};
use common::{
    http::{get_request, send_html},
    themes::fuzzydoodle::extract_manga_slug,
};

const MAX_CHAPTER_PAGES: i32 = 50;

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-src")
        .or_else(|| img.attr("data-lazy-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn has_next_pagination(doc: &Document) -> bool {
    doc.select_first("ul.pagination a[rel=next]").is_some()
        || doc
            .select_first("ul.pagination > li:last-child:not(.pagination-disabled) a")
            .is_some()
}

fn parse_catalog_doc(doc: &Document) -> MangaPageResult {
    let entries = doc
        .select("div#card-real")
        .map(|cards| {
            cards
                .filter_map(|card| {
                    let href = card.select_first("a")?.attr("href")?;
                    let cover_img = card.select_first("img");
                    let title = card
                        .select_first("h3.text-sm, h2.text-sm")
                        .and_then(|el| el.text())
                        .or_else(|| cover_img.as_ref().and_then(|i| i.attr("alt")))
                        .unwrap_or_default();
                    build_card_manga(&href, &title, cover_img.and_then(|i| img_attr(&i)))
                })
                .collect()
        })
        .unwrap_or_default();

    MangaPageResult {
        entries,
        has_next_page: has_next_pagination(doc),
    }
}

fn parse_latest_doc(doc: &Document) -> MangaPageResult {
    let entries: Vec<Manga> = doc
        .select("section[aria-labelledby=ls-latest-title] div.ls-card")
        .map(|cards| {
            cards
                .filter_map(|card| {
                    let link = card
                        .select_first("a.ls-title")
                        .or_else(|| card.select_first("a.ls-cover"))?;
                    let href = link.attr("href")?;
                    let img = card.select_first("img");
                    let title = link
                        .text()
                        .or_else(|| img.as_ref().and_then(|i| i.attr("alt")))
                        .unwrap_or_default();
                    build_card_manga(&href, &title, img.and_then(|i| img_attr(&i)))
                })
                .collect()
        })
        .unwrap_or_default();

    if entries.is_empty() {
        return parse_catalog_doc(doc);
    }

    let mut deduped: Vec<Manga> = Vec::with_capacity(entries.len());
    for item in entries {
        if !deduped.iter().any(|existing| existing.key == item.key) {
            deduped.push(item);
        }
    }
    let has_next_page = doc.select_first("a.ls-link[href*=\"page=\"]").is_some()
        || has_next_pagination(doc);

    MangaPageResult {
        entries: deduped,
        has_next_page,
    }
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let params = collect_search_params(&filters);
    let url = build_catalog_url(query.as_deref(), page, &params);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_catalog_doc(&doc))
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    let url = build_listing_url(listing_id, page);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    if listing_id == "latest" {
        Ok(parse_latest_doc(&doc))
    } else {
        Ok(parse_catalog_doc(&doc))
    }
}

fn populate_details(doc: &Document, manga: &mut Manga) {
    let title = doc
        .select_first("main h1")
        .and_then(|h1| h1.own_text().filter(|s| !s.trim().is_empty()).or_else(|| h1.text()));
    let cover = doc
        .select_first("main section div.relative img")
        .and_then(|img| img_attr(&img));

    let infos: Vec<(String, String)> = doc
        .select("main section p.flex.justify-between")
        .map(|ps| {
            ps.filter_map(|p| {
                let label = p.select_first("span")?.text()?;
                let value = p
                    .select_first("a")
                    .and_then(|a| a.text())
                    .or_else(|| p.select_first("span:last-child").and_then(|s| s.text()))?;
                Some((label, value))
            })
            .collect()
        })
        .unwrap_or_default();

    let synopsis = doc
        .select_first("#description")
        .and_then(|el| el.text())
        .or_else(|| doc.select_first("meta[name=description]").and_then(|m| m.attr("content")));

    let alt_title = doc
        .select_first("main h1 + div span.text-sm")
        .and_then(|el| el.text());

    let genres: Vec<String> = doc
        .select("a[href*=\"/manga?genre=\"]")
        .map(|els| els.filter_map(|e| e.text()).collect())
        .unwrap_or_default();

    apply_details(
        manga,
        title.as_deref(),
        cover.as_deref(),
        &infos,
        synopsis.as_deref(),
        alt_title.as_deref(),
        genres,
    );
}

fn parse_chapters_from_doc(doc: &Document, now_ts: i64) -> Vec<Chapter> {
    doc.select("div#chapters-list > a[href]")
        .map(|anchors| {
            anchors
                .filter_map(|a| {
                    let href = a.attr("href")?;
                    let name = a
                        .select_first("div.flex.gap-2 span")
                        .and_then(|s| s.text())
                        .or_else(|| a.text())
                        .unwrap_or_default();
                    let date = a.select_first("span.text-gray-500").and_then(|s| s.text());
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
    let slug = extract_manga_slug(&manga.key).unwrap_or_else(|| manga.key.clone());
    manga.key = slug.clone();
    let series_url = format!("{BASE_URL}/manga/{slug}");
    let first_doc = send_html(get_request(&series_url, Some(BASE_URL))?, SITE_NAME)?;

    if needs_details {
        populate_details(&first_doc, &mut manga);
    }

    if needs_chapters {
        let now_ts = current_date() as i64;
        let mut chapters = parse_chapters_from_doc(&first_doc, now_ts);
        let mut page = 1;
        let mut current_doc = first_doc;

        while has_next_pagination(&current_doc) && page < MAX_CHAPTER_PAGES {
            page += 1;
            let next_url = format!("{series_url}?page={page}");
            current_doc = send_html(get_request(&next_url, Some(&series_url))?, SITE_NAME)?;
            let batch = parse_chapters_from_doc(&current_doc, now_ts);
            if batch.is_empty() {
                break;
            }
            chapters.extend(batch);
        }

        finalize_chapters(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let url = format!("{BASE_URL}/manga/{}", chapter.key);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;

    let raw_attrs: Vec<Option<String>> = doc
        .select("img.chapter-image")
        .map(|imgs| imgs.map(|img| img_attr(&img)).collect())
        .unwrap_or_default();

    Ok(normalize_page_urls(&raw_attrs)
        .into_iter()
        .map(|img_url| Page {
            content: PageContent::url(img_url),
            ..Default::default()
        })
        .collect())
}
