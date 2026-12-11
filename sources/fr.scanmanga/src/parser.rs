//! Pure search DTO, metadata, chapter, and deep-link parsers for Scan-Manga.

use aidoku::{
    Chapter, DeepLinkResult, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use common::{
    chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc},
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
};
use serde::Deserialize;

pub const BASE_MOBILE_URL: &str = "https://m.scan-manga.com";
pub const BASE_WEB_URL: &str = "https://www.scan-manga.com";
pub const SEARCH_JSON_URL: &str = "https://bqj.scan-manga.com/search/quick.json";
pub const STATIC_IMAGE_URL: &str = "https://static.scan-manga.com/img/manga";
pub const SITE_NAME: &str = "Scan-Manga";

#[derive(Debug, Deserialize)]
struct MangaSearchDto {
    title: Option<Vec<MangaItemDto>>,
}

#[derive(Debug, Deserialize)]
struct MangaItemDto {
    #[serde(rename = "nom_match")]
    nom_match: String,
    url: String,
    image: String,
}

/// Normalizes a Scan-Manga URL into a domain-relative `/...` key.
pub fn normalize_key(href: &str) -> Option<String> {
    let trimmed = href.trim();
    let path = if let Some(pos) = trimmed.find("://") {
        let rest = &trimmed[pos + 3..];
        rest.find('/').map(|idx| &rest[idx..]).unwrap_or("")
    } else {
        trimmed
    };
    let clean = path.split(['?', '#']).next().unwrap_or(path);
    if clean.is_empty() || clean == "/" {
        return None;
    }
    if clean.starts_with('/') {
        Some(clean.to_string())
    } else {
        Some(format!("/{clean}"))
    }
}

/// Parses Scan-Manga `quick.json` search response (`[]` or `{"title":[...]}`).
pub fn parse_search_json(raw: &str) -> core::result::Result<Vec<Manga>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return Ok(Vec::new());
    }
    let dto: MangaSearchDto =
        serde_json::from_str(trimmed).map_err(|_| "Invalid Scan-Manga search JSON")?;
    let items = dto.title.unwrap_or_default();

    Ok(items
        .into_iter()
        .filter_map(|item| {
            let key = normalize_key(&item.url)?;
            let title = normalize_whitespace(&decode_html_entities(&item.nom_match));
            if title.is_empty() {
                return None;
            }
            let cover_rel = item.image.trim_start_matches('/');
            let cover = if cover_rel.is_empty() {
                None
            } else {
                Some(format!("{STATIC_IMAGE_URL}/{cover_rel}"))
            };
            Some(Manga {
                key: key.clone(),
                title,
                cover,
                url: Some(join_url(BASE_MOBILE_URL, &key)),
                ..Default::default()
            })
        })
        .collect())
}

/// Builds a [Manga] summary entry from desktop TOP or mobile latest DOM cards.
pub fn build_card_manga(href: &str, raw_title: &str, cover: Option<String>) -> Option<Manga> {
    let key = normalize_key(href)?;
    let title = normalize_whitespace(&decode_html_entities(raw_title));
    if title.is_empty() {
        return None;
    }
    Some(Manga {
        key: key.clone(),
        title,
        cover: cover.map(|c| join_url(BASE_WEB_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(join_url(BASE_MOBILE_URL, &key)),
        ..Default::default()
    })
}

/// Applies scraped series details onto a [Manga].
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    author: Option<&str>,
    description: Option<&str>,
    genres: Vec<String>,
    status_text: Option<&str>,
) {
    if let Some(t) = title {
        let clean = normalize_whitespace(&decode_html_entities(t));
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(c) = cover.filter(|s| !s.trim().is_empty()) {
        manga.cover = Some(join_url(BASE_WEB_URL, c));
    }
    if let Some(a) = author {
        let clean = normalize_whitespace(&decode_html_entities(a));
        if !clean.is_empty() && clean != "-" {
            let list: Vec<String> = clean
                .split([',', '/'])
                .map(normalize_whitespace)
                .filter(|s| !s.is_empty())
                .collect();
            if !list.is_empty() {
                manga.authors = Some(list);
            }
        }
    }
    if let Some(desc) = description {
        let clean = normalize_whitespace(&decode_html_entities(desc));
        if !clean.is_empty() {
            manga.description = Some(clean);
        }
    }
    manga.status = status_text
        .map(parse_french_status)
        .unwrap_or(MangaStatus::Ongoing);
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }

    let clean_genres: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    manga.content_rating = infer_content_rating(&clean_genres);
    manga.viewer = if clean_genres
        .iter()
        .any(|g| g.eq_ignore_ascii_case("webtoon") || g.eq_ignore_ascii_case("manhwa"))
    {
        Viewer::Webtoon
    } else {
        Viewer::RightToLeft
    };
    if !clean_genres.is_empty() {
        manga.tags = Some(clean_genres);
    }
    manga.url = Some(join_url(BASE_MOBILE_URL, &manga.key));
}

/// Builds a [Chapter] from a `div.chapt_m` row.
pub fn build_chapter(href: &str, chap_label: &str, extra_title: Option<&str>) -> Option<Chapter> {
    let key = normalize_key(href)?;
    let clean_label = normalize_whitespace(&decode_html_entities(chap_label));
    let clean_extra = extra_title
        .map(|s| normalize_whitespace(&decode_html_entities(s)))
        .filter(|s| !s.is_empty());

    let chapter_number = parse_chapter_number(&clean_label);
    let volume_number = parse_volume_number(&clean_label);
    let title = clean_extra.or_else(|| {
        if chapter_number.is_none() && volume_number.is_none() {
            Some(clean_label)
        } else {
            None
        }
    });

    Some(Chapter {
        key: key.clone(),
        title,
        chapter_number,
        volume_number,
        url: Some(join_url(BASE_MOBILE_URL, &key)),
        ..Default::default()
    })
}

/// Sorts chapters descending cleanly.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}

/// Resolves a Scan-Manga deep link (`/<id>/<slug>.html`) into a [DeepLinkResult].
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.contains("scan-manga.com/") {
        return None;
    }
    let key = normalize_key(url)?;
    if !key.ends_with(".html") || key.contains("/lecture-en-ligne/") {
        return None;
    }
    let trimmed = key.trim_start_matches('/');
    let (first_seg, rest) = trimmed.split_once('/')?;
    let id_prefix = first_seg.split('-').next()?;
    if id_prefix.is_empty() || !id_prefix.bytes().all(|b| b.is_ascii_digit()) || rest.is_empty() {
        return None;
    }
    Some(DeepLinkResult::Manga { key })
}
