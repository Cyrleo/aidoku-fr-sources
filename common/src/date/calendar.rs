//! Gregorian calendar math and ISO-8601 date parsing helpers.

pub const SECONDS_PER_MINUTE: i64 = 60;
pub const SECONDS_PER_HOUR: i64 = 3_600;
pub const SECONDS_PER_DAY: i64 = 86_400;

/// Returns whether a Gregorian year is a leap year.
pub const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

/// Returns the number of days in a given Gregorian `(year, month)`.
pub const fn days_in_month(year: i32, month: u32) -> Option<u32> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

/// Converts a Gregorian `(year, month, day)` date to Unix days since 1970-01-01.
pub fn days_from_civil(year: i32, month: u32, day: u32) -> Option<i64> {
    let max_day = days_in_month(year, month)?;
    if day == 0 || day > max_day {
        return None;
    }
    let y = i64::from(year) - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i64::from(month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Converts Unix days since 1970-01-01 back to Gregorian `(year, month, day)`.
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = (y + i64::from(m <= 2)) as i32;
    (year, m as u32, d as u32)
}

/// Parses ISO-8601 dates (`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SSZ`, `.sssZ`, or `+HH:MM`).
pub fn parse_iso_datetime(input: &str) -> Option<i64> {
    let s = input.trim();
    let bytes = s.as_bytes();
    if bytes.len() < 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: i32 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let base_days = days_from_civil(year, month, day)?;
    let mut ts = base_days * SECONDS_PER_DAY;

    let rest = s.get(10..)?;
    if rest.is_empty() {
        return Some(ts);
    }
    if !rest.starts_with('T') && !rest.starts_with('t') && !rest.starts_with(' ') {
        return None;
    }

    let time_part = &rest[1..];
    let hour: i64 = time_part.get(0..2)?.parse().ok()?;
    if time_part.as_bytes().get(2) != Some(&b':') {
        return None;
    }
    let minute: i64 = time_part.get(3..5)?.parse().ok()?;
    if !(0..24).contains(&hour) || !(0..60).contains(&minute) {
        return None;
    }
    let mut after_hm = time_part.get(5..).unwrap_or("");
    let mut second: i64 = 0;
    if after_hm.starts_with(':') {
        second = after_hm.get(1..3)?.parse().ok()?;
        if !(0..60).contains(&second) {
            return None;
        }
        after_hm = after_hm.get(3..).unwrap_or("");
    }
    ts += hour * SECONDS_PER_HOUR + minute * SECONDS_PER_MINUTE + second;

    if let Some(frac) = after_hm.strip_prefix('.') {
        let digits = frac.bytes().take_while(|b| b.is_ascii_digit()).count();
        after_hm = &frac[digits..];
    }

    if let Some(offset) = parse_tz_offset(after_hm) {
        ts -= offset;
    }
    Some(ts)
}

fn parse_tz_offset(tz: &str) -> Option<i64> {
    let t = tz.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let sign = if t.starts_with('+') {
        1
    } else if t.starts_with('-') {
        -1
    } else {
        return None;
    };
    let digits: aidoku::alloc::string::String =
        t[1..].chars().filter(|c| c.is_ascii_digit()).collect();
    let (h, m) = if digits.len() >= 4 {
        (
            digits[0..2].parse::<i64>().ok()?,
            digits[2..4].parse::<i64>().ok()?,
        )
    } else if digits.len() == 2 {
        (digits.parse::<i64>().ok()?, 0)
    } else {
        return None;
    };
    Some(sign * (h * SECONDS_PER_HOUR + m * SECONDS_PER_MINUTE))
}
