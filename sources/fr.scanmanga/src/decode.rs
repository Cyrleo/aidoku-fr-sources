//! Pure Scan-Manga reader payload decoder (Base64 + zlib/raw deflate + hex suffix + reverse).

use aidoku::alloc::{
    collections::BTreeMap,
    format,
    string::String,
    vec::Vec,
};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use miniz_oxide::inflate::{decompress_to_vec, decompress_to_vec_zlib};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct PageEntry {
    f: String,
    e: String,
}

#[derive(Debug, Deserialize)]
struct UrlPayload {
    #[serde(rename = "dN")]
    d_n: String,
    s: String,
    v: String,
    c: String,
    p: BTreeMap<String, PageEntry>,
}

fn decode_b64_tolerant(raw: &str) -> core::result::Result<Vec<u8>, &'static str> {
    let cleaned: String = raw.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if cleaned.is_empty() {
        return Err("Empty base64 payload");
    }
    STANDARD
        .decode(&cleaned)
        .or_else(|_| STANDARD_NO_PAD.decode(&cleaned))
        .map_err(|_| "Invalid base64 payload")
}

/// Extracts the numeric chapter identifier from a Scan-Manga chapter URL (`..._<id>.html`).
pub fn extract_chapter_id(chapter_url: &str) -> Option<u32> {
    let path = chapter_url.split(['?', '#']).next().unwrap_or(chapter_url);
    let stem = path.strip_suffix(".html").unwrap_or(path);
    let (_, tail) = stem.rsplit_once('_')?;
    tail.parse::<u32>().ok()
}

/// Decodes an obfuscated `/lel/<id>.json` response string into ordered HTTPS image URLs.
pub fn decode_lel_payload(
    raw_b64: &str,
    chapter_id: u32,
) -> core::result::Result<Vec<String>, &'static str> {
    let trimmed = raw_b64.trim();
    if trimmed.is_empty() || trimmed.to_lowercase().contains("error") {
        return Err("Scan-Manga reader API returned an error response");
    }

    let compressed = decode_b64_tolerant(trimmed)?;
    let inflated_bytes = decompress_to_vec_zlib(&compressed)
        .or_else(|_| decompress_to_vec(&compressed))
        .map_err(|_| "Failed to inflate Scan-Manga payload")?;

    let inflated = String::from_utf8(inflated_bytes).map_err(|_| "Non-UTF8 inflated payload")?;
    let hex_suffix = format!("{chapter_id:x}");
    let without_suffix = inflated
        .strip_suffix(&hex_suffix)
        .or_else(|| {
            let upper = format!("{chapter_id:X}");
            inflated.strip_suffix(&upper)
        })
        .unwrap_or(&inflated);

    let reversed: String = without_suffix.chars().rev().collect();
    let json_bytes = decode_b64_tolerant(&reversed)?;
    let payload: UrlPayload =
        serde_json::from_slice(&json_bytes).map_err(|_| "Invalid Scan-Manga JSON payload")?;

    let base_img_url = format!(
        "https://{}/{}/{}/{}",
        payload.d_n.trim_matches('/'),
        payload.s.trim_matches('/'),
        payload.v.trim_matches('/'),
        payload.c.trim_matches('/')
    );

    let mut indexed: Vec<(u32, String)> = payload
        .p
        .into_iter()
        .filter_map(|(k, page)| {
            let idx = k.parse::<u32>().ok()?;
            let url = format!("{base_img_url}/{}.{}", page.f, page.e);
            if url.contains("/lelsec") {
                return None;
            }
            Some((idx, url))
        })
        .collect();

    indexed.sort_by_key(|(idx, _)| *idx);
    Ok(indexed.into_iter().map(|(_, url)| url).collect())
}

/// Extracts an embedded `/lel/` payload string from reader HTML if present.
pub fn extract_embedded_lel_payload(html: &str) -> Option<&str> {
    for marker in ["\"payload\":\"", "'payload':'", "lel_data=\"", "lel_data='"] {
        if let Some(idx) = html.find(marker) {
            let rest = &html[idx + marker.len()..];
            let quote = if marker.ends_with('"') { '"' } else { '\'' };
            if let Some(end) = rest.find(quote) {
                return Some(&rest[..end]);
            }
        }
    }
    None
}
