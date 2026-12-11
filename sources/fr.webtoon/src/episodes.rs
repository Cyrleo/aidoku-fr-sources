//! Mobile JSON episode list parser for WEBTOON FR.

use crate::parser::{BASE_URL, IMAGE_CDN_BASE};
use aidoku::{
    Chapter,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use common::{
    chapter::sort_chapters_desc,
    text::{decode_html_entities, join_url, normalize_whitespace},
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct WebtoonApiResponse {
    result: Option<EpisodeListData>,
}

#[derive(Debug, Deserialize)]
struct EpisodeListData {
    #[serde(rename = "episodeList", default)]
    episode_list: Vec<EpisodeItem>,
}

#[derive(Debug, Deserialize)]
struct EpisodeItem {
    #[serde(rename = "episodeNo")]
    episode_no: f32,
    #[serde(rename = "episodeTitle")]
    episode_title: Option<String>,
    #[serde(rename = "viewerLink")]
    viewer_link: Option<String>,
    #[serde(rename = "exposureDateMillis")]
    exposure_date_millis: Option<i64>,
    thumbnail: Option<String>,
}

fn normalize_viewer_path(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_host = trimmed
        .strip_prefix(BASE_URL)
        .or_else(|| trimmed.strip_prefix("https://m.webtoons.com"))
        .unwrap_or(trimmed);
    if without_host.starts_with('/') {
        without_host.to_string()
    } else {
        format!("/{without_host}")
    }
}

/// Parses `m.webtoons.com/api/v1/webtoon/{title_no}/episodes` JSON into sorted chapters.
pub fn parse_episodes_json(raw: &str) -> core::result::Result<Vec<Chapter>, &'static str> {
    let parsed: WebtoonApiResponse =
        serde_json::from_str(raw).map_err(|_| "Invalid WEBTOON episodes JSON")?;
    let list = parsed.result.map(|r| r.episode_list).unwrap_or_default();

    let mut chapters: Vec<Chapter> = list
        .into_iter()
        .filter_map(|ep| {
            let link = ep.viewer_link.filter(|s| !s.trim().is_empty())?;
            let key = normalize_viewer_path(&link);
            let title = ep
                .episode_title
                .map(|t| normalize_whitespace(&decode_html_entities(&t)))
                .filter(|t| !t.is_empty());
            let date_uploaded = ep.exposure_date_millis.map(|ms| ms / 1_000);
            let thumbnail = ep
                .thumbnail
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .map(|t| join_url(IMAGE_CDN_BASE, &t));

            Some(Chapter {
                key: key.clone(),
                title,
                chapter_number: Some(ep.episode_no),
                date_uploaded,
                url: Some(format!("{BASE_URL}{key}")),
                language: Some(String::from("fr")),
                thumbnail,
                ..Default::default()
            })
        })
        .collect();

    sort_chapters_desc(&mut chapters);
    Ok(chapters)
}
