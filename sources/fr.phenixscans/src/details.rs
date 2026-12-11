//! Pure detail, chapter, and page JSON parsers for PhenixScans.

use crate::models::{ChapterContentDto, MangaDetailDto};
use crate::parser::{EndpointConfig, cover_url};
use aidoku::{
    Chapter, ContentRating, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use common::{
    chapter::sort_chapters_desc,
    date::parse_iso_datetime,
    metadata::parse_french_status,
    text::{decode_html_entities, join_url, normalize_whitespace},
};
use serde_json::Value;

fn value_to_chapter_str(val: &Value) -> String {
    match val {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.trim().to_string(),
        _ => String::new(),
    }
}

/// Parses `/front/manga/{slug}` JSON into populated [Manga] details and free chapters.
pub fn parse_details_and_chapters_json(
    raw: &str,
    cfg: &EndpointConfig,
    mut manga: Manga,
    needs_details: bool,
    needs_chapters: bool,
) -> core::result::Result<Manga, &'static str> {
    let dto: MangaDetailDto =
        serde_json::from_str(raw).map_err(|_| "Invalid PhenixScans detail JSON")?;
    let slug = dto.manga.slug.trim().trim_matches('/').to_string();
    manga.key = slug.clone();

    if needs_details {
        manga.title = normalize_whitespace(&decode_html_entities(&dto.manga.title));
        if let Some(cov) = dto.manga.cover_image.as_deref() {
            manga.cover = cover_url(cfg, cov);
        }
        if let Some(syn) = dto.manga.synopsis {
            let clean = normalize_whitespace(&decode_html_entities(&syn));
            if !clean.is_empty() {
                manga.description = Some(clean);
            }
        }
        manga.status = dto
            .manga
            .status
            .as_deref()
            .map(parse_french_status)
            .unwrap_or(MangaStatus::Ongoing);
        if manga.status == MangaStatus::Unknown {
            manga.status = MangaStatus::Ongoing;
        }
        let mtype = dto.manga.manga_type.unwrap_or_default().to_lowercase();
        manga.viewer = if mtype.contains("manga") {
            Viewer::RightToLeft
        } else {
            Viewer::Webtoon
        };
        manga.content_rating = ContentRating::Safe;
        manga.url = Some(format!("{}/manga/{slug}", cfg.base_url));
    }

    if needs_chapters {
        let mut chapters: Vec<Chapter> = dto
            .chapters
            .into_iter()
            .filter(|ch| ch.price == 0)
            .filter_map(|ch| {
                let num_str = value_to_chapter_str(&ch.number);
                if num_str.is_empty() {
                    return None;
                }
                let chapter_number = num_str.replace(',', ".").parse::<f32>().ok();
                let date_uploaded = ch.created_at.as_deref().and_then(parse_iso_datetime);
                Some(Chapter {
                    key: format!("{slug}/{num_str}"),
                    chapter_number,
                    date_uploaded,
                    url: Some(format!("{}/manga/{slug}/chapitre/{num_str}", cfg.base_url)),
                    ..Default::default()
                })
            })
            .collect();
        sort_chapters_desc(&mut chapters);
        manga.chapters = Some(chapters);
    }

    Ok(manga)
}

/// Parses `/front/manga/{slug}/chapter/{number}` JSON into ordered image URLs.
pub fn parse_chapter_pages_json(
    raw: &str,
    cfg: &EndpointConfig,
) -> core::result::Result<Vec<String>, &'static str> {
    let dto: ChapterContentDto =
        serde_json::from_str(raw).map_err(|_| "Invalid PhenixScans chapter JSON")?;
    Ok(dto
        .chapter
        .images
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .map(|u| {
            if u.starts_with("http://") || u.starts_with("https://") {
                u
            } else {
                join_url(&cfg.media_base_url, &u)
            }
        })
        .collect())
}
