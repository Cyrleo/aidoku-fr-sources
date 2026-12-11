use aidoku::{ContentRating, DeepLinkResult, FilterValue, MangaStatus, Viewer};
use fr_sushiscan::parser::{
    apply_metadata_rows, build_card_manga, build_chapter, build_listing_url, build_search_url,
    collect_search_params, extract_page_urls, finalize_chapters, parse_deep_link,
};

#[test]
fn sushiscan_catalog_and_filter_urls() {
    let filters = vec![
        FilterValue::Sort {
            id: "order".into(),
            index: 1,
            ascending: false,
        },
        FilterValue::Select {
            id: "status".into(),
            value: "ongoing".into(),
        },
        FilterValue::Select {
            id: "type".into(),
            value: "manga".into(),
        },
        FilterValue::MultiSelect {
            id: "genre".into(),
            included: vec!["3".into(), "12".into()],
            excluded: vec![],
        },
    ];
    let params = collect_search_params(&filters);
    let url = build_search_url(Some("one piece"), 2, &params);
    assert!(url.starts_with("https://sushiscan.net/catalogue/?"));
    assert!(url.contains("page=2"));
    assert!(url.contains("title=one%20piece"));
    assert!(url.contains("order=update"));
    assert!(url.contains("status=ongoing"));
    assert!(url.contains("type=manga"));
    assert!(url.contains("genre%5B%5D=3"));
    assert!(url.contains("genre%5B%5D=12"));

    assert_eq!(
        build_listing_url("popular", 1),
        "https://sushiscan.net/catalogue/?page=1&order=popular"
    );
    assert_eq!(
        build_listing_url("latest", 3),
        "https://sushiscan.net/catalogue/?page=3&order=latest"
    );
}

#[test]
fn sushiscan_card_and_metadata_parsing() {
    let card = build_card_manga(
        "https://sushiscan.net/catalogue/one-piece/",
        " One Piece ",
        Some("https://sushiscan.net/wp-content/uploads/OnePieceCov.jpg".into()),
    )
    .expect("valid card");
    assert_eq!(card.key, "/catalogue/one-piece/");
    assert_eq!(card.title, "One Piece");
    assert_eq!(
        card.url.as_deref(),
        Some("https://sushiscan.net/catalogue/one-piece/")
    );

    let mut manga = card;
    let rows = vec![
        ("Statut".into(), "En Cours".into()),
        ("Type".into(), "Manhwa".into()),
        ("Auteur".into(), "Oda Eiichiro".into()),
        ("Dessinateur".into(), "-".into()),
    ];
    apply_metadata_rows(&mut manga, &rows, vec!["Action".into(), "Ecchi".into()]);
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    assert_eq!(manga.content_rating, ContentRating::Suggestive);
    assert_eq!(manga.authors, Some(vec!["Oda Eiichiro".into()]));
    assert_eq!(manga.artists, None);
    assert_eq!(
        manga.tags,
        Some(vec!["Action".into(), "Ecchi".into()])
    );
}

#[test]
fn sushiscan_chapters_volumes_and_dates() {
    let now = 1_796_992_800;
    let mut chapters = vec![
        build_chapter(
            "https://sushiscan.net/ellie-volume-11/",
            " Volume 11",
            Some("20 mai 2023"),
            now,
        )
        .unwrap(),
        build_chapter(
            "https://sushiscan.net/ellie-volume-12/",
            " Volume 12",
            Some("20 mai 2023"),
            now,
        )
        .unwrap(),
    ];
    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].key, "/ellie-volume-12/");
    assert_eq!(chapters[0].volume_number, Some(12.0));
    assert_eq!(chapters[0].chapter_number, None);
    assert_eq!(chapters[0].date_uploaded, Some(1_684_540_800));

    let ch = build_chapter(
        "https://sushiscan.net/one-piece-chapitre-1180/",
        "Chapitre 1180 - Le grand voyage",
        None,
        now,
    )
    .unwrap();
    assert_eq!(ch.chapter_number, Some(1180.0));
    assert_eq!(ch.title.as_deref(), Some("Le grand voyage"));
}

#[test]
fn sushiscan_ts_reader_and_fallback_pages() {
    let html = r#"
    <script>
    ts_reader.run({"post_id":33848,"sources":[{"source":"Empty","images":[]},{"source":"Server 1","images":["https:\/\/c1.sushiscan.net\/wp-content\/uploads32\/EllieTome12-001.jpg","https:\/\/c1.sushiscan.net\/wp-content\/uploads32\/EllieTome12-002.jpg"]}]});
    </script>
    "#;
    let urls = extract_page_urls(html, &[]);
    assert_eq!(
        urls,
        vec![
            "https://c1.sushiscan.net/wp-content/uploads32/EllieTome12-001.jpg",
            "https://c1.sushiscan.net/wp-content/uploads32/EllieTome12-002.jpg",
        ]
    );

    let fallback = extract_page_urls(
        "<html></html>",
        &["/wp-content/page1.webp".into(), "data:image/gif;base64,AAA".into()],
    );
    assert_eq!(fallback, vec!["https://sushiscan.net/wp-content/page1.webp"]);

    assert_eq!(
        parse_deep_link("https://sushiscan.net/catalogue/one-piece/"),
        Some(DeepLinkResult::Manga {
            key: "/catalogue/one-piece/".into()
        })
    );
    assert_eq!(parse_deep_link("https://sushiscan.net/"), None);
}
