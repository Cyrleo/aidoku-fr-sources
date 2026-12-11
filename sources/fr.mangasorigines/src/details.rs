//! Series metadata and chapter parsing helpers for Mangas-Origines.

use crate::parser::{KNOWN_PATHS, chapter_web_url, manga_web_url};
use aidoku::{
    Chapter, Manga, MangaStatus, Viewer,
    alloc::{format, string::String, vec::Vec},
};
use common::{
    chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc},
    date::parse_french_date,
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
    themes::origines::to_chapter_slug,
};

/// Applies scraped `ori-sr-infos` definition pairs, synopsis, and genres onto a [Manga].
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    infos: &[(String, String)],
    synopsis_paragraphs: &[String],
    genres: Vec<String>,
) {
    if let Some(t) = title {
        let clean = normalize_whitespace(&decode_html_entities(t));
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(cov) = cover.filter(|c| !c.trim().is_empty()) {
        manga.cover = Some(join_url(crate::parser::BASE_URL, cov));
    }

    let mut alt_name = String::new();
    let mut manga_type = String::new();
    for (k, v) in infos {
        let key = k.trim().to_lowercase();
        let val = normalize_whitespace(&decode_html_entities(v));
        if val.is_empty() || val == "-" {
            continue;
        }
        if key == "auteur" || key == "scénario" || key == "scenario" {
            manga.authors = Some(split_people(&val));
        } else if key == "artiste" || key == "dessin" {
            manga.artists = Some(split_people(&val));
        } else if key == "statut" {
            manga.status = parse_french_status(&val);
        } else if key == "type" {
            manga_type = val;
        } else if key == "nom alternatif" {
            alt_name = val;
        }
    }
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }

    let mut desc_parts: Vec<String> = synopsis_paragraphs
        .iter()
        .map(|p| normalize_whitespace(&decode_html_entities(p)))
        .filter(|p| !p.is_empty())
        .collect();
    if !alt_name.is_empty() {
        desc_parts.push(format!("Nom alternatif: {alt_name}"));
    }
    if !desc_parts.is_empty() {
        manga.description = Some(desc_parts.join("\n\n"));
    }

    let mut tags: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    if !manga_type.is_empty() && !tags.iter().any(|t| t.eq_ignore_ascii_case(&manga_type)) {
        tags.push(manga_type.clone());
    }
    manga.content_rating = infer_content_rating(&tags);
    manga.viewer = infer_viewer(&manga_type);
    if !tags.is_empty() {
        manga.tags = Some(tags);
    }
    manga.url = Some(manga_web_url(&manga.key));
}

fn split_people(raw: &str) -> Vec<String> {
    raw.split([',', '/'])
        .map(normalize_whitespace)
        .filter(|s| !s.is_empty())
        .collect()
}

fn infer_viewer(manga_type: &str) -> Viewer {
    let lower = manga_type.to_lowercase();
    if lower.contains("manga") {
        Viewer::RightToLeft
    } else if lower.contains("bd") || lower.contains("comic") {
        Viewer::LeftToRight
    } else {
        Viewer::Webtoon
    }
}

/// Builds a [Chapter] from an `ori-chl-row` anchor and optional French date title.
pub fn build_chapter(
    href: &str,
    raw_name: &str,
    raw_date: Option<&str>,
    now_ts: i64,
) -> Option<Chapter> {
    let key = to_chapter_slug(href, &KNOWN_PATHS);
    if !key.contains('/') {
        return None;
    }
    let clean_name = normalize_whitespace(&decode_html_entities(raw_name));
    let chapter_number = parse_chapter_number(&clean_name);
    let volume_number = parse_volume_number(&clean_name);
    let title = if chapter_number.is_none() && volume_number.is_none() {
        Some(clean_name)
    } else {
        clean_name
            .split_once(" - ")
            .map(|(_, rest)| normalize_whitespace(rest))
            .filter(|s| !s.is_empty())
    };
    let date_uploaded = raw_date.and_then(|d| parse_french_date(d, Some(now_ts)));

    Some(Chapter {
        key: key.clone(),
        title,
        chapter_number,
        volume_number,
        date_uploaded,
        url: Some(chapter_web_url(&key)),
        ..Default::default()
    })
}

/// Sorts parsed chapters in descending order.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}
