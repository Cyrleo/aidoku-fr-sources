//! Pure XOR image decryption, Session-Token UUID generation, language filtering, and pagination.

use super::models::{BASE_URL, Language, Title};
use aidoku::{
    DeepLinkResult, Manga, MangaPageResult,
    alloc::{
        string::{String, ToString},
        vec::Vec,
    },
};

/// Decodes XOR-encrypted MANGA Plus page bytes using a hexadecimal key string.
pub fn decode_xor_image(data: &[u8], hex_key: &str) -> core::result::Result<Vec<u8>, &'static str> {
    let bytes = hex_key.trim().as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(2) {
        return Err("Invalid XOR encryption key length");
    }

    let mut key_stream = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        let hex_pair = core::str::from_utf8(pair).map_err(|_| "Non-UTF8 XOR key")?;
        let val = u8::from_str_radix(hex_pair, 16).map_err(|_| "Non-hex XOR key")?;
        key_stream.push(val);
    }

    Ok(data
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ key_stream[i % key_stream.len()])
        .collect())
}

/// Generates a deterministic-format UUID v4 Session-Token from a timestamp seed.
pub fn generate_session_token(mut seed: u64) -> String {
    let mut bytes = [0u8; 16];
    const A: u64 = 1_664_525;
    const C: u64 = 1_013_904_223;

    for chunk in bytes.chunks_mut(4) {
        seed = seed.wrapping_mul(A).wrapping_add(C);
        let le = seed.to_le_bytes();
        for (i, slot) in chunk.iter_mut().enumerate() {
            *slot = le[i];
        }
    }
    uuid::Builder::from_random_bytes(bytes)
        .into_uuid()
        .to_string()
}

/// Filters MANGA Plus titles by primary language, optionally allowing English fallback.
pub fn matches_language_for(
    title: &Title,
    primary: Language,
    include_english_fallback: bool,
) -> bool {
    match title.language() {
        Some(lang) if lang == primary => true,
        Some(Language::English) => include_english_fallback,
        None => true,
        Some(_) => false,
    }
}

/// Filters MANGA Plus titles to French (`Language::French`), optionally allowing English.
pub fn matches_language(title: &Title, include_english: bool) -> bool {
    matches_language_for(title, Language::French, include_english)
}

/// Paginates cached MANGA Plus directory titles into an Aidoku [MangaPageResult].
pub fn paginate_titles(titles: &[Title], page: i32, page_size: usize) -> MangaPageResult {
    let page_idx = usize::try_from(page.saturating_sub(1)).unwrap_or(0);
    let entries: Vec<Manga> = titles
        .iter()
        .skip(page_idx * page_size)
        .take(page_size)
        .cloned()
        .map(Manga::from)
        .collect();
    let has_next_page = (page_idx + 1) * page_size < titles.len();
    MangaPageResult {
        entries,
        has_next_page,
    }
}

/// Resolves a MANGA Plus `/titles/<id>` deep link URL.
pub fn parse_deep_link(url: &str) -> Option<DeepLinkResult> {
    let path = url.trim().strip_prefix(BASE_URL)?;
    let rest = path.strip_prefix("/titles/")?;
    let id = rest.split(['?', '#', '/']).next()?.trim();
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(DeepLinkResult::Manga {
        key: id.to_string(),
    })
}
