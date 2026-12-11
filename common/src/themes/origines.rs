//! Pure helpers for WordPress `child-origines` theme (e.g. Mangas-Origines).

use aidoku::{
    alloc::{
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::QueryParameters,
};
use serde::Deserialize;

/// Payload nested inside `admin-ajax.php?action=madara_child_catalogue` JSON responses.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct OriginesCatalogueData {
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub more: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct OriginesCatalogueResponse {
    #[serde(default)]
    success: bool,
    data: OriginesCatalogueData,
}

/// Parameters sent to `madara_child_catalogue`.
#[derive(Debug, Clone)]
pub struct OriginesCatalogueParams<'a> {
    pub page: i32,
    pub query: &'a str,
    pub genres: &'a str,
    pub status: &'a str,
    pub rating: &'a str,
    pub origin: &'a str,
    pub sort: &'a str,
    pub chapter_min: &'a str,
    pub chapter_max: &'a str,
}

impl Default for OriginesCatalogueParams<'_> {
    fn default() -> Self {
        Self {
            page: 1,
            query: "",
            genres: "",
            status: "tous",
            rating: "0",
            origin: "",
            sort: "recents",
            chapter_min: "0",
            chapter_max: "0",
        }
    }
}

/// Deserializes the AJAX JSON response returned by `madara_child_catalogue`.
pub fn parse_catalogue_response(
    json: &str,
) -> core::result::Result<OriginesCatalogueData, serde_json::Error> {
    let parsed: OriginesCatalogueResponse = serde_json::from_str(json)?;
    if !parsed.success && parsed.data.html.is_empty() {
        return Ok(OriginesCatalogueData {
            html: String::new(),
            more: false,
        });
    }
    Ok(parsed.data)
}

/// Encodes the URL-form body for `wp-admin/admin-ajax.php` (`madara_child_catalogue`).
pub fn build_catalogue_form(params: &OriginesCatalogueParams<'_>) -> String {
    let page = if params.page > 0 { params.page } else { 1 };
    let mut form = QueryParameters::new();
    form.push("action", Some("madara_child_catalogue"));
    form.push("s", Some(params.query.trim()));
    form.push("genres", Some(params.genres));
    form.push("statut", Some(params.status));
    form.push("note", Some(params.rating));
    form.push("origine", Some(params.origin));
    form.push("tri", Some(params.sort));
    form.push("chmin", Some(params.chapter_min));
    form.push("chmax", Some(params.chapter_max));
    form.push("page", Some(&page.to_string()));
    form.push("auteur", Some(""));
    form.push("artiste", Some(""));
    form.push("annee", Some(""));
    form.to_string()
}

fn path_segments<'a>(input: &'a str, known_paths: &[&str]) -> Vec<&'a str> {
    let path = if let Some(pos) = input.find("://") {
        let rest = &input[pos + 3..];
        rest.find('/').map(|idx| &rest[idx..]).unwrap_or("")
    } else {
        input
    };
    let clean = path.split(['?', '#']).next().unwrap_or(path);
    clean
        .split('/')
        .filter(|seg| !seg.is_empty() && !known_paths.contains(seg))
        .collect()
}

/// Extracts the canonical series slug from an Origines URL or path.
pub fn to_manga_slug(input: &str, known_paths: &[&str]) -> String {
    path_segments(input, known_paths)
        .first()
        .copied()
        .unwrap_or(input.trim_matches('/'))
        .to_string()
}

/// Extracts the `<manga-slug>/<chapter-slug>` key from an Origines chapter URL or path.
pub fn to_chapter_slug(input: &str, known_paths: &[&str]) -> String {
    let segs = path_segments(input, known_paths);
    if segs.len() >= 2 {
        let mut out = String::with_capacity(segs[0].len() + 1 + segs[1].len());
        out.push_str(segs[0]);
        out.push('/');
        out.push_str(segs[1]);
        out
    } else {
        to_manga_slug(input, known_paths)
    }
}
