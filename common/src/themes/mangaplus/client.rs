//! Aidoku HTTP and Protobuf adapter for MANGA Plus FR.

use super::crypto::{generate_session_token, matches_language_for, paginate_titles};
use super::models::{BASE_URL, Language, MangaPlusResponse, SuccessResult, Title};
use aidoku::{
    AidokuError, Chapter, Manga, MangaPageResult, Page, PageContent, PageContext, Result,
    alloc::{
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    },
    imports::{defaults::defaults_get, net::Request, std::current_date},
};
use crate::{
    constants::{DEFAULT_ACCEPT_JSON, DESKTOP_USER_AGENT},
    http::send_checked,
};
use hashbrown::HashSet;

pub const WEB_API_URL: &str = "https://jumpg-webapi.tokyo-cdn.com/api";
pub const SITE_NAME: &str = "MANGA Plus FR";
pub const ITEMS_PER_PAGE: usize = 20;

fn include_english_setting() -> bool {
    defaults_get::<bool>("includeEnglish").unwrap_or(false)
}

fn image_quality_setting() -> String {
    defaults_get::<String>("imageQuality")
        .filter(|s| matches!(s.as_str(), "high" | "super_high" | "low"))
        .unwrap_or_else(|| String::from("high"))
}

fn split_pages_setting() -> &'static str {
    if defaults_get::<bool>("splitPages").unwrap_or(false) {
        "yes"
    } else {
        "no"
    }
}

pub fn api_request(url: &str, site_name: &str) -> Result<SuccessResult> {
    let token = generate_session_token(current_date() as u64);
    let req = Request::get(url)?
        .header("User-Agent", DESKTOP_USER_AGENT)
        .header("Accept", DEFAULT_ACCEPT_JSON)
        .header("Accept-Language", "fr-FR,fr;q=0.9,en-US;q=0.8")
        .header("Origin", BASE_URL)
        .header("Referer", &format!("{BASE_URL}/"))
        .header("Session-Token", &token);
    let response = send_checked(req, site_name)?;
    let bytes = response.get_data()?;
    MangaPlusResponse::decode_bytes(&bytes)?.into_success("Échec de la requête MANGA Plus")
}

pub fn fetch_search_titles(
    query: Option<String>,
    primary_lang: Language,
    site_name: &str,
) -> Result<Vec<Title>> {
    let include_en = primary_lang != Language::English && include_english_setting();
    let trimmed_q = query.as_deref().map(str::trim).unwrap_or("");

    if let Some(title_id) = trimmed_q.strip_prefix("id:") {
        let url = format!("{WEB_API_URL}/title_detailV3?title_id={title_id}&clang=eng");
        let res = api_request(&url, site_name)?;
        if let Some(details) = res.title_detail_view {
            if matches_language_for(&details.title, primary_lang, include_en) {
                return Ok(vec![details.title]);
            }
            return Ok(Vec::new());
        }
    }

    let url = format!("{WEB_API_URL}/title_list/all_v3?type=serializing&lang=eng&clang=eng");
    let res = api_request(&url, site_name)?;
    let Some(all_titles) = res.all_titles_view_v3 else {
        return Err(AidokuError::message(
            "Impossible de charger le catalogue MANGA Plus.",
        ));
    };

    let filtered: Vec<Title> = all_titles
        .titles
        .into_iter()
        .map(|entry| entry.title)
        .filter(|title| matches_language_for(title, primary_lang, include_en))
        .collect();

    if trimmed_q.is_empty() {
        return Ok(filtered);
    }

    let needle = trimmed_q.to_lowercase();
    Ok(filtered
        .into_iter()
        .filter(|title| {
            title.name.to_lowercase().contains(&needle)
                || title
                    .author
                    .as_ref()
                    .is_some_and(|a| a.to_lowercase().contains(&needle))
        })
        .collect())
}

pub fn fetch_listing_titles(
    listing_id: &str,
    primary_lang: Language,
    site_name: &str,
) -> Result<Vec<Title>> {
    let include_en = primary_lang != Language::English && include_english_setting();
    let mut seen = HashSet::new();

    match listing_id {
        "Updates" => {
            let url = format!("{WEB_API_URL}/web/web_homeV4?lang=eng&clang=eng");
            let view = api_request(&url, site_name)?
                .web_home_view
                .ok_or_else(|| AidokuError::message("Impossible de charger les sorties."))?;
            Ok(view
                .groups
                .into_iter()
                .flat_map(|g| g.titles)
                .filter_map(|t| t.into_title())
                .filter(|t| matches_language_for(t, primary_lang, include_en))
                .filter(|t| seen.insert(t.title_id))
                .collect())
        }
        "Ranking" => {
            let url = format!("{WEB_API_URL}/title_list/rankingV2?lang=eng&type=hottest&clang=eng");
            let view = api_request(&url, site_name)?
                .title_ranking_view
                .ok_or_else(|| AidokuError::message("Impossible de charger le classement."))?;
            Ok(view
                .ranked_titles
                .into_iter()
                .flat_map(|g| g.titles)
                .filter(|t| matches_language_for(t, primary_lang, include_en))
                .filter(|t| seen.insert(t.title_id))
                .collect())
        }
        _ => Err(AidokuError::message("Listing MANGA Plus inconnu.")),
    }
}

pub fn fetch_manga_update(
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
    site_name: &str,
) -> Result<Manga> {
    let url = format!("{WEB_API_URL}/title_detailV3?title_id={}&clang=eng", manga.key);
    let details = api_request(&url, site_name)?
        .title_detail_view
        .ok_or_else(|| AidokuError::message("Détails MANGA Plus introuvables."))?;

    let is_fr = details.title.language() == Some(Language::French);
    if needs_chapters {
        let lang_code = if is_fr { "fr" } else { "en" };
        let chapters: Vec<Chapter> = details
            .chapter_list()
            .into_iter()
            .filter(|c| !c.is_expired())
            .cloned()
            .map(|c| {
                let mut ch: Chapter = c.into();
                ch.language = Some(lang_code.to_string());
                ch
            })
            .rev()
            .collect();
        manga.chapters = Some(chapters);
    }

    if needs_details {
        manga.copy_from(details.into());
    }
    Ok(manga)
}

pub fn fetch_page_list(chapter: Chapter, site_name: &str) -> Result<Vec<Page>> {
    let url = format!(
        "{WEB_API_URL}/manga_viewer_v3?chapter_id={}&split={}&img_quality={}&clang=eng",
        chapter.key,
        split_pages_setting(),
        image_quality_setting()
    );
    let viewer = api_request(&url, site_name)?
        .manga_viewer
        .ok_or_else(|| AidokuError::message("Lecteur MANGA Plus introuvable."))?;

    let token = viewer.view_token.unwrap_or_default();
    Ok(viewer
        .pages
        .into_iter()
        .filter_map(|p| p.manga_page)
        .map(|mp| {
            let mut ctx = PageContext::new();
            if !token.is_empty() {
                ctx.insert(String::from("view_token"), token.clone());
            }
            if let Some(key) = mp.encryption_key {
                ctx.insert(String::from("key"), key);
            }
            Page {
                content: PageContent::url_context(mp.image_url, ctx),
                ..Default::default()
            }
        })
        .collect())
}

pub fn page_result(titles: &[Title], page: i32) -> MangaPageResult {
    paginate_titles(titles, page, ITEMS_PER_PAGE)
}
