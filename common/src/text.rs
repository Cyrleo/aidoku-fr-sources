//! Text sanitization, HTML entity decoding, URL joining, and JSON extraction helpers.

use aidoku::alloc::{format, string::String, vec::Vec};

pub use crate::metadata::{infer_content_rating, parse_french_status};

/// Collapses consecutive whitespace into single spaces and trims ends.
pub fn normalize_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = true;
    for ch in input.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn decode_named_entity(entity: &str) -> Option<&'static str> {
    match entity {
        "amp" => Some("&"),
        "lt" => Some("<"),
        "gt" => Some(">"),
        "quot" => Some("\""),
        "apos" => Some("'"),
        "nbsp" => Some(" "),
        "laquo" => Some("«"),
        "raquo" => Some("»"),
        "lsquo" => Some("‘"),
        "rsquo" => Some("’"),
        "ldquo" => Some("“"),
        "rdquo" => Some("”"),
        "hellip" => Some("…"),
        "ndash" => Some("–"),
        "mdash" => Some("—"),
        _ => None,
    }
}

fn decode_numeric_entity(entity: &str) -> Option<char> {
    let code = if let Some(hex) = entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X")) {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        let dec = entity.strip_prefix('#')?;
        dec.parse::<u32>().ok()?
    };
    char::from_u32(code)
}

/// Decodes common named, decimal, and hexadecimal HTML entities.
pub fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp_idx) = rest.find('&') {
        out.push_str(&rest[..amp_idx]);
        let after_amp = &rest[amp_idx + 1..];
        if let Some(semi_idx) = after_amp.find(';')
            && semi_idx <= 12
        {
            let entity = &after_amp[..semi_idx];
            if let Some(decoded) = decode_named_entity(entity) {
                out.push_str(decoded);
                rest = &after_amp[semi_idx + 1..];
                continue;
            }
            if let Some(ch) = decode_numeric_entity(entity) {
                out.push(ch);
                rest = &after_amp[semi_idx + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after_amp;
    }
    out.push_str(rest);
    out
}

/// Strips HTML tags, decodes entities, and normalizes whitespace.
pub fn strip_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    normalize_whitespace(&decode_html_entities(&out))
}

/// Resolves a full URL, protocol-relative URL, or relative path against `base_url`.
pub fn join_url(base_url: &str, path_or_url: &str) -> String {
    let target = path_or_url.trim();
    if target.is_empty() {
        return String::from(base_url.trim_end_matches('/'));
    }
    if target.starts_with("http://") || target.starts_with("https://") {
        return String::from(target);
    }
    let base = base_url.trim().trim_end_matches('/');
    let scheme = if base.starts_with("http://") {
        "http:"
    } else {
        "https:"
    };
    if target.starts_with("//") {
        return format!("{scheme}{target}");
    }
    let origin = if let Some(scheme_pos) = base.find("://") {
        let host_start = scheme_pos + 3;
        if let Some(path_pos) = base[host_start..].find('/') {
            &base[..host_start + path_pos]
        } else {
            base
        }
    } else {
        base
    };
    if target.starts_with('/') {
        format!("{origin}{target}")
    } else {
        format!("{base}/{}", target.trim_start_matches('/'))
    }
}

/// Extracts the identifying slug from a URL or path, stripping `known_prefixes`.
pub fn extract_slug(url_or_path: &str, known_prefixes: &[&str]) -> String {
    let without_scheme = if let Some(pos) = url_or_path.find("://") {
        let rest = &url_or_path[pos + 3..];
        rest.find('/').map(|idx| &rest[idx..]).unwrap_or("")
    } else {
        url_or_path
    };
    let clean = without_scheme
        .split(['?', '#'])
        .next()
        .unwrap_or(without_scheme);
    let segments: Vec<&str> = clean
        .split('/')
        .filter(|seg| !seg.is_empty() && !known_prefixes.contains(seg))
        .collect();
    segments.first().copied().unwrap_or_default().into()
}

/// Extracts a balanced JSON object `{...}` or array `[...]` located right after `marker`.
pub fn extract_balanced_json<'a>(source: &'a str, marker: &str) -> Option<&'a str> {
    let marker_idx = source.find(marker)?;
    let tail = &source[marker_idx + marker.len()..];
    let rel_start = tail.find(['{', '['])?;
    let json_tail = &tail[rel_start..];
    let (open, close) = if json_tail.starts_with('{') {
        (b'{', b'}')
    } else {
        (b'[', b']')
    };

    let bytes = json_tail.as_bytes();
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut escaped = false;

    for (idx, &byte) in bytes.iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }

        if byte == b'"' {
            in_string = true;
        } else if byte == open {
            depth += 1;
        } else if byte == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(&json_tail[..=idx]);
            }
        }
    }
    None
}
