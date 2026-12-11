//! Pure `no_std` date parsing for French, ISO-8601, and relative timestamps.

mod calendar;
mod relative;

use aidoku::alloc::vec::Vec;
pub use calendar::{
    SECONDS_PER_DAY, civil_from_days, days_from_civil, days_in_month, is_leap_year,
    parse_iso_datetime,
};
use relative::{ascii_fold_french, parse_relative_date};

/// Parses a French (or English fallback) month name or abbreviation into `1..=12`.
pub fn parse_french_month(token: &str) -> Option<u32> {
    let cleaned = ascii_fold_french(token.trim_matches(|c: char| !c.is_alphanumeric()));
    match cleaned.as_str() {
        "janvier" | "janv" | "jan" | "january" => Some(1),
        "fevrier" | "fevr" | "fev" | "february" | "feb" => Some(2),
        "mars" | "mar" | "march" => Some(3),
        "avril" | "avr" | "april" | "apr" => Some(4),
        "mai" | "may" => Some(5),
        "juin" | "jun" | "june" => Some(6),
        "juillet" | "juil" | "jul" | "july" => Some(7),
        "aout" | "ao" | "aug" | "august" => Some(8),
        "septembre" | "sept" | "sep" | "september" => Some(9),
        "octobre" | "oct" | "october" => Some(10),
        "novembre" | "nov" | "november" => Some(11),
        "decembre" | "dec" | "december" => Some(12),
        _ => None,
    }
}

fn parse_numeric_dmy(input: &str) -> Option<i64> {
    let parts: Vec<&str> = input
        .split(['/', '-', '.'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() != 3 {
        return None;
    }
    let day: u32 = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let year: i32 = parts[2].parse().ok()?;
    if !(1970..=2100).contains(&year) {
        return None;
    }
    Some(days_from_civil(year, month, day)? * SECONDS_PER_DAY)
}

fn parse_day_token(token: &str) -> Option<u32> {
    let clean = token.trim_matches(|c: char| !c.is_alphanumeric());
    let clean = clean.strip_suffix("er").unwrap_or(clean);
    clean.parse::<u32>().ok().filter(|&d| (1..=31).contains(&d))
}

/// Parses French, English, numeric, ISO-8601, or relative date strings into Unix seconds.
pub fn parse_french_date(input: &str, now_ts: Option<i64>) -> Option<i64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(ts) = parse_iso_datetime(trimmed) {
        return Some(ts);
    }
    let folded = ascii_fold_french(trimmed);
    if let Some(ts) = parse_relative_date(&folded, now_ts) {
        return Some(ts);
    }
    if let Some(ts) = parse_numeric_dmy(trimmed) {
        return Some(ts);
    }

    let tokens: Vec<&str> = folded
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
        .collect();

    if tokens.len() >= 3 {
        if let (Some(day), Some(month), Ok(year)) = (
            parse_day_token(tokens[0]),
            parse_french_month(tokens[1]),
            tokens[2].parse::<i32>(),
        ) {
            return Some(days_from_civil(year, month, day)? * SECONDS_PER_DAY);
        }
        if let (Some(month), Some(day), Ok(year)) = (
            parse_french_month(tokens[0]),
            parse_day_token(tokens[1]),
            tokens[2].parse::<i32>(),
        ) {
            return Some(days_from_civil(year, month, day)? * SECONDS_PER_DAY);
        }
    }

    if tokens.len() == 2 {
        let (day, month) = if let (Some(d), Some(m)) =
            (parse_day_token(tokens[0]), parse_french_month(tokens[1]))
        {
            (d, m)
        } else if let (Some(m), Some(d)) =
            (parse_french_month(tokens[0]), parse_day_token(tokens[1]))
        {
            (d, m)
        } else {
            return None;
        };

        let now = now_ts?;
        let (current_year, _, _) = civil_from_days(now.div_euclid(SECONDS_PER_DAY));
        let mut ts = days_from_civil(current_year, month, day)? * SECONDS_PER_DAY;
        if ts > now {
            ts = days_from_civil(current_year - 1, month, day)? * SECONDS_PER_DAY;
        }
        return Some(ts);
    }

    None
}
