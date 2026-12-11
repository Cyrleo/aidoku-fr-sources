//! Aidoku HTTP and SwiftSoup DOM adapter for Mangas-Origines.

use crate::parser::{
    BASE_URL, MANGA_PATH, SITE_NAME, apply_details, build_card_manga, build_chapter,
    build_listing_form, build_search_form, chapter_web_url, collect_search_state,
    finalize_chapters, manga_web_url,
};
use aidoku::{
    Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, Result,
    alloc::{
        Vec, format,
        string::{String, ToString},
    },
    imports::{
        html::{Element, Html},
        std::current_date,
    },
};
use common::{
    http::{get_request, post_form_request, send_html, send_string},
    text::join_url,
    themes::origines::{parse_catalogue_response, to_manga_slug},
};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-src")
        .or_else(|| img.attr("data-lazy-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

fn ajax_endpoint() -> String {
    format!("{BASE_URL}/wp-admin/admin-ajax.php")
}

fn fetch_catalogue(form_body: &str) -> Result<MangaPageResult> {
    let raw = send_string(
        post_form_request(&ajax_endpoint(), form_body, Some(BASE_URL))?,
        SITE_NAME,
    )?;
    let data = parse_catalogue_response(&raw)?;
    let doc = Html::parse_fragment_with_url(&data.html, BASE_URL)?;

    let entries = doc
        .select("a.ori-card")
        .map(|cards| {
            cards
                .filter_map(|card| {
                    let href = card.attr("href")?;
                    let title = card.select_first("span.ori-card-title")?.text()?;
                    let cover = card.select_first("img").and_then(|img| img_attr(&img));
                    build_card_manga(&href, &title, cover)
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(MangaPageResult {
        entries,
        has_next_page: data.more,
    })
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let state = collect_search_state(query.as_deref(), &filters);
    let form = build_search_form(page, &state);
    fetch_catalogue(&form)
}

pub fn fetch_listing(listing_id: &str, page: i32) -> Result<MangaPageResult> {
    let form = build_listing_form(listing_id, page);
    fetch_catalogue(&form)
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let slug = to_manga_slug(&manga.key, &crate::parser::KNOWN_PATHS);
    let series_url = manga_web_url(&slug);

    if needs_details {
        let doc = send_html(get_request(&series_url, Some(BASE_URL))?, SITE_NAME)?;
        let title = doc.select_first("h1.ori-sr-title").and_then(|e| e.text());
        let cover = doc
            .select_first("div.ori-sr-cover img")
            .and_then(|e| img_attr(&e));

        let infos: Vec<(String, String)> = doc
            .select("div.ori-sr-infos dt")
            .map(|dts| {
                dts.filter_map(|dt| {
                    let key = dt.text()?;
                    let val = dt.next().and_then(|dd| dd.text()).unwrap_or_default();
                    Some((key, val))
                })
                .collect()
            })
            .unwrap_or_default();

        let synopsis: Vec<String> = doc
            .select("div.ori-sr-syn-texte p")
            .map(|ps| ps.filter_map(|p| p.text()).collect())
            .unwrap_or_default();

        let genres: Vec<String> = doc
            .select("div.ori-sr-genres a.ori-sr-genre")
            .map(|els| els.filter_map(|e| e.text()).collect())
            .unwrap_or_default();

        apply_details(
            &mut manga,
            title.as_deref(),
            cover.as_deref(),
            &infos,
            &synopsis,
            genres,
        );
    }

    if needs_chapters {
        let chapters_url = format!("{BASE_URL}/{MANGA_PATH}/{slug}/ajax/chapters/");
        let doc = send_html(
            post_form_request(&chapters_url, "", Some(&series_url))?,
            SITE_NAME,
        )?;
        let now_ts = current_date() as i64;
        let mut chapters: Vec<Chapter> = doc
            .select("div.ori-chl-row")
            .map(|rows| {
                rows.filter_map(|row| {
                    let link = row.select_first("a.ori-chl-corps")?;
                    let href = link.attr("href")?;
                    let name = row
                        .select_first("span.ori-chl-nom")
                        .and_then(|e| e.text())
                        .or_else(|| link.text())
                        .unwrap_or_default();
                    let date = row.select_first("span.ori-chl-date").and_then(|e| {
                        e.attr("title")
                            .filter(|s| !s.trim().is_empty())
                            .or_else(|| e.text())
                    });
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
    let url = format!("{}?style=list", chapter_web_url(&chapter.key));
    let doc = send_html(get_request(&url, Some(BASE_URL))?, SITE_NAME)?;

    let pages = doc
        .select("div.reading-content img.wp-manga-chapter-img")
        .map(|imgs| {
            imgs.filter_map(|img| img_attr(&img))
                .map(|src| Page {
                    content: PageContent::url(join_url(BASE_URL, &src)),
                    ..Default::default()
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(pages)
}
