//! Aidoku HTTP and SwiftSoup DOM adapter for SushiScan.

use crate::parser::{
    BASE_URL, SITE_NAME, apply_metadata_rows, build_card_manga, build_chapter, build_listing_url,
    build_search_url, collect_search_params, extract_page_urls, finalize_chapters,
};
use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{String, Vec},
    imports::{
        html::{Document, Element, Html},
        std::current_date,
    },
};
use common::{
    http::{get_request, send_html, send_string},
    text::{decode_html_entities, join_url, normalize_whitespace},
};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-src")
        .or_else(|| img.attr("data-lazy-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .filter(|s| !s.trim().is_empty() && !s.starts_with("data:"))
}

fn parse_catalog_doc(doc: &Document) -> MangaPageResult {
    let entries = doc
        .select("div.listupd div.bs div.bsx, div.listo div.bs div.bsx")
        .map(|list| {
            list.filter_map(|el| {
                let link = el.select_first("a")?;
                let href = link.attr("href")?;
                let title = el
                    .select_first("div.tt")
                    .and_then(|t| t.text())
                    .or_else(|| link.attr("title"))
                    .unwrap_or_default();
                let cover = el.select_first("img").and_then(|img| img_attr(&img));
                build_card_manga(&href, &title, cover)
            })
            .collect()
        })
        .unwrap_or_default();

    let has_next_page = doc
        .select_first("div.pagination a.next, div.hpage a.r")
        .is_some();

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
    let params = collect_search_params(&filters);
    let url = build_search_url(query.as_deref(), page, &params);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_catalog_doc(&doc))
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    let url = build_listing_url(listing_id, page);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_catalog_doc(&doc))
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let url = join_url(BASE_URL, &manga.key);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;

    if needs_details {
        if let Some(title) = doc.select_first("h1.entry-title").and_then(|el| el.text()) {
            let clean = normalize_whitespace(&decode_html_entities(&title));
            if !clean.is_empty() {
                manga.title = clean;
            }
        }
        if let Some(cover) = doc.select_first("div.thumb img").and_then(|el| img_attr(&el)) {
            manga.cover = Some(join_url(BASE_URL, &cover));
        }

        let mut rows: Vec<(String, String)> = Vec::new();
        if let Some(trs) = doc.select("table.infotable tr") {
            for tr in trs {
                if let (Some(k), Some(v)) = (
                    tr.select_first("td:first-child").and_then(|e| e.text()),
                    tr.select_first("td:last-child").and_then(|e| e.text()),
                ) {
                    rows.push((k, v));
                }
            }
        }
        if let Some(divs) = doc.select("div.imptdt, div.fmed") {
            for item in divs {
                let label = item
                    .select_first("b, span")
                    .and_then(|e| e.text())
                    .unwrap_or_default();
                let val = item
                    .select_first("i, a, span:last-child")
                    .and_then(|e| e.text())
                    .or_else(|| item.own_text())
                    .unwrap_or_default();
                if !label.is_empty() && !val.is_empty() {
                    rows.push((label, val));
                }
            }
        }

        let genres: Vec<String> = doc
            .select("div.seriestugenre a, span.mgen a")
            .map(|els| els.filter_map(|e| e.text()).collect())
            .unwrap_or_default();

        if let Some(desc_el) = doc.select_first("div.entry-content[itemprop=description]") {
            let paragraphs: Vec<String> = desc_el
                .select("p")
                .map(|ps| {
                    ps.filter_map(|p| p.text())
                        .map(|t| normalize_whitespace(&decode_html_entities(&t)))
                        .filter(|t| !t.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let desc = if paragraphs.is_empty() {
                desc_el
                    .text()
                    .map(|t| normalize_whitespace(&decode_html_entities(&t)))
                    .unwrap_or_default()
            } else {
                paragraphs.join("\n\n")
            };
            if !desc.is_empty() {
                manga.description = Some(desc);
            }
        }

        manga.url = Some(url.clone());
        apply_metadata_rows(&mut manga, &rows, genres);
    }

    if needs_chapters {
        let now_ts = current_date() as i64;
        let mut chapters: Vec<Chapter> = doc
            .select("div#chapterlist ul li")
            .map(|items| {
                items
                    .filter_map(|li| {
                        let link = li.select_first("a")?;
                        let href = link.attr("href")?;
                        let name = li
                            .select_first("span.chapternum")
                            .and_then(|s| s.text())
                            .or_else(|| link.text())
                            .unwrap_or_default();
                        let date = li.select_first("span.chapterdate").and_then(|s| s.text());
                        build_chapter(&href, &name, date.as_deref(), now_ts)
                    })
                    .collect()
            })
            .unwrap_or_default();
        finalize_chapters(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let url = join_url(BASE_URL, &chapter.key);
    let html = send_string(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    let fallback = if extract_page_urls(&html, &[]).is_empty() {
        Html::parse_with_url(&html, &url)
            .ok()
            .and_then(|doc| doc.select("div#readerarea img"))
            .map(|imgs| imgs.filter_map(|img| img_attr(&img)).collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    Ok(extract_page_urls(&html, &fallback)
        .into_iter()
        .map(|img_url| Page {
            content: PageContent::url(img_url),
            ..Default::default()
        })
        .collect())
}
