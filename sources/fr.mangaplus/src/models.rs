//! Top-level and catalog Prost Protobuf models for MANGA Plus API responses.

pub use crate::detail_models::{
    ChapterListGroup, MangaPage, MangaPlusChapter, MangaPlusPage, MangaViewer, TitleDetailView,
};

use aidoku::{
    AidokuError, Manga, Result,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use prost::Message;

pub const BASE_URL: &str = "https://mangaplus.shueisha.co.jp";

#[derive(Clone, PartialEq, Message)]
pub struct MangaPlusResponse {
    #[prost(message, optional, tag = "1")]
    pub success: Option<SuccessResult>,
    #[prost(message, optional, tag = "2")]
    pub error: Option<ErrorResult>,
}

impl MangaPlusResponse {
    pub fn decode_bytes(data: &[u8]) -> Result<Self> {
        <Self as Message>::decode(data)
            .map_err(|err| AidokuError::message(format!("Invalid protobuf response: {err}")))
    }

    pub fn into_success(self, fallback: &str) -> Result<SuccessResult> {
        self.success.ok_or_else(|| {
            AidokuError::message(
                self.error
                    .and_then(ErrorResult::body)
                    .unwrap_or_else(|| fallback.to_string()),
            )
        })
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct ErrorResult {
    #[prost(message, optional, tag = "2")]
    pub english_popup: Option<Popup>,
    #[prost(message, optional, tag = "3")]
    pub spanish_popup: Option<Popup>,
}

impl ErrorResult {
    fn body(self) -> Option<String> {
        self.english_popup
            .or(self.spanish_popup)
            .map(|popup| popup.body)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct Popup {
    #[prost(string, tag = "2")]
    pub body: String,
}

#[derive(Clone, PartialEq, Message)]
pub struct SuccessResult {
    #[prost(message, optional, tag = "8")]
    pub title_detail_view: Option<TitleDetailView>,
    #[prost(message, optional, tag = "10")]
    pub manga_viewer: Option<MangaViewer>,
    #[prost(message, optional, tag = "35")]
    pub all_titles_view_v3: Option<AllTitlesViewV3>,
    #[prost(message, optional, tag = "37")]
    pub title_ranking_view: Option<TitleRankingView>,
    #[prost(message, optional, tag = "38")]
    pub web_home_view: Option<WebHomeView>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AllTitlesViewV3 {
    #[prost(message, repeated, tag = "3")]
    pub titles: Vec<AllTitlesV3Entry>,
}

#[derive(Clone, PartialEq, Message)]
pub struct AllTitlesV3Entry {
    #[prost(message, required, tag = "2")]
    pub title: Title,
}

#[derive(Clone, PartialEq, Message)]
pub struct TitleRankingView {
    #[prost(message, repeated, tag = "3")]
    pub ranked_titles: Vec<RankedTitle>,
}

#[derive(Clone, PartialEq, Message)]
pub struct RankedTitle {
    #[prost(message, repeated, tag = "2")]
    pub titles: Vec<Title>,
}

#[derive(Clone, PartialEq, Message)]
pub struct WebHomeView {
    #[prost(message, repeated, tag = "2")]
    pub groups: Vec<UpdatedTitleGroup>,
}

#[derive(Clone, PartialEq, Message)]
pub struct UpdatedTitleGroup {
    #[prost(message, repeated, tag = "2")]
    pub titles: Vec<UpdatedTitle>,
}

#[derive(Clone, PartialEq, Message)]
pub struct UpdatedTitle {
    #[prost(message, optional, tag = "3")]
    pub latest_chapter: Option<LatestChapter>,
}

impl UpdatedTitle {
    pub fn into_title(self) -> Option<Title> {
        self.latest_chapter.and_then(|chapter| chapter.title)
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct LatestChapter {
    #[prost(message, optional, tag = "1")]
    pub title: Option<Title>,
}

#[derive(Clone, PartialEq, Message)]
pub struct Title {
    #[prost(int32, tag = "1")]
    pub title_id: i32,
    #[prost(string, tag = "2")]
    pub name: String,
    #[prost(string, optional, tag = "3")]
    pub author: Option<String>,
    #[prost(string, tag = "4")]
    pub portrait_image_url: String,
    #[prost(enumeration = "Language", optional, tag = "7")]
    pub language_code: Option<i32>,
}

impl Title {
    pub fn language(&self) -> Option<Language> {
        self.language_code
            .and_then(|val| Language::try_from(val).ok())
    }
}

impl From<Title> for Manga {
    fn from(value: Title) -> Self {
        Self {
            key: value.title_id.to_string(),
            title: value.name,
            cover: Some(value.portrait_image_url),
            authors: value.author.map(|author| {
                author
                    .split(['/', ','])
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect()
            }),
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, prost::Enumeration)]
#[repr(i32)]
pub enum Language {
    English = 0,
    Spanish = 1,
    French = 2,
    Indonesian = 3,
    BrazilianPortuguese = 4,
    Russian = 5,
    Thai = 6,
    German = 7,
    Vietnamese = 9,
}
