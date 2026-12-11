//! Pure URL builders and slug extractors for FuzzyDoodle sites (e.g. Lelscan-VF).

use aidoku::{
    alloc::{
        format,
        string::{String, ToString},
        vec::Vec,
    },
    helpers::uri::QueryParameters,
};

/// Builds a FuzzyDoodle `/manga` search/listing URL with optional query and filters.
pub fn build_search_url(
    base_url: &str,
    page: i32,
    query: Option<&str>,
    manga_type: Option<&str>,
    status: Option<&str>,
    genres: &[String],
) -> String {
    let mut qs = QueryParameters::new();

    if let Some(q) = query.map(str::trim).filter(|q| !q.is_empty()) {
        qs.push("title", Some(q));
    }
    if let Some(ty) = manga_type.map(str::trim).filter(|v| !v.is_empty()) {
        qs.push("type", Some(ty));
    }
    if let Some(st) = status.map(str::trim).filter(|v| !v.is_empty()) {
        qs.push("status", Some(st));
    }
    for genre in genres {
        let trimmed = genre.trim();
        if !trimmed.is_empty() {
            qs.push("genre[]", Some(trimmed));
        }
    }
    if page > 1 {
        qs.push("page", Some(&page.to_string()));
    }

    let base = base_url.trim_end_matches('/');
    if qs.is_empty() {
        format!("{base}/manga")
    } else {
        format!("{base}/manga?{qs}")
    }
}

fn clean_path_segments(href: &str) -> Vec<&str> {
    let path = if let Some(pos) = href.find("://") {
        let rest = &href[pos + 3..];
        rest.find('/').map(|idx| &rest[idx..]).unwrap_or("")
    } else {
        href
    };
    let clean = path.split(['?', '#']).next().unwrap_or(path);
    clean.split('/').filter(|seg| !seg.is_empty()).collect()
}

/// Extracts the manga slug from a FuzzyDoodle `/manga/<slug>` link, ignoring `/manga/random`.
pub fn extract_manga_slug(href: &str) -> Option<String> {
    let segs = clean_path_segments(href);
    let idx = segs.iter().position(|&s| s == "manga")?;
    let slug = segs.get(idx + 1).copied()?;
    if slug.is_empty() || slug == "random" {
        return None;
    }
    Some(slug.to_string())
}

/// Extracts `<slug>/<chapter>` from a FuzzyDoodle `/manga/<slug>/<chapter>` link.
pub fn extract_chapter_key(href: &str) -> Option<String> {
    let segs = clean_path_segments(href);
    let idx = segs.iter().position(|&s| s == "manga")?;
    let slug = segs.get(idx + 1).copied()?;
    let chapter = segs.get(idx + 2).copied()?;
    if slug.is_empty() || chapter.is_empty() || slug == "random" {
        return None;
    }
    Some(format!("{slug}/{chapter}"))
}
