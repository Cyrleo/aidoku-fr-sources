//! Relative French/English date parsing and accent folding helpers.

use super::calendar::{SECONDS_PER_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE};
use aidoku::alloc::{string::String, vec::Vec};

/// Lowercases ASCII and folds common French diacritics to ASCII equivalents.
pub(crate) fn ascii_fold_french(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'à' | 'â' | 'ä' | 'À' | 'Â' | 'Ä' => 'a',
            'û' | 'ù' | 'ü' | 'Û' | 'Ù' | 'Ü' => 'u',
            'î' | 'ï' | 'Î' | 'Ï' => 'i',
            'ô' | 'ö' | 'Ô' | 'Ö' => 'o',
            'ç' | 'Ç' => 'c',
            other => other.to_ascii_lowercase(),
        };
        out.push(mapped);
    }
    out
}

/// Parses relative French and English date strings (`il y a 2 jours`, `hier`, `a day ago`, etc.).
pub(crate) fn parse_relative_date(folded: &str, now_ts: Option<i64>) -> Option<i64> {
    let now = now_ts?;
    if folded.contains("a l'instant") || folded == "maintenant" || folded == "just now" {
        return Some(now);
    }
    if folded == "aujourd'hui" || folded == "aujourdhui" || folded == "today" {
        return Some(now);
    }
    if folded == "avant-hier" {
        return Some(now - 2 * SECONDS_PER_DAY);
    }
    if folded == "hier" || folded == "yesterday" {
        return Some(now - SECONDS_PER_DAY);
    }

    let body = if let Some(rest) = folded.strip_prefix("il y a ") {
        rest.trim()
    } else {
        let rest = folded.strip_suffix(" ago")?;
        rest.trim()
    };

    let tokens: Vec<&str> = body.split_whitespace().collect();
    let mut amount: Option<i64> = None;
    let mut unit_secs: Option<i64> = None;
    for token in tokens {
        let tok = token.trim_matches(|c: char| !c.is_alphanumeric());
        if amount.is_none() {
            if let Ok(n) = tok.parse::<i64>() {
                amount = Some(n);
                continue;
            }
            if tok == "un" || tok == "une" || tok == "a" || tok == "an" {
                amount = Some(1);
                continue;
            }
        }
        unit_secs = match tok {
            "s" | "sec" | "seconde" | "secondes" | "second" | "seconds" => Some(1),
            "m" | "min" | "minute" | "minutes" => Some(SECONDS_PER_MINUTE),
            "h" | "heure" | "heures" | "hour" | "hours" => Some(SECONDS_PER_HOUR),
            "j" | "jour" | "jours" | "day" | "days" => Some(SECONDS_PER_DAY),
            "sem" | "semaine" | "semaines" | "week" | "weeks" => Some(7 * SECONDS_PER_DAY),
            "mois" | "month" | "months" => Some(30 * SECONDS_PER_DAY),
            "an" | "ans" | "annee" | "annees" | "year" | "years" => Some(365 * SECONDS_PER_DAY),
            _ => None,
        };
        if unit_secs.is_some() {
            break;
        }
    }
    Some(now - amount? * unit_secs?)
}
