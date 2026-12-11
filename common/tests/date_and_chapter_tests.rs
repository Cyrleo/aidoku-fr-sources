use aidoku::Chapter;
use common::chapter::{parse_chapter_number, parse_volume_number, sort_chapters_desc};
use common::date::{civil_from_days, days_from_civil, parse_french_date, parse_french_month};

#[test]
fn civil_roundtrip_and_leap_years() {
    assert_eq!(days_from_civil(1970, 1, 1), Some(0));
    assert_eq!(civil_from_days(0), (1970, 1, 1));

    let leap = days_from_civil(2024, 2, 29).expect("2024 is a leap year");
    assert_eq!(civil_from_days(leap), (2024, 2, 29));

    assert_eq!(days_from_civil(2025, 2, 29), None);
    assert_eq!(days_from_civil(2024, 2, 30), None);
    assert_eq!(days_from_civil(2024, 13, 1), None);
}

#[test]
fn french_month_variants() {
    assert_eq!(parse_french_month("août"), Some(8));
    assert_eq!(parse_french_month("aout"), Some(8));
    assert_eq!(parse_french_month("AOÛT"), Some(8));
    assert_eq!(parse_french_month("février"), Some(2));
    assert_eq!(parse_french_month("fev."), Some(2));
    assert_eq!(parse_french_month("déc."), Some(12));
    assert_eq!(parse_french_month("juil."), Some(7));
    assert_eq!(parse_french_month("unknown"), None);
}

#[test]
fn iso_and_french_absolute_dates() {
    let expected_2025_03_17 = days_from_civil(2025, 3, 17).unwrap() * 86_400;
    assert_eq!(parse_french_date("2025-03-17", None), Some(expected_2025_03_17));
    assert_eq!(
        parse_french_date("2025-03-17T06:14:50Z", None),
        Some(expected_2025_03_17 + 6 * 3600 + 14 * 60 + 50)
    );
    assert_eq!(
        parse_french_date("2025-03-17T06:14:50.123Z", None),
        Some(expected_2025_03_17 + 6 * 3600 + 14 * 60 + 50)
    );
    assert_eq!(
        parse_french_date("2025-03-17T08:14:50+02:00", None),
        Some(expected_2025_03_17 + 6 * 3600 + 14 * 60 + 50)
    );

    let expected_2026_08_08 = days_from_civil(2026, 8, 8).unwrap() * 86_400;
    assert_eq!(
        parse_french_date("8 Août 2026", None),
        Some(expected_2026_08_08)
    );
    assert_eq!(
        parse_french_date("août 8, 2026", None),
        Some(expected_2026_08_08)
    );
    assert_eq!(
        parse_french_date("08/08/2026", None),
        Some(expected_2026_08_08)
    );

    let expected_2026_01_01 = days_from_civil(2026, 1, 1).unwrap() * 86_400;
    assert_eq!(
        parse_french_date("1er janvier 2026", None),
        Some(expected_2026_01_01)
    );
}

#[test]
fn yearless_french_dates_roll_back_in_january() {
    let now_jan_10_2026 = days_from_civil(2026, 1, 10).unwrap() * 86_400 + 3600;
    let dec_28_2025 = days_from_civil(2025, 12, 28).unwrap() * 86_400;
    let jan_08_2026 = days_from_civil(2026, 1, 8).unwrap() * 86_400;

    assert_eq!(
        parse_french_date("28 Décembre", Some(now_jan_10_2026)),
        Some(dec_28_2025)
    );
    assert_eq!(
        parse_french_date("8 Janvier", Some(now_jan_10_2026)),
        Some(jan_08_2026)
    );
    assert_eq!(parse_french_date("28 Décembre", None), None);
}

#[test]
fn french_and_english_relative_dates() {
    let now = 1_796_992_800;
    assert_eq!(parse_french_date("à l'instant", Some(now)), Some(now));
    assert_eq!(parse_french_date("aujourd'hui", Some(now)), Some(now));
    assert_eq!(parse_french_date("hier", Some(now)), Some(now - 86_400));
    assert_eq!(
        parse_french_date("il y a 2 jours", Some(now)),
        Some(now - 2 * 86_400)
    );
    assert_eq!(
        parse_french_date("il y a 3 heures", Some(now)),
        Some(now - 3 * 3_600)
    );
    assert_eq!(
        parse_french_date("il y a 15 min", Some(now)),
        Some(now - 15 * 60)
    );
    assert_eq!(
        parse_french_date("il y a une heure", Some(now)),
        Some(now - 3_600)
    );
    assert_eq!(
        parse_french_date("il y a 2 semaines", Some(now)),
        Some(now - 14 * 86_400)
    );
    assert_eq!(
        parse_french_date("il y a 1 an", Some(now)),
        Some(now - 365 * 86_400)
    );
    assert_eq!(
        parse_french_date("2 days ago", Some(now)),
        Some(now - 2 * 86_400)
    );
    assert_eq!(
        parse_french_date("a day ago", Some(now)),
        Some(now - 86_400)
    );
}

#[test]
fn parse_chapters_and_volumes_disambiguates_correctly() {
    assert_eq!(parse_volume_number("Tome 3 - Chapitre 12.5"), Some(3.0));
    assert_eq!(parse_chapter_number("Tome 3 - Chapitre 12.5"), Some(12.5));

    assert_eq!(parse_volume_number("Volume 12"), Some(12.0));
    assert_eq!(parse_chapter_number("Volume 12"), None);

    assert_eq!(parse_chapter_number("Chapitre 10,5 - L'éveil"), Some(10.5));
    assert_eq!(parse_chapter_number("Prologue"), Some(0.0));
    assert_eq!(parse_chapter_number("One Piece #1124"), Some(1124.0));
    assert_eq!(parse_chapter_number("Archer ch. 4"), Some(4.0));
}

#[test]
fn sort_chapters_descending_order() {
    let mut chapters = vec![
        Chapter {
            key: "1".into(),
            chapter_number: Some(1.0),
            ..Default::default()
        },
        Chapter {
            key: "none".into(),
            chapter_number: None,
            ..Default::default()
        },
        Chapter {
            key: "12.5".into(),
            chapter_number: Some(12.5),
            ..Default::default()
        },
        Chapter {
            key: "12-v2".into(),
            chapter_number: Some(12.0),
            volume_number: Some(2.0),
            ..Default::default()
        },
        Chapter {
            key: "12-v1".into(),
            chapter_number: Some(12.0),
            volume_number: Some(1.0),
            ..Default::default()
        },
    ];
    sort_chapters_desc(&mut chapters);
    let keys: Vec<&str> = chapters.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, vec!["12.5", "12-v2", "12-v1", "1", "none"]);
}
