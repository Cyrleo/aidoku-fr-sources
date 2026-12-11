//! Detail, chapter, and viewer Protobuf models for MANGA Plus API responses.

use crate::models::{BASE_URL, Title};
use aidoku::{
    Chapter, ContentRating, Manga, MangaStatus, Viewer,
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
};
use common::chapter::parse_chapter_number;
use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub struct TitleDetailView {
    #[prost(message, required, tag = "1")]
    pub title: Title,
    #[prost(string, optional, tag = "3")]
    pub overview: Option<String>,
    #[prost(string, tag = "7")]
    pub viewing_period_description: String,
    #[prost(string, tag = "8")]
    pub non_appearance_info: String,
    #[prost(message, repeated, tag = "28")]
    pub chapter_list_group: Vec<ChapterListGroup>,
}

impl TitleDetailView {
    pub fn chapter_list(&self) -> Vec<&MangaPlusChapter> {
        self.chapter_list_group
            .iter()
            .flat_map(|group| {
                group
                    .first_chapter_list
                    .iter()
                    .chain(group.last_chapter_list.iter())
            })
            .collect()
    }

    fn is_oneshot(&self) -> bool {
        let list = self.chapter_list();
        list.len() == 1 && list[0].name.eq_ignore_ascii_case("one-shot")
    }

    fn is_completed(&self) -> bool {
        let lower = self.non_appearance_info.to_lowercase();
        lower.contains("complet")
            || self.is_oneshot()
            || self.viewing_period_description.contains("latest 0 chapters")
    }

    fn is_on_hiatus(&self) -> bool {
        self.non_appearance_info.to_lowercase().contains("hiatus")
    }
}

impl From<TitleDetailView> for Manga {
    fn from(value: TitleDetailView) -> Self {
        let completed = value.is_completed();
        let hiatus = value.is_on_hiatus();
        let period = if completed {
            ""
        } else {
            &value.viewing_period_description
        };
        let description = format!(
            "{}\n\n{}",
            value.overview.as_deref().unwrap_or_default(),
            period
        )
        .trim()
        .to_string();

        let status = if completed {
            MangaStatus::Completed
        } else if hiatus {
            MangaStatus::Hiatus
        } else {
            MangaStatus::Ongoing
        };
        let base: Manga = value.title.into();
        Manga {
            description: if description.is_empty() {
                None
            } else {
                Some(description)
            },
            url: Some(format!("{BASE_URL}/titles/{}", base.key)),
            status,
            content_rating: ContentRating::Safe,
            viewer: Viewer::RightToLeft,
            ..base
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct ChapterListGroup {
    #[prost(message, repeated, tag = "2")]
    pub first_chapter_list: Vec<MangaPlusChapter>,
    #[prost(message, repeated, tag = "4")]
    pub last_chapter_list: Vec<MangaPlusChapter>,
}

#[derive(Clone, PartialEq, Message)]
pub struct MangaPlusChapter {
    #[prost(int32, tag = "2")]
    pub chapter_id: i32,
    #[prost(string, tag = "3")]
    pub name: String,
    #[prost(string, optional, tag = "4")]
    pub sub_title: Option<String>,
    #[prost(int64, tag = "6")]
    pub start_time_stamp: i64,
}

impl MangaPlusChapter {
    pub fn is_expired(&self) -> bool {
        self.sub_title.is_none()
    }
}

impl From<MangaPlusChapter> for Chapter {
    fn from(value: MangaPlusChapter) -> Self {
        let chapter_number = value
            .name
            .find('#')
            .and_then(|idx| value.name[idx + 1..].trim().parse::<f32>().ok())
            .or_else(|| parse_chapter_number(&value.name));

        Chapter {
            key: value.chapter_id.to_string(),
            title: Some(value.sub_title.unwrap_or(value.name)),
            chapter_number,
            date_uploaded: Some(value.start_time_stamp),
            url: Some(format!("{BASE_URL}/viewer/{}", value.chapter_id)),
            ..Default::default()
        }
    }
}

#[derive(Clone, PartialEq, Message)]
pub struct MangaViewer {
    #[prost(message, repeated, tag = "1")]
    pub pages: Vec<MangaPlusPage>,
    #[prost(int32, optional, tag = "9")]
    pub title_id: Option<i32>,
    #[prost(string, optional, tag = "19")]
    pub view_token: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub struct MangaPlusPage {
    #[prost(message, optional, tag = "1")]
    pub manga_page: Option<MangaPage>,
}

#[derive(Clone, PartialEq, Message)]
pub struct MangaPage {
    #[prost(string, tag = "1")]
    pub image_url: String,
    #[prost(string, optional, tag = "5")]
    pub encryption_key: Option<String>,
}
