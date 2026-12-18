//! Pure Aidoku mappers for MangaDex v5 API.

use super::models::{
    AtHomeResponse, ChapterData, MangaData, MangaListResponse, PAGE_LIMIT, UPLOADS_BASE_URL,
    WEB_BASE_URL,
};
use aidoku::{
    Chapter, ContentRating, Manga, MangaPageResult, MangaStatus, Page, PageContent,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};

fn pick_localized(
    map: &serde_json::Map<String, serde_json::Value>,
    lang: &str,
) -> Option<String> {
    if let Some(val) = map.get(lang).and_then(|v| v.as_str())
        && !val.trim().is_empty()
    {
        return Some(val.trim().to_string());
    }
    if let Some(val) = map.get("en").and_then(|v| v.as_str())
        && !val.trim().is_empty()
    {
        return Some(val.trim().to_string());
    }
    map.values()
        .find_map(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}



pub fn map_manga(data: MangaData, lang: &str) -> Manga {
    let title = pick_localized(&data.attributes.title, lang)
        .or_else(|| {
            data.attributes
                .alt_titles
                .iter()
                .find_map(|m| pick_localized(m, lang))
        })
        .unwrap_or_else(|| data.id.clone());

    let description = pick_localized(&data.attributes.description, lang);

    let mut authors = Vec::new();
    let mut artists = Vec::new();
    let mut cover = None;

    for rel in &data.relationships {
        let Some(attrs) = &rel.attributes else {
            continue;
        };
        match rel.rel_type.as_str() {
            "author" => {
                if let Some(name) = &attrs.name {
                    authors.push(name.clone());
                }
            }
            "artist" => {
                if let Some(name) = &attrs.name {
                    artists.push(name.clone());
                }
            }
            "cover_art" => {
                if let Some(file) = &attrs.file_name {
                    cover = Some(format!(
                        "{UPLOADS_BASE_URL}/covers/{}/{file}.512.jpg",
                        data.id
                    ));
                }
            }
            _ => {}
        }
    }

    let status = match data.attributes.status.as_deref() {
        Some("ongoing") => MangaStatus::Ongoing,
        Some("completed") => MangaStatus::Completed,
        Some("hiatus") => MangaStatus::Hiatus,
        Some("cancelled") => MangaStatus::Cancelled,
        _ => MangaStatus::Unknown,
    };

    let content_rating = match data.attributes.content_rating.as_deref() {
        Some("safe") => ContentRating::Safe,
        Some("suggestive") => ContentRating::Suggestive,
        Some("erotica") | Some("pornographic") => ContentRating::NSFW,
        _ => ContentRating::Unknown,
    };

    let tags: Vec<String> = data
        .attributes
        .tags
        .iter()
        .filter_map(|t| pick_localized(&t.attributes.name, "en"))
        .collect();

    Manga {
        key: data.id.clone(),
        title,
        cover,
        artists: if artists.is_empty() {
            None
        } else {
            Some(artists)
        },
        authors: if authors.is_empty() {
            None
        } else {
            Some(authors)
        },
        description,
        url: Some(format!("{WEB_BASE_URL}/title/{}", data.id)),
        tags: if tags.is_empty() { None } else { Some(tags) },
        status,
        content_rating,
        ..Default::default()
    }
}

pub fn map_manga_list(resp: MangaListResponse, lang: &str) -> MangaPageResult {
    let limit = resp.limit.unwrap_or(PAGE_LIMIT);
    let offset = resp.offset.unwrap_or(0);
    let total = resp.total.unwrap_or(0);
    let entries = resp
        .data
        .into_iter()
        .map(|d| map_manga(d, lang))
        .collect();
    MangaPageResult {
        entries,
        has_next_page: offset + limit < total,
    }
}

pub fn map_chapters(data: Vec<ChapterData>, lang: &str) -> Vec<Chapter> {
    data.into_iter()
        .filter(|ch| {
            ch.attributes.external_url.is_none()
                && !ch.attributes.is_unavailable.unwrap_or(false)
                && ch.attributes.pages.unwrap_or(0) > 0
        })
        .map(|ch| {
            let chapter_number = ch
                .attributes
                .chapter
                .as_deref()
                .and_then(|s| s.trim().parse::<f32>().ok());
            let volume_number = ch
                .attributes
                .volume
                .as_deref()
                .and_then(|s| s.trim().parse::<f32>().ok());
            let scanlators: Vec<String> = ch
                .relationships
                .iter()
                .filter(|r| r.rel_type == "scanlation_group")
                .filter_map(|r| r.attributes.as_ref()?.name.clone())
                .collect();

            Chapter {
                key: ch.id.clone(),
                title: ch.attributes.title.filter(|t| !t.trim().is_empty()),
                chapter_number,
                volume_number,
                url: Some(format!("{WEB_BASE_URL}/chapter/{}", ch.id)),
                scanlators: if scanlators.is_empty() {
                    None
                } else {
                    Some(scanlators)
                },
                language: Some(lang.to_string()),
                ..Default::default()
            }
        })
        .collect()
}

pub fn extract_page_urls(resp: AtHomeResponse) -> Vec<String> {
    let base = resp.base_url.trim_end_matches('/');
    let hash = resp.chapter.hash;
    resp.chapter
        .data
        .into_iter()
        .map(|file| format!("{base}/data/{hash}/{file}"))
        .collect()
}

pub fn map_pages(resp: AtHomeResponse) -> Vec<Page> {
    extract_page_urls(resp)
        .into_iter()
        .map(|url| Page {
            content: PageContent::url(url),
            ..Default::default()
        })
        .collect()
}


