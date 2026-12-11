//! Pure `panneauScan`, `creerListe`, `newSP`, and page URL builders for Anime-Sama.

use crate::parser::BASE_URL;
use aidoku::{
    Chapter,
    alloc::{
        collections::BTreeMap,
        format,
        string::{String, ToString},
        vec,
        vec::Vec,
    },
    helpers::uri::encode_uri_component,
};
use common::{
    chapter::{parse_chapter_number, sort_chapters_desc},
    text::{join_url, normalize_whitespace},
};

fn capitalize_first(input: &str) -> String {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::with_capacity(input.len());
    for ch in first.to_uppercase() {
        out.push(ch);
    }
    out.push_str(chars.as_str());
    out
}

/// Extracts `(scanlator_label, rel_path)` pairs from `panneauScan("label", "path")` calls.
pub fn extract_scan_panels(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let marker = "panneauScan(";
    let mut offset = 0;

    while let Some(rel) = html[offset..].find(marker) {
        let start = offset + rel + marker.len();
        offset = start;
        let rest = html[start..].trim_start();
        let Some(after_q1) = rest.strip_prefix('"') else {
            continue;
        };
        let Some(end_q1) = after_q1.find('"') else {
            continue;
        };
        let raw_label = &after_q1[..end_q1];
        let after_comma = after_q1[end_q1 + 1..].trim_start();
        let Some(after_c) = after_comma.strip_prefix(',') else {
            continue;
        };
        let Some(after_q2) = after_c.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some(end_q2) = after_q2.find('"') else {
            continue;
        };
        let rel_path = after_q2[..end_q2].trim();

        if raw_label == "nom" || rel_path == "url" || rel_path.contains("va") || rel_path.is_empty() {
            continue;
        }
        let cleaned_label = raw_label.replace("Scans", "").replace(['(', ')'], "");
        let label = capitalize_first(&normalize_whitespace(&cleaned_label));
        let path_str = rel_path.trim_matches('/').to_string();
        if !out.iter().any(|(_, existing)| existing == &path_str) {
            out.push((label, path_str));
        }
    }
    out
}

/// Builds chapters for a scan panel from inline `creerListe`/`newSP` calls + PHP count map.
pub fn build_panel_chapters(
    sub_html: &str,
    oeuvre: &str,
    scanlator_label: &str,
    rel_path: &str,
    series_key: &str,
    api_counts: &BTreeMap<String, i32>,
) -> Vec<Chapter> {
    let mut names: Vec<String> = Vec::new();
    let mut special_count: usize = 0;

    if sub_html.contains("resetListe()") {
        for cmd in sub_html.split(';') {
            if let Some(args) = extract_call_args(cmd, "creerListe(") {
                let parts: Vec<&str> = args.split(',').collect();
                if parts.len() == 2
                    && let (Ok(start), Ok(end)) = (
                        parts[0].trim().parse::<i32>(),
                        parts[1].trim().parse::<i32>(),
                    )
                    && start <= end
                    && (end - start) <= 10_000
                {
                    for num in start..=end {
                        names.push(num.to_string());
                    }
                }
            } else if let Some(args) = extract_call_args(cmd, "newSP(") {
                let cleaned = args.trim().trim_matches('"').trim_matches('\'').trim();
                if !cleaned.is_empty() {
                    names.push(cleaned.to_string());
                    special_count += 1;
                }
            }
        }
    }

    while names.len() < api_counts.len() {
        let next_num = names.len() + 1 - special_count.min(names.len());
        names.push(next_num.to_string());
    }

    let panel_url = format!(
        "{}{}/",
        join_url(BASE_URL, series_key),
        rel_path.trim_matches('/')
    );
    let scanlators = if scanlator_label.is_empty() {
        None
    } else {
        Some(vec![scanlator_label.to_string()])
    };

    names
        .into_iter()
        .enumerate()
        .map(|(idx, label)| {
            let api_id = idx + 1;
            let full_label = format!("Chapitre {label}");
            let chapter_number = parse_chapter_number(&full_label);
            Chapter {
                key: format!("{oeuvre}|{api_id}"),
                title: if chapter_number.is_none() {
                    Some(full_label)
                } else {
                    None
                },
                chapter_number,
                scanlators: scanlators.clone(),
                url: Some(panel_url.clone()),
                ..Default::default()
            }
        })
        .collect()
}

fn extract_call_args<'a>(command: &'a str, marker: &str) -> Option<&'a str> {
    let idx = command.find(marker)?;
    let after = &command[idx + marker.len()..];
    let end = after.find(')')?;
    Some(&after[..end])
}

/// Sorts parsed Anime-Sama chapters descending cleanly.
pub fn finalize_chapters(chapters: &mut [Chapter]) {
    sort_chapters_desc(chapters);
}

/// Builds the PHP image count endpoint URL for an `oeuvre` title.
pub fn build_count_api_url(oeuvre: &str) -> String {
    format!(
        "{BASE_URL}/s2/scans/get_nb_chap_et_img.php?oeuvre={}",
        encode_uri_component(oeuvre)
    )
}

/// Generates ordered 1..=`count` page URLs for an Anime-Sama chapter.
pub fn build_page_urls(oeuvre: &str, chapter_id: &str, count: i32) -> Vec<String> {
    if count <= 0 {
        return Vec::new();
    }
    let encoded_oeuvre = encode_uri_component(oeuvre);
    (1..=count)
        .map(|idx| format!("{BASE_URL}/s2/scans/{encoded_oeuvre}/{chapter_id}/{idx}.jpg"))
        .collect()
}
