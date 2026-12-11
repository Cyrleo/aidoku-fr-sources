//! Aidoku HTTP and SwiftSoup DOM adapter for Scan-Manga.

use crate::decode::{decode_lel_payload, extract_chapter_id, extract_embedded_lel_payload};
use crate::parser::{
    BASE_MOBILE_URL, BASE_WEB_URL, SEARCH_JSON_URL, SITE_NAME, apply_details, build_card_manga,
    build_chapter, finalize_chapters, parse_search_json,
};
use aidoku::{
    AidokuError, Chapter, FilterValue, Manga, MangaPageResult, Page, PageContent, PageContext,
    Result,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::encode_uri_component,
    imports::html::{Element, Html},
};
use common::{
    cloudflare::is_cloudflare_body,
    http::{get_request, send_html, send_string},
    text::join_url,
};

fn img_attr(img: &Element) -> Option<String> {
    img.attr("data-original")
        .or_else(|| img.attr("data-src"))
        .or_else(|| img.attr("abs:src"))
        .or_else(|| img.attr("src"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with("data:"))
}

pub fn fetch_search_manga_list(
    query: Option<String>,
    page: i32,
    _filters: Vec<FilterValue>,
) -> Result<MangaPageResult> {
    let trimmed = query.unwrap_or_default();
    let q = trimmed.trim();
    if q.is_empty() {
        return fetch_listing("popular", page);
    }

    let url = format!("{SEARCH_JSON_URL}?term={}", encode_uri_component(q));
    let mut req = get_request(&url, Some(&format!("{BASE_WEB_URL}/")))?;
    req.set_header("Accept", "application/json; charset=UTF-8");
    let raw = send_string(req, SITE_NAME)?;
    let entries = parse_search_json(&raw).map_err(AidokuError::message)?;

    Ok(MangaPageResult {
        entries,
        has_next_page: false,
    })
}

pub fn fetch_listing(listing_id: &str, _page: i32) -> Result<MangaPageResult> {
    if listing_id == "latest" {
        let doc = send_html(get_request(BASE_MOBILE_URL, Some(BASE_MOBILE_URL))?, SITE_NAME)?;
        let entries = doc
            .select("#content_news .publi")
            .map(|els| {
                els.filter_map(|el| {
                    let link = el.select_first("a.l_manga")?;
                    let href = link.attr("href")?;
                    let title = link.text()?;
                    let cover = el.select_first("img").and_then(|img| img_attr(&img));
                    build_card_manga(&href, &title, cover)
                })
                .collect()
            })
            .unwrap_or_default();
        return Ok(MangaPageResult {
            entries,
            has_next_page: false,
        });
    }

    let top_url = format!("{BASE_WEB_URL}/TOP-Manga-Webtoon-47.html");
    let doc = send_html(get_request(&top_url, Some(BASE_WEB_URL))?, SITE_NAME)?;
    let entries = doc
        .select("#liste_series div.image_manga a")
        .map(|links| {
            links
                .filter_map(|a| {
                    let img = a.select_first("img")?;
                    let href = a.attr("href")?;
                    let title = img.attr("title").or_else(|| img.attr("alt"))?;
                    let cover = img_attr(&img);
                    build_card_manga(&href, &title, cover)
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(MangaPageResult {
        entries,
        has_next_page: false,
    })
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> Result<Manga> {
    let url = join_url(BASE_MOBILE_URL, &manga.key);
    let doc = send_html(get_request(&url, Some(BASE_MOBILE_URL))?, SITE_NAME)?;

    if needs_details {
        let title = doc
            .select_first("meta[itemprop=name]")
            .and_then(|m| m.attr("content"));
        let cover = doc
            .select_first("meta[itemprop=image]")
            .and_then(|m| m.attr("content"));
        let author = doc
            .select_first("div[itemprop=author]")
            .and_then(|el| el.parent())
            .and_then(|p| p.own_text());
        let description = doc
            .select_first("div.titres_desc[itemprop=description]")
            .and_then(|el| el.text());

        let genres = doc
            .select_first("span[itemprop=genre]")
            .map(|demo| {
                let mut list = Vec::new();
                if let Some(t) = demo.text() {
                    list.push(t);
                }
                if let Some(extra) = demo.parent().and_then(|p| p.own_text()) {
                    list.extend(extra.split(',').map(|s| s.trim().to_string()));
                }
                list
            })
            .unwrap_or_default();

        let status = doc
            .select("div.titres_souspart")
            .and_then(|parts| {
                parts.into_iter().find_map(|el| {
                    let txt = el.text()?;
                    if txt.to_lowercase().contains("statut") {
                        el.own_text().or(Some(txt))
                    } else {
                        None
                    }
                })
            });

        apply_details(
            &mut manga,
            title.as_deref(),
            cover.as_deref(),
            author.as_deref(),
            description.as_deref(),
            genres,
            status.as_deref(),
        );
    }

    if needs_chapters {
        let mut chapters: Vec<Chapter> = doc
            .select("div.chapt_m")
            .map(|rows| {
                rows.filter_map(|row| {
                    let link = row
                        .select_first("td.publimg span.i a")
                        .or_else(|| row.select_first("td.publimg a[href*=\"/lecture-en-ligne/\"]"))?;
                    let href = link.attr("href")?;
                    if !href.contains("/lecture-en-ligne/") {
                        return None;
                    }
                    let chap_label = link.text().unwrap_or_default();
                    let extra_title = row.select_first("td.publititle").and_then(|t| t.text());
                    build_chapter(&href, &chap_label, extra_title.as_deref())
                })
                .collect()
            })
            .unwrap_or_default();

        if chapters.is_empty() && doc.select_first("div.chapt_m").is_some() {
            return Err(AidokuError::message(
                "Série licenciée sur Scan-Manga : chapitres disponibles uniquement sur les plateformes officielles.",
            ));
        }

        finalize_chapters(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter) -> Result<Vec<Page>> {
    let chapter_url = join_url(BASE_MOBILE_URL, &chapter.key);
    let html = send_string(get_request(&chapter_url, Some(BASE_MOBILE_URL))?, SITE_NAME)?;

    if is_cloudflare_body(&html) {
        return Err(AidokuError::message(
            "Défi Cloudflare sur le lecteur Scan-Manga. Résolvez-le dans la WebView Aidoku puis réessayez.",
        ));
    }

    let mut urls: Vec<String> = Vec::new();
    if let Some(chapter_id) = extract_chapter_id(&chapter_url)
        && let Some(payload) = extract_embedded_lel_payload(&html)
        && let Ok(decoded) = decode_lel_payload(payload, chapter_id)
    {
        urls = decoded;
    }

    if urls.is_empty()
        && let Ok(doc) = Html::parse_with_url(&html, &chapter_url)
        && let Some(imgs) = doc.select("#image_container img, .page_manga img")
    {
        urls = imgs
            .filter_map(|img| img_attr(&img))
            .filter(|u| !u.contains("/lelsec"))
            .map(|u| join_url(BASE_WEB_URL, &u))
            .collect();
    }

    if urls.is_empty() {
        return Err(AidokuError::message(
            "Lecteur Scan-Manga protégé par JS/Cloudflare (/lel/*.json) ou bloqué depuis cette IP. Ouvrez le chapitre dans la WebView Aidoku ou passez par un VPN/proxy résidentiel.",
        ));
    }

    Ok(urls
        .into_iter()
        .map(|url| {
            let mut ctx = PageContext::new();
            ctx.insert(String::from("referer"), chapter_url.clone());
            Page {
                content: PageContent::url_context(url, ctx),
                ..Default::default()
            }
        })
        .collect())
}
