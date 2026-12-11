//! Aidoku HTTP and SwiftSoup DOM adapter for Anime-Sama (Scans).

use crate::parser::{
    BASE_URL, SITE_NAME, apply_details, build_card_manga, build_catalog_url, build_count_api_url,
    build_page_urls, build_panel_chapters, extract_scan_panels, finalize_chapters,
    normalize_series_key,
};
use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        collections::BTreeMap,
        format,
        string::{String, ToString},
        vec::Vec,
    },
    imports::html::{Document, Element, Html},
};
use common::{
    http::{get_request, send_html, send_string},
    text::join_url,
};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-src")
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn parse_cards(doc: &Document, selector: &str) -> Vec<Manga> {
    doc.select(selector)
        .map(|cards| {
            cards
                .filter_map(|card| {
                    let href = card
                        .attr("data-url")
                        .filter(|s| !s.trim().is_empty())
                        .or_else(|| card.select_first("a").and_then(|a| a.attr("href")))?;
                    let title = card
                        .select_first(".as-carte-titre")
                        .and_then(|e| e.text())
                        .or_else(|| card.attr("data-nom"))
                        .unwrap_or_default();
                    let cover = card
                        .select_first("img")
                        .and_then(|img| img_attr(&img))
                        .or_else(|| card.attr("data-img"));
                    build_card_manga(&href, &title, cover)
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let url = build_catalog_url(query.as_deref(), page, &filters);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    let entries = parse_cards(&doc, "div#list_catalog > div.as-carte");
    let has_next_page = doc
        .select_first("#list_pagination .pagi-actuelle + a")
        .is_some();
    Ok(MangaPageResult {
        entries,
        has_next_page,
    })
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    if listing_id == "latest" {
        let doc = send_html(get_request(BASE_URL, Some(BASE_URL))?, SITE_NAME)?;
        let entries = parse_cards(&doc, "div#containerAjoutsScans > div.as-carte");
        return Ok(MangaPageResult {
            entries,
            has_next_page: false,
        });
    }
    fetch_search_manga_list(None, page, Vec::new())
}

fn fetch_panel_chapters(
    series_key: &str,
    scanlator_label: &str,
    rel_path: &str,
) -> Option<Vec<Chapter>> {
    let panel_url = format!("{}{}/", join_url(BASE_URL, series_key), rel_path);
    let sub_html = send_string(get_request(&panel_url, Some(BASE_URL)).ok()?, SITE_NAME).ok()?;
    let sub_doc = Html::parse_with_url(&sub_html, &panel_url).ok()?;

    let mut oeuvre = sub_doc
        .select_first("#titreOeuvre")
        .and_then(|e| e.own_text().filter(|s| !s.trim().is_empty()).or_else(|| e.text()))
        .unwrap_or_default();

    if oeuvre.trim().is_empty()
        && let Some(main_href) = sub_doc
            .select_first("a:has(#imgOeuvre.grayscale)")
            .and_then(|a| a.attr("href"))
    {
        let main_url = join_url(BASE_URL, &main_href);
        if let Ok(main_doc) =
            get_request(&main_url, Some(&panel_url)).and_then(|r| send_html(r, SITE_NAME))
        {
            oeuvre = main_doc
                .select_first("#titreOeuvre")
                .and_then(|e| e.own_text().or_else(|| e.text()))
                .unwrap_or_default();
        }
    }

    let oeuvre = oeuvre.trim();
    if oeuvre.is_empty() {
        return None;
    }

    let api_url = build_count_api_url(oeuvre);
    let api_raw = send_string(get_request(&api_url, Some(&panel_url)).ok()?, SITE_NAME).ok()?;
    let counts: BTreeMap<String, i32> = serde_json::from_str(&api_raw).unwrap_or_default();

    Some(build_panel_chapters(
        &sub_html,
        oeuvre,
        scanlator_label,
        rel_path,
        series_key,
        &counts,
    ))
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let key = normalize_series_key(&manga.key).unwrap_or_else(|| manga.key.clone());
    manga.key = key.clone();
    let series_url = join_url(BASE_URL, &key);
    let html = send_string(get_request(&series_url, Some(BASE_URL))?, SITE_NAME)?;
    let doc = Html::parse_with_url(&html, &series_url)?;

    if needs_details {
        let title = doc.select_first("h1#titreOeuvre").and_then(|e| e.text());
        let cover = doc.select_first(".oe-affiche img").and_then(|e| img_attr(&e));
        let synopsis = doc.select_first("p#synopsisText").and_then(|e| e.text());

        let mut author = None;
        let mut status = None;
        if let Some(dts) = doc.select("dl.oe-infos dt") {
            for dt in dts {
                let k = dt.text().unwrap_or_default().to_lowercase();
                let v = dt.next().and_then(|dd| dd.text());
                if k.contains("auteur") {
                    author = v;
                } else if k.contains("statut") {
                    status = v;
                }
            }
        }
        let genres: Vec<String> = doc
            .select(".genre-pill")
            .map(|els| els.filter_map(|e| e.text()).collect())
            .unwrap_or_default();

        apply_details(
            &mut manga,
            title.as_deref(),
            cover.as_deref(),
            synopsis.as_deref(),
            author.as_deref(),
            status.as_deref(),
            genres,
        );
    }

    if needs_chapters {
        let panels = extract_scan_panels(&html);
        let mut chapters = Vec::new();
        for (label, rel_path) in panels {
            if let Some(panel_chapters) = fetch_panel_chapters(&key, &label, &rel_path) {
                chapters.extend(panel_chapters);
            }
        }
        finalize_chapters(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let Some((oeuvre, chapter_id)) = chapter.key.split_once('|') else {
        return Ok(Vec::new());
    };
    let api_url = build_count_api_url(oeuvre);
    let raw = send_string(get_request(&api_url, Some(BASE_URL))?, SITE_NAME)?;
    let counts: BTreeMap<String, i32> = serde_json::from_str(&raw)?;
    let count = counts.get(chapter_id).copied().unwrap_or(0);

    Ok(build_page_urls(oeuvre, chapter_id, count)
        .into_iter()
        .map(|url| Page {
            content: PageContent::url(url),
            ..Default::default()
        })
        .collect())
}
