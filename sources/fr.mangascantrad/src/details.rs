//! Series details and chapter builders for Manga-Scantrad.

use crate::parser::{BASE_URL, extract_chapter_key};
use aidoku::{
    Chapter, Manga, MangaStatus, Viewer,
    alloc::{format, string::String, vec::Vec},
};
use common::{
    chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc},
    date::parse_french_date,
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
};

fn split_people(raw: &str) -> Vec<String> {
    raw.split([',', '/'])
        .map(normalize_whitespace)
        .filter(|s| !s.is_empty() && s != "-")
        .collect()
}

/// Populates series metadata onto a [Manga].
pub fn apply_details(
    manga: &mut Manga,
    title: Option<&str>,
    cover: Option<&str>,
    infos: &[(String, String)],
    synopsis: Option<&str>,
    genres: Vec<String>,
) {
    if let Some(t) = title {
        let clean = normalize_whitespace(&decode_html_entities(t));
        if !clean.is_empty() {
            manga.title = clean;
        }
    }
    if let Some(c) = cover.filter(|s| !s.trim().is_empty()) {
        manga.cover = Some(join_url(BASE_URL, c));
    }

    let mut is_webtoon = false;
    for (label, raw_val) in infos {
        let key = label.trim().to_lowercase();
        let val = normalize_whitespace(&decode_html_entities(raw_val));
        if val.is_empty() || val == "-" || val.eq_ignore_ascii_case("updating") {
            continue;
        }
        if key.contains("author") || key.contains("auteur") {
            let list = split_people(&val);
            if !list.is_empty() {
                manga.authors = Some(list);
            }
        } else if key.contains("artist") || key.contains("artiste") || key.contains("dessin") {
            let list = split_people(&val);
            if !list.is_empty() {
                manga.artists = Some(list);
            }
        } else if key.contains("status") || key.contains("statut") {
            manga.status = parse_french_status(&val);
        } else if key.contains("type") {
            let lower = val.to_lowercase();
            is_webtoon =
                lower.contains("webtoon") || lower.contains("manhwa") || lower.contains("manhua");
        }
    }
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }

    if let Some(syn) = synopsis {
        let clean = normalize_whitespace(&decode_html_entities(syn));
        if !clean.is_empty() {
            manga.description = Some(clean);
        }
    }

    let clean_genres: Vec<String> = genres
        .into_iter()
        .map(|g| normalize_whitespace(&decode_html_entities(&g)))
        .filter(|g| !g.is_empty())
        .collect();
    if !is_webtoon {
        is_webtoon = clean_genres
            .iter()
            .any(|g| g.to_lowercase().contains("webtoon") || g.eq_ignore_ascii_case("manhwa"));
    }
    manga.content_rating = infer_content_rating(&clean_genres);
    manga.viewer = if is_webtoon {
        Viewer::Webtoon
    } else {
        Viewer::RightToLeft
    };
    if !clean_genres.is_empty() {
        manga.tags = Some(clean_genres);
    }
    manga.url = Some(format!("{BASE_URL}/manga/{}/", manga.key));
}

/// Builds a [Chapter] from a Madara `li.wp-manga-chapter` item.
pub fn build_chapter(
    href: &str,
    raw_name: &str,
    raw_date: Option<&str>,
    now_ts: i64,
) -> Option<Chapter> {
    let key = extract_chapter_key(href)?;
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
        url: Some(format!("{BASE_URL}/manga/{key}/")),
        ..Default::default()
    })
}

/// Sorts chapters descending cleanly.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}
