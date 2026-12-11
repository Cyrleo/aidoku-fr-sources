//! JSON DTO definitions for PhenixScans REST API responses.

use aidoku::alloc::{string::String, vec::Vec};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct TopMangaDto {
    #[serde(default)]
    pub top: Vec<MangaInfoDto>,
}

#[derive(Debug, Deserialize)]
pub struct LatestMangaDto {
    #[serde(default)]
    pub latest: Vec<LatestMangaItemDto>,
    pub pagination: LatestPaginationDto,
}

#[derive(Debug, Deserialize)]
pub struct LatestPaginationDto {
    #[serde(rename = "currentPage", default)]
    pub current_page: i32,
    #[serde(rename = "totalPages", default)]
    pub total_pages: i32,
}

#[derive(Debug, Deserialize)]
pub struct SearchResultsDto {
    #[serde(default)]
    pub mangas: Vec<LatestMangaItemDto>,
    pub pagination: Option<SearchPaginationDto>,
}

#[derive(Debug, Deserialize)]
pub struct SearchPaginationDto {
    #[serde(default)]
    pub page: i32,
    #[serde(rename = "totalPages", default)]
    pub total_pages: i32,
}

#[derive(Debug, Deserialize)]
pub struct LatestMangaItemDto {
    pub title: String,
    #[serde(rename = "coverImage", default)]
    pub cover_image: String,
    pub slug: String,
}

#[derive(Debug, Deserialize)]
pub struct MangaInfoDto {
    pub title: String,
    #[serde(rename = "coverImage")]
    pub cover_image: Option<String>,
    pub slug: String,
    pub synopsis: Option<String>,
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub manga_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChapterInfoDto {
    pub number: Value,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(default)]
    pub price: i32,
}

#[derive(Debug, Deserialize)]
pub struct MangaDetailDto {
    pub manga: MangaInfoDto,
    #[serde(default)]
    pub chapters: Vec<ChapterInfoDto>,
}

#[derive(Debug, Deserialize)]
pub struct ChapterImagesDto {
    #[serde(default)]
    pub images: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChapterContentDto {
    pub chapter: ChapterImagesDto,
}
