//! Metadata inference helpers for manga status and content rating.

use aidoku::{ContentRating, MangaStatus, alloc::string::String};

/// Maps French or English publication status text to [MangaStatus].
pub fn parse_french_status(text: &str) -> MangaStatus {
    let lower = text.trim().to_lowercase();
    if lower.contains("en cours") || lower.contains("ongoing") {
        MangaStatus::Ongoing
    } else if lower.contains("termin")
        || lower.contains("fini")
        || lower.contains("complet")
        || lower.contains("completed")
    {
        MangaStatus::Completed
    } else if lower.contains("pause") || lower.contains("hiatus") {
        MangaStatus::Hiatus
    } else if lower.contains("abandon")
        || lower.contains("annul")
        || lower.contains("dropped")
        || lower.contains("cancel")
    {
        MangaStatus::Cancelled
    } else {
        MangaStatus::Unknown
    }
}

/// Infers [ContentRating] from genre/tag labels.
pub fn infer_content_rating(tags: &[String]) -> ContentRating {
    let mut suggestive = false;
    for tag in tags {
        let lower = tag.trim().to_lowercase();
        if matches!(
            lower.as_str(),
            "hentai" | "adulte" | "adult" | "erotique" | "érotique" | "smut" | "pornographique" | "18+"
        ) {
            return ContentRating::NSFW;
        }
        if matches!(lower.as_str(), "ecchi" | "mature" | "gore" | "violence") {
            suggestive = true;
        }
    }
    if suggestive {
        ContentRating::Suggestive
    } else {
        ContentRating::Safe
    }
}
