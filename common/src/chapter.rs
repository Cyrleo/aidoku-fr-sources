//! Chapter and volume number parsing and sorting helpers.

use aidoku::{Chapter, alloc::string::String};
use core::cmp::Ordering;

const VOLUME_PREFIXES: [&str; 6] = ["volume", "vol.", "vol", "tome", "t.", "v."];
const CHAPTER_PREFIXES: [&str; 14] = [
    "chapitres",
    "chapitre",
    "chapters",
    "chapter",
    "episode",
    "épisode",
    "chap.",
    "chap",
    "ch.",
    "ch",
    "ep.",
    "ep",
    "c.",
    "#",
];

fn extract_leading_number(slice: &str) -> Option<(f32, usize)> {
    let mut chars = slice.char_indices().peekable();
    while let Some(&(_, ch)) = chars.peek() {
        if ch.is_whitespace() || matches!(ch, ':' | '-' | '.' | 'n' | '°') {
            chars.next();
        } else {
            break;
        }
    }

    let start = chars.peek()?.0;
    let mut end = start;
    let mut seen_digit = false;
    let mut seen_sep = false;

    for (idx, ch) in chars {
        if ch.is_ascii_digit() {
            seen_digit = true;
            end = idx + ch.len_utf8();
        } else if (ch == '.' || ch == ',') && seen_digit && !seen_sep {
            let next = slice[idx + ch.len_utf8()..].chars().next();
            if next.is_some_and(|c| c.is_ascii_digit()) {
                seen_sep = true;
                end = idx + ch.len_utf8();
            } else {
                break;
            }
        } else {
            break;
        }
    }

    if !seen_digit {
        return None;
    }
    let normalized: String = slice[start..end]
        .chars()
        .map(|c| if c == ',' { '.' } else { c })
        .collect();
    normalized.parse::<f32>().ok().map(|n| (n, end))
}

fn find_prefixed_number(text: &str, prefixes: &[&str]) -> Option<(f32, usize, usize)> {
    let lower = text.to_lowercase();
    for prefix in prefixes {
        let mut search_from = 0;
        while let Some(rel_idx) = lower[search_from..].find(prefix) {
            let abs_idx = search_from + rel_idx;
            let prev_char = lower[..abs_idx].chars().next_back();
            let boundary_ok = prefix == &"#" || prev_char.is_none_or(|c| !c.is_alphabetic());

            let after_idx = abs_idx + prefix.len();
            let next_char = lower[after_idx..].chars().next();
            let suffix_ok = next_char.is_none_or(|c| !c.is_alphabetic());

            if boundary_ok && suffix_ok
                && let Some((num, consumed)) = extract_leading_number(&text[after_idx..])
            {
                return Some((num, abs_idx, after_idx + consumed));
            }
            search_from = abs_idx + prefix.len();
        }
    }
    None
}

/// Extracts a volume number (`Tome 3`, `Vol. 12`, `Volume 5`, etc.) from a label.
pub fn parse_volume_number(text: &str) -> Option<f32> {
    find_prefixed_number(text, &VOLUME_PREFIXES).map(|(num, _, _)| num)
}

/// Extracts a chapter number from a label, avoiding confusion with preceding volume numbers.
pub fn parse_chapter_number(text: &str) -> Option<f32> {
    if let Some((num, _, _)) = find_prefixed_number(text, &CHAPTER_PREFIXES) {
        return Some(num);
    }

    let lower = text.to_lowercase();
    if lower.contains("prologue") {
        return Some(0.0);
    }

    let cleaned = if let Some((_, start, end)) = find_prefixed_number(text, &VOLUME_PREFIXES) {
        let mut s = String::with_capacity(text.len());
        s.push_str(&text[..start]);
        s.push(' ');
        s.push_str(&text[end..]);
        s
    } else {
        String::from(text)
    };

    let mut last_num: Option<f32> = None;
    let mut idx = 0;
    let bytes = cleaned.as_bytes();
    while idx < bytes.len() {
        if bytes[idx].is_ascii_digit()
            && let Some((num, end)) = extract_leading_number(&cleaned[idx..])
        {
            last_num = Some(num);
            idx += end;
            continue;
        }
        idx += 1;
    }
    last_num
}

fn cmp_opt_f32_desc(a: Option<f32>, b: Option<f32>) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => y.total_cmp(&x),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// Sorts chapters in descending order by chapter number, volume number, and upload timestamp.
pub fn sort_chapters_desc(chapters: &mut [Chapter]) {
    chapters.sort_by(|a, b| {
        cmp_opt_f32_desc(a.chapter_number, b.chapter_number)
            .then_with(|| cmp_opt_f32_desc(a.volume_number, b.volume_number))
            .then_with(|| b.date_uploaded.cmp(&a.date_uploaded))
    });
}
