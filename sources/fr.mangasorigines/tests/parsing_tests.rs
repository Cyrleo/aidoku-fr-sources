use aidoku::{ContentRating, DeepLinkResult, FilterValue, MangaStatus, Viewer};
use common::cloudflare::{HttpFailure, classify_response, failure_to_aidoku_error};
use common::themes::origines::parse_catalogue_response;
use fr_mangasorigines::parser::{
    SITE_NAME, apply_details, build_card_manga, build_chapter, build_listing_form,
    build_search_form, collect_search_state, finalize_chapters, parse_deep_link,
};

#[test]
fn mangasorigines_ajax_form_and_json_parsing() {
    let filters = vec![
        FilterValue::Sort {
            id: "tri".into(),
            index: 1,
            ascending: false,
        },
        FilterValue::Select {
            id: "statut".into(),
            value: "en-cours".into(),
        },
        FilterValue::MultiSelect {
            id: "origine".into(),
            included: vec!["manhwa".into()],
            excluded: vec![],
        },
        FilterValue::MultiSelect {
            id: "genres".into(),
            included: vec!["action".into(), "isekai".into()],
            excluded: vec![],
        },
    ];
    let state = collect_search_state(Some("solo"), &filters);
    let form = build_search_form(2, &state);
    assert!(form.contains("action=madara_child_catalogue"));
    assert!(form.contains("s=solo"));
    assert!(form.contains("tri=populaire"));
    assert!(form.contains("statut=en-cours"));
    assert!(form.contains("origine=manhwa"));
    assert!(form.contains("genres=action%2Cisekai"));
    assert!(form.contains("page=2"));

    let listing_form = build_listing_form("populaire", 1);
    assert!(listing_form.contains("tri=populaire"));

    let ajax_json = r#"{"success":true,"data":{"html":"<a class=\"ori-card\" href=\"https://mangas-origines.fr/oeuvre/solo-leveling/\"><span class=\"ori-card-title\">Solo Leveling</span></a>","more":false}}"#;
    let parsed = parse_catalogue_response(ajax_json).expect("valid ajax json");
    assert!(!parsed.more);
    assert!(parsed.html.contains("Solo Leveling"));

    let card = build_card_manga(
        "https://mangas-origines.fr/oeuvre/solo-leveling/",
        "Solo Leveling",
        Some("https://mangas-origines.fr/wp-content/uploads/solo.webp".into()),
    )
    .expect("valid card");
    assert_eq!(card.key, "solo-leveling");
}

#[test]
fn mangasorigines_details_yearless_chapters_and_legacy_deeplinks() {
    let mut manga = build_card_manga("/catalogues/solo-leveling/", "Temp", None).unwrap();
    let infos = vec![
        ("Auteur".into(), "Chugong".into()),
        ("Dessin".into(), "DUBU".into()),
        ("Statut".into(), "Terminé".into()),
        ("Type".into(), "Manhwa".into()),
        ("Nom alternatif".into(), "Na Honjaman Level Up".into()),
    ];
    apply_details(
        &mut manga,
        Some("Solo Leveling"),
        Some("/wp-content/uploads/cover.jpg"),
        &infos,
        &["Un chasseur de rang E devient le plus fort.".into()],
        vec!["Action".into(), "Fantasy".into()],
    );
    assert_eq!(manga.status, MangaStatus::Completed);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    assert_eq!(manga.content_rating, ContentRating::Safe);
    assert_eq!(manga.authors, Some(vec!["Chugong".into()]));
    assert_eq!(manga.artists, Some(vec!["DUBU".into()]));
    assert!(
        manga
            .description
            .as_deref()
            .unwrap()
            .contains("Nom alternatif: Na Honjaman Level Up")
    );

    let now_jan_10_2026 = 1_768_003_200; // 2026-01-10T00:00:00Z
    let mut chapters = vec![
        build_chapter(
            "https://mangas-origines.fr/oeuvre/solo-leveling/chapitre-199/",
            "Chapitre 199",
            Some("8 Août"),
            now_jan_10_2026,
        )
        .unwrap(),
        build_chapter(
            "https://mangas-origines.fr/oeuvre/solo-leveling/chapitre-200/",
            "Chapitre 200 - Épilogue",
            Some("8 Janvier"),
            now_jan_10_2026,
        )
        .unwrap(),
    ];
    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].key, "solo-leveling/chapitre-200");
    assert_eq!(chapters[0].chapter_number, Some(200.0));
    assert_eq!(chapters[0].title.as_deref(), Some("Épilogue"));
    // 8 Janvier 2026 > 8 Août 2025
    assert!(chapters[0].date_uploaded > chapters[1].date_uploaded);

    assert_eq!(
        parse_deep_link("https://mangas-origines.fr/catalogues/solo-leveling/"),
        Some(DeepLinkResult::Manga {
            key: "solo-leveling".into()
        })
    );
    assert_eq!(
        parse_deep_link("https://mangas-origines.fr/oeuvre/solo-leveling/"),
        Some(DeepLinkResult::Manga {
            key: "solo-leveling".into()
        })
    );
    assert_eq!(parse_deep_link("https://other.tld/oeuvre/test/"), None);
}

#[test]
fn mangasorigines_cloudflare_403_handling() {
    let failure = classify_response(403, Some("challenge"), Some("cloudflare"), None)
        .expect("cf challenge detected");
    assert_eq!(failure, HttpFailure::CloudflareChallenge);
    let err = format!("{:?}", failure_to_aidoku_error(failure, SITE_NAME));
    assert!(err.contains("Cloudflare"));
    assert!(err.contains("WebView"));
}
