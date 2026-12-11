//! JSON-LD metadata, chapter parsing, and reader lock/image extraction for Toonaki.

use crate::parser::{BASE_URL, LANG_BASE_URL, extract_chapter_key};
use aidoku::{
    Chapter, Manga, MangaStatus, Viewer,
    alloc::{format, string::String, vec::Vec},
};
use common::{
    chapter::{parse_chapter_number, sort_chapters_desc},
    date::parse_french_date,
    metadata::{infer_content_rating, parse_french_status},
    text::{decode_html_entities, join_url, normalize_whitespace},
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct JsonLdSeries {
    #[serde(rename = "@type")]
    schema_type: Option<String>,
    name: Option<String>,
    #[serde(rename = "alternateName", default)]
    alternate_name: Vec<String>,
    description: Option<String>,
    image: Option<String>,
    #[serde(default)]
    genre: Vec<String>,
}

/// Applies the first matching `CreativeWorkSeries` JSON-LD block onto a [Manga].
pub fn apply_jsonld_details(
    manga: &mut Manga,
    jsonld_blocks: &[String],
    fallback_title: Option<&str>,
    status_hint: Option<&str>,
) {
    for raw in jsonld_blocks {
        if let Ok(series) = serde_json::from_str::<JsonLdSeries>(raw)
            && series.schema_type.as_deref() == Some("CreativeWorkSeries")
        {
            if let Some(name) = series.name {
                let clean = normalize_whitespace(&decode_html_entities(&name));
                if !clean.is_empty() {
                    manga.title = clean;
                }
            }
            if let Some(img) = series.image.filter(|s| !s.trim().is_empty()) {
                manga.cover = Some(join_url(BASE_URL, &img));
            }
            let mut desc_parts = Vec::new();
            if let Some(desc) = series.description {
                let clean = normalize_whitespace(&decode_html_entities(&desc));
                if !clean.is_empty() {
                    desc_parts.push(clean);
                }
            }
            let alts: Vec<String> = series
                .alternate_name
                .into_iter()
                .map(|a| normalize_whitespace(&decode_html_entities(&a)))
                .filter(|a| !a.is_empty())
                .collect();
            if !alts.is_empty() {
                desc_parts.push(format!("Titres alternatifs: {}", alts.join(", ")));
            }
            if !desc_parts.is_empty() {
                manga.description = Some(desc_parts.join("\n\n"));
            }
            let tags: Vec<String> = series
                .genre
                .into_iter()
                .map(|g| normalize_whitespace(&decode_html_entities(&g)))
                .filter(|g| !g.is_empty())
                .collect();
            manga.content_rating = infer_content_rating(&tags);
            if !tags.is_empty() {
                manga.tags = Some(tags);
            }
            break;
        }
    }

    if manga.title.is_empty()
        && let Some(t) = fallback_title
    {
        manga.title = normalize_whitespace(&decode_html_entities(t));
    }

    manga.status = status_hint
        .map(parse_french_status)
        .unwrap_or(MangaStatus::Ongoing);
    if manga.status == MangaStatus::Unknown {
        manga.status = MangaStatus::Ongoing;
    }
    manga.viewer = Viewer::Webtoon;
    manga.url = Some(format!("{LANG_BASE_URL}/{}", manga.key));
}

/// Builds a [Chapter] from a Toonaki chapter link and relative French date.
pub fn build_chapter(
    href: &str,
    raw_label: &str,
    raw_date: Option<&str>,
    now_ts: i64,
) -> Option<Chapter> {
    let key = extract_chapter_key(href)?;
    let clean_label = normalize_whitespace(&decode_html_entities(raw_label));
    let chapter_number = parse_chapter_number(&clean_label).or_else(|| {
        key.split_once('/')
            .and_then(|(_, ch)| ch.parse::<f32>().ok())
    });
    let date_uploaded = raw_date.and_then(|d| parse_french_date(d, Some(now_ts)));

    Some(Chapter {
        key: key.clone(),
        title: if chapter_number.is_none() {
            Some(clean_label)
        } else {
            None
        },
        chapter_number,
        date_uploaded,
        url: Some(format!("{LANG_BASE_URL}/{key}")),
        ..Default::default()
    })
}

/// Deduplicates chapters by key and sorts them descending cleanly.
pub fn finalize_chapters(chapters: Vec<Chapter>) -> Vec<Chapter> {
    let mut deduped: Vec<Chapter> = Vec::with_capacity(chapters.len());
    for ch in chapters {
        if !deduped.iter().any(|existing| existing.key == ch.key) {
            deduped.push(ch);
        }
    }
    sort_chapters_desc(&mut deduped);
    deduped
}

fn is_chapter_image(url: &str) -> bool {
    let lower = url.to_lowercase();
    if lower.is_empty() || lower.starts_with("data:") {
        return false;
    }
    if lower.contains("/users/")
        || lower.contains("avatar_")
        || lower.contains("banner_")
        || lower.contains("cover_")
        || lower.contains("cover-")
        || lower.contains("logo-")
        || lower.contains("/_next/image")
    {
        return false;
    }
    lower.ends_with(".webp")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".png")
        || lower.contains("cdn.toonaki.com/chapters")
        || lower.contains("cdn.toonaki.com/webtoons")
}

/// Extracts unlocked chapter page URLs or detects Toonaki's `ReaderLockedShell` login gate.
pub fn extract_reader_pages(
    html: &str,
    dom_imgs: &[String],
) -> core::result::Result<Vec<String>, &'static str> {
    let mut urls: Vec<String> = Vec::new();
    for raw in dom_imgs {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("data:") {
            continue;
        }
        let resolved = join_url(BASE_URL, trimmed);
        if is_chapter_image(&resolved) && !urls.contains(&resolved) {
            urls.push(resolved);
        }
    }

    if urls.is_empty()
        && (html.contains("ReaderLockedShell")
            || html.contains("Crée ton compte gratuit pour lire"))
    {
        return Err(
            "Connexion requise sur Toonaki : ouvrez https://toonaki.com/fr dans la WebView Aidoku pour vous connecter à votre compte gratuit, puis réessayez.",
        );
    }

    Ok(urls)
}
