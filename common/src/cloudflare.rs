//! Pure Cloudflare and HTTP error classification helpers.

use crate::constants::{
    HTTP_FORBIDDEN, HTTP_NOT_FOUND, HTTP_SERVICE_UNAVAILABLE, HTTP_TOO_MANY_REQUESTS,
};
use aidoku::{
    AidokuError,
    alloc::{format, string::String},
};

/// Normalized HTTP failure categories across sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpFailure {
    CloudflareChallenge,
    RateLimited,
    Forbidden,
    NotFound,
    ServiceUnavailable,
    HttpStatus(i32),
}

const CLOUDFLARE_BODY_MARKERS: [&str; 6] = [
    "just a moment",
    "cf-browser-verification",
    "attention required",
    "_cf_chl_opt",
    "cf-mitigated",
    "enable javascript and cookies to continue",
];

fn contains_ascii_case_insensitive(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || n.len() > h.len() {
        return false;
    }
    h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}

/// Checks whether a response body snippet looks like a Cloudflare challenge page.
pub fn is_cloudflare_body(body_preview: &str) -> bool {
    CLOUDFLARE_BODY_MARKERS
        .iter()
        .any(|marker| contains_ascii_case_insensitive(body_preview, marker))
}

/// Classifies an HTTP status code and optional headers/body into a normalized [HttpFailure].
///
/// Returns `None` for `200..=299` responses.
pub fn classify_response(
    status_code: i32,
    cf_mitigated: Option<&str>,
    server_header: Option<&str>,
    body_preview: Option<&str>,
) -> Option<HttpFailure> {
    if (200..=299).contains(&status_code) {
        return None;
    }

    let is_cf_status = status_code == HTTP_FORBIDDEN || status_code == HTTP_SERVICE_UNAVAILABLE;
    if is_cf_status {
        let mitigated = cf_mitigated
            .map(|val| val.trim().eq_ignore_ascii_case("challenge"))
            .unwrap_or(false);
        let cf_server = server_header
            .map(|srv| contains_ascii_case_insensitive(srv, "cloudflare"))
            .unwrap_or(false);
        let cf_body = body_preview.map(is_cloudflare_body).unwrap_or(false);

        if mitigated || cf_server || cf_body {
            return Some(HttpFailure::CloudflareChallenge);
        }
    }

    Some(match status_code {
        HTTP_TOO_MANY_REQUESTS => HttpFailure::RateLimited,
        HTTP_FORBIDDEN => HttpFailure::Forbidden,
        HTTP_NOT_FOUND => HttpFailure::NotFound,
        HTTP_SERVICE_UNAVAILABLE => HttpFailure::ServiceUnavailable,
        code => HttpFailure::HttpStatus(code),
    })
}

/// Translates an [HttpFailure] into an actionable [AidokuError] message.
pub fn failure_to_aidoku_error(failure: HttpFailure, site_name: &str) -> AidokuError {
    let msg: String = match failure {
        HttpFailure::CloudflareChallenge => format!(
            "Protection Cloudflare détectée sur {site_name} (HTTP 403/503). Ouvrez la source dans la WebView Aidoku pour résoudre le défi puis réessayez."
        ),
        HttpFailure::RateLimited => format!(
            "Trop de requêtes vers {site_name} (HTTP 429). Patientez quelques instants avant de réessayer."
        ),
        HttpFailure::Forbidden => format!(
            "Accès refusé par {site_name} (HTTP 403)."
        ),
        HttpFailure::NotFound => format!(
            "Contenu introuvable sur {site_name} (HTTP 404)."
        ),
        HttpFailure::ServiceUnavailable => format!(
            "Service temporairement indisponible sur {site_name} (HTTP 503)."
        ),
        HttpFailure::HttpStatus(code) => format!(
            "Erreur HTTP {code} retournée par {site_name}."
        ),
    };
    AidokuError::message(msg)
}
