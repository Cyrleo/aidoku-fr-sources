use aidoku::{DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer};
use fr_phenixscans::parser::{
    build_search_url, parse_chapter_pages_json, parse_deep_link, parse_details_and_chapters_json,
    parse_latest_json, parse_search_json, parse_top_json, resolve_endpoints,
};

#[test]
fn phenixscans_endpoints_and_search_urls() {
    let default_cfg = resolve_endpoints(None, Some("   "));
    assert_eq!(default_cfg.base_url, "https://phenix-scans.co");
    assert_eq!(default_cfg.api_base_url, "https://api.phenix-scans.co/api");
    assert_eq!(default_cfg.media_base_url, "https://api.phenix-scans.co");

    let custom_cfg = resolve_endpoints(
        Some("https://phenix.example.org/"),
        Some("https://api.phenix.example.org/api/"),
    );
    assert_eq!(custom_cfg.base_url, "https://phenix.example.org");
    assert_eq!(custom_cfg.media_base_url, "https://api.phenix.example.org");

    let q_url = build_search_url(&custom_cfg, Some("solo"), 1, &[]);
    assert_eq!(
        q_url,
        "https://api.phenix.example.org/api/front/manga/search?query=solo"
    );

    let f_url = build_search_url(
        &custom_cfg,
        None,
        2,
        &[
            FilterValue::Sort {
                id: "sort".into(),
                index: 1,
                ascending: false,
            },
            FilterValue::Select {
                id: "status".into(),
                value: "Ongoing".into(),
            },
        ],
    );
    assert!(f_url.contains("sort=popular"));
    assert!(f_url.contains("status=Ongoing"));
    assert!(f_url.contains("page=2"));
}

#[test]
fn phenixscans_dto_parsing_and_paid_chapter_filtering() {
    let cfg = resolve_endpoints(None, None);

    let top_raw = r#"{"top":[{"title":"Nano Machine","coverImage":"uploads/nano.webp","slug":"nano-machine"}]}"#;
    let top = parse_top_json(top_raw, &cfg).expect("top json");
    assert_eq!(top.entries.len(), 1);
    assert_eq!(
        top.entries[0].cover.as_deref(),
        Some("https://api.phenix-scans.co/uploads/nano.webp")
    );

    let latest_raw = r#"{"pagination":{"currentPage":1,"totalPages":3},"latest":[{"title":"Pick Me Up","coverImage":"uploads/pmu.webp","slug":"pick-me-up"}]}"#;
    let latest = parse_latest_json(latest_raw, &cfg).expect("latest json");
    assert!(latest.has_next_page);
    assert_eq!(latest.entries[0].key, "pick-me-up");

    let search_raw = r#"{"mangas":[{"title":"Lookism","coverImage":"uploads/lookism.webp","slug":"lookism"}],"pagination":{"page":2,"totalPages":2}}"#;
    let search = parse_search_json(search_raw, &cfg).expect("search json");
    assert!(!search.has_next_page);

    let detail_raw = r#"{
        "manga":{"title":"Nano Machine","coverImage":"uploads/nano.webp","slug":"nano-machine","synopsis":"Arts martiaux.","status":"Ongoing","type":"Manhwa"},
        "chapters":[
            {"number":12,"createdAt":"2026-11-20T10:00:00.000Z","price":0},
            {"number":"12.5","createdAt":"2026-11-21T10:00:00.000Z","price":0},
            {"number":13,"createdAt":"2026-11-22T10:00:00.000Z","price":50}
        ]
    }"#;
    let manga = parse_details_and_chapters_json(
        detail_raw,
        &cfg,
        Manga {
            key: "nano-machine".into(),
            ..Default::default()
        },
        true,
        true,
    )
    .expect("detail json");
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    let chapters = manga.chapters.unwrap();
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].chapter_number, Some(12.5));
    assert_eq!(chapters[1].chapter_number, Some(12.0));
    assert!(chapters[0].date_uploaded.is_some());

    let pages_raw = r#"{"chapter":{"images":["uploads/ch12/01.webp","https://cdn.example.com/02.webp"]}}"#;
    let pages = parse_chapter_pages_json(pages_raw, &cfg).expect("pages json");
    assert_eq!(
        pages,
        vec![
            "https://api.phenix-scans.co/uploads/ch12/01.webp",
            "https://cdn.example.com/02.webp",
        ]
    );

    assert_eq!(
        parse_deep_link("https://phenix-scans.co/manga/nano-machine"),
        Some(DeepLinkResult::Manga {
            key: "nano-machine".into()
        })
    );
}
