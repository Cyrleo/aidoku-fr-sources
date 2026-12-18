//! Serde models and constants for MangaDex v5 REST API.

use aidoku::alloc::{string::String, vec::Vec};
use serde::Deserialize;

pub const API_BASE_URL: &str = "https://api.mangadex.org";
pub const WEB_BASE_URL: &str = "https://mangadex.org";
pub const UPLOADS_BASE_URL: &str = "https://uploads.mangadex.org";
pub const MANGADEX_USER_AGENT: &str = "aidoku-fr-sources/0.1";
pub const PAGE_LIMIT: usize = 24;
pub const CHAPTER_LIMIT: usize = 100;

#[derive(Debug, Deserialize)]
pub struct MangaListResponse {
    pub data: Vec<MangaData>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub total: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct MangaSingleResponse {
    pub data: MangaData,
}

#[derive(Debug, Deserialize)]
pub struct MangaData {
    pub id: String,
    pub attributes: MangaAttributes,
    #[serde(default)]
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaAttributes {
    pub title: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    pub alt_titles: Vec<serde_json::Map<String, serde_json::Value>>,
    #[serde(default)]
    pub description: serde_json::Map<String, serde_json::Value>,
    pub status: Option<String>,
    pub content_rating: Option<String>,
    #[serde(default)]
    pub tags: Vec<TagData>,
}

#[derive(Debug, Deserialize)]
pub struct TagData {
    pub attributes: TagAttributes,
}

#[derive(Debug, Deserialize)]
pub struct TagAttributes {
    pub name: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct Relationship {
    #[serde(rename = "type")]
    pub rel_type: String,
    pub attributes: Option<RelationshipAttributes>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipAttributes {
    pub name: Option<String>,
    pub file_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChapterFeedResponse {
    pub data: Vec<ChapterData>,
    pub total: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct ChapterData {
    pub id: String,
    pub attributes: ChapterAttributes,
    #[serde(default)]
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterAttributes {
    pub volume: Option<String>,
    pub chapter: Option<String>,
    pub title: Option<String>,
    pub external_url: Option<String>,
    pub is_unavailable: Option<bool>,
    pub pages: Option<u32>,
    pub readable_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtHomeResponse {
    pub base_url: String,
    pub chapter: AtHomeChapter,
}

#[derive(Debug, Deserialize)]
pub struct AtHomeChapter {
    pub hash: String,
    #[serde(default)]
    pub data: Vec<String>,
}
