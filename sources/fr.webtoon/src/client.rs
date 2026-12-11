//! Aidoku HTTP and SwiftSoup DOM adapter for WEBTOON FR.

use crate::parser::{
    BASE_URL, MOBILE_BASE_URL, SITE_NAME, apply_details, build_card_manga, build_episodes_api_url,
    build_genres_url, build_search_url, extract_genre_and_sort, extract_title_no,
    normalize_reader_images, parse_episodes_json,
};
use aidoku::{
    AidokuError, Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    imports::html::{Document, Element},
};
use common::{
    constants::MOBILE_USER_AGENT,
    http::{get_request, send_html, send_string},
};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-url")
        .or_else(|| img.attr("data-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn parse_genres_doc(doc: &Document, genre_filter: Option<&str>) -> MangaPageResult {
    let mut entries: Vec<Manga> = Vec::new();
    if let Some(links) = doc.select("a.link._genre_title_a, ul.card_lst li a") {
        for link in links {
            if let Some(wanted) = genre_filter
                && let Some(actual) = link.attr("data-genre")
                && !actual.eq_ignore_ascii_case(wanted)
            {
                continue;
            }
            let Some(href) = link.attr("href") else {
                continue;
            };
            let img = link.select_first("img");
            let title = link
                .select_first("p.subj")
                .and_then(|p| p.text())
                .or_else(|| img.as_ref().and_then(|i| i.attr("alt")))
                .unwrap_or_default();
            let cover = img.and_then(|i| img_attr(&i));
            if let Some(card) = build_card_manga(&href, &title, cover)
                && !entries.iter().any(|existing| existing.key == card.key)
            {
                entries.push(card);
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
    if let Some(q) = query.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let url = build_search_url(q, page);
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        let entries = doc
            .select("ul.card_lst li a")
            .map(|links| {
                links
                    .filter_map(|a| {
                        let href = a.attr("href")?;
                        let img = a.select_first("img");
                        let title = a
                            .select_first("p.subj")
                            .and_then(|p| p.text())
                            .or_else(|| img.as_ref().and_then(|i| i.attr("alt")))
                            .unwrap_or_default();
                        build_card_manga(&href, &title, img.and_then(|i| img_attr(&i)))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let has_next_page = doc.select_first(".paginate a.pg_next").is_some();
        return Ok(MangaPageResult {
            entries,
            has_next_page,
        });
    }

    if page > 1 {
        return Ok(MangaPageResult::default());
    }
    let (sort_order, genre_filter) = extract_genre_and_sort(&filters);
    let url = build_genres_url(sort_order);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_genres_doc(&doc, genre_filter.as_deref()))
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    if page > 1 {
        return Ok(MangaPageResult::default());
    }
    let sort = match listing_id {
        "latest" => "UPDATE",
        "top" => "LIKEIT",
        _ => "MANA",
    };
    let url = build_genres_url(sort);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    Ok(parse_genres_doc(&doc, None))
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    if needs_details {
        let url = format!("{BASE_URL}{}", manga.key);
        let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
        let title = doc.select_first("h1.subj").and_then(|e| e.text());
        let cover = doc
            .select_first("meta[property=\"og:image\"]")
            .and_then(|m| m.attr("content"))
            .or_else(|| {
                doc.select_first(".detail_header .thmb img")
                    .and_then(|img| img_attr(&img))
            });
        let author_area = doc.select_first(".author_area").and_then(|e| e.text());
        let summary = doc.select_first("p.summary").and_then(|e| e.text());
        let genres = doc
            .select(".detail_header .genre, .info .genre")
            .map(|els| els.filter_map(|e| e.text()).collect())
            .unwrap_or_default();
        let day_info = doc.select_first(".day_info").and_then(|e| e.text());

        apply_details(
            &mut manga,
            title.as_deref(),
            cover.as_deref(),
            author_area.as_deref(),
            summary.as_deref(),
            genres,
            day_info.as_deref(),
        );
    }

    if needs_chapters {
        let Some(title_no) = extract_title_no(&manga.key) else {
            return Err(AidokuError::message(
                "Identifiant title_no introuvable pour cette série WEBTOON.",
            ));
        };
        let api_url = build_episodes_api_url(&title_no);
        let mut req = get_request(&api_url, Some(&format!("{MOBILE_BASE_URL}/")))?;
        req.set_header("User-Agent", MOBILE_USER_AGENT);
        req.set_header("Accept", "application/json, text/plain, */*");
        let raw = send_string(req, SITE_NAME)?;
        let chapters = parse_episodes_json(&raw).map_err(AidokuError::message)?;
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let url = format!("{BASE_URL}{}", chapter.key);
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;
    let raw_urls: Vec<String> = doc
        .select("#_imageList img._images")
        .map(|imgs| imgs.filter_map(|img| img_attr(&img)).collect())
        .unwrap_or_default();

    Ok(normalize_reader_images(&raw_urls)
        .into_iter()
        .map(|img_url| Page {
            content: PageContent::url(img_url),
            ..Default::default()
        })
        .collect())
}
