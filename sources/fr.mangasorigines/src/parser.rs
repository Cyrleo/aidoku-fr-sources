//! Pure request builders, card parsers, and deep-link handlers for Mangas-Origines.

pub use crate::details::{apply_details, build_chapter, finalize_chapters};

use aidoku::{
    DeepLinkResult, FilterValue, Manga,
    alloc::{
        format,
        string::{String, ToString},
    },
};
use common::{
    text::{decode_html_entities, join_url, normalize_whitespace},
    themes::origines::{
        OriginesCatalogueParams, build_catalogue_form, to_chapter_slug, to_manga_slug,
    },
};

pub const BASE_URL: &str = "https://mangas-origines.fr";
pub const SITE_NAME: &str = "Mangas-Origines";
pub const MANGA_PATH: &str = "oeuvre";
pub const KNOWN_PATHS: [&str; 2] = ["oeuvre", "catalogues"];

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub genres: String,
    pub status: String,
    pub origin: String,
    pub sort: String,
}

/// Converts Aidoku filters into `madara_child_catalogue` form parameters.
pub fn collect_search_state(query: Option<&str>, filters: &[FilterValue]) -> SearchState {
    let mut state = SearchState {
        query: query.unwrap_or_default().trim().to_string(),
        status: String::from("tous"),
        sort: String::from("recents"),
        ..Default::default()
    };

    for filter in filters {
        match filter {
            FilterValue::Sort { index, .. } => {
                state.sort = match index {
                    1 => String::from("populaire"),
                    2 => String::from("notes"),
                    3 => String::from("az"),
                    _ => String::from("recents"),
                };
            }
            FilterValue::Select { id, value } if id == "statut" && !value.is_empty() => {
                state.status = value.clone();
            }
            FilterValue::MultiSelect { id, included, .. } if id == "origine" => {
                state.origin = included.join(",");
            }
            FilterValue::MultiSelect { id, included, .. } if id == "genres" => {
                state.genres = included.join(",");
            }
            _ => {}
        }
    }
    state
}

/// Encodes the AJAX form payload for `wp-admin/admin-ajax.php`.
pub fn build_search_form(page: i32, state: &SearchState) -> String {
    build_catalogue_form(&OriginesCatalogueParams {
        page,
        query: &state.query,
        genres: &state.genres,
        status: &state.status,
        rating: "0",
        origin: &state.origin,
        sort: &state.sort,
        chapter_min: "0",
        chapter_max: "0",
    })
}

/// Encodes the AJAX form payload for a named listing (`populaire` or `recents`).
pub fn build_listing_form(listing_id: &str, page: i32) -> String {
    let sort = if listing_id == "populaire" {
        "populaire"
    } else {
        "recents"
    };
    build_catalogue_form(&OriginesCatalogueParams {
        page,
        sort,
        ..Default::default()
    })
}

/// Builds the canonical web URL for a series slug.
pub fn manga_web_url(key_or_url: &str) -> String {
    let slug = to_manga_slug(key_or_url, &KNOWN_PATHS);
    format!("{BASE_URL}/{MANGA_PATH}/{slug}/")
}

/// Builds the canonical web URL for a `<manga-slug>/<chapter-slug>` key.
pub fn chapter_web_url(key_or_url: &str) -> String {
    let slug = to_chapter_slug(key_or_url, &KNOWN_PATHS);
    format!("{BASE_URL}/{MANGA_PATH}/{slug}/")
}

/// Constructs a [Manga] summary card from `a.ori-card` attributes.
pub fn build_card_manga(href: &str, title: &str, cover: Option<String>) -> Option<Manga> {
    let clean_title = normalize_whitespace(&decode_html_entities(title));
    let slug = to_manga_slug(href, &KNOWN_PATHS);
    if clean_title.is_empty() || slug.is_empty() {
        return None;
    }
    Some(Manga {
        key: slug.clone(),
        title: clean_title,
        cover: cover.map(|c| join_url(BASE_URL, &c)).filter(|c| !c.is_empty()),
        url: Some(manga_web_url(&slug)),
        ..Default::default()
    })
}

/// Resolves a Mangas-Origines deep link URL (`/oeuvre/<slug>` or `/catalogues/<slug>`).
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    if !url.starts_with(BASE_URL) {
        return None;
    }
    let rest = url.strip_prefix(BASE_URL)?;
    let has_known = KNOWN_PATHS
        .iter()
        .any(|prefix| rest.starts_with(&format!("/{prefix}/")));
    if !has_known {
        return None;
    }
    let slug = to_manga_slug(url, &KNOWN_PATHS);
    if slug.is_empty() {
        None
    } else {
        Some(DeepLinkResult::Manga { key: slug })
    }
}
