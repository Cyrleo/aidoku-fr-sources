//! Serde models for Atsumaru (atsu.moe).

use aidoku::alloc::{string::String, vec::Vec};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct SearchResponse {
    pub found: Option<usize>,
    #[serde(default)]
    pub hits: Vec<SearchHit>,
}

#[derive(Debug, Deserialize)]
pub struct SearchHit {
    pub document: AtsuMangaDoc,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtsuMangaDoc {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    pub status: Option<String>,
    pub synopsis: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub is_adult: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaPageResponse {
    pub manga_page: AtsuMangaPage,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtsuMangaPage {
    pub id: String,
    pub title: String,
    pub poster: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    pub status: Option<String>,
    pub synopsis: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub is_adult: Option<bool>,
    #[serde(default)]
    pub chapters: Vec<AtsuChapter>,
}

#[derive(Debug, Deserialize)]
pub struct AtsuChapter {
    pub id: String,
    pub title: Option<String>,
    pub number: Option<f32>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadChapterResponse {
    pub read_chapter: AtsuReadChapter,
}

#[derive(Debug, Deserialize)]
pub struct AtsuReadChapter {
    #[serde(default)]
    pub pages: Vec<AtsuPage>,
}

#[derive(Debug, Deserialize)]
pub struct AtsuPage {
    pub image: String,
}
