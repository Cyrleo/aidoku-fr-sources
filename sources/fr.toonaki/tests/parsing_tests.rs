use aidoku::{DeepLinkResult, FilterValue, Manga, MangaStatus, Viewer};
use fr_toonaki::parser::{
    apply_jsonld_details, build_card_manga, build_chapter, build_listing_url, build_search_url,
    extract_chapter_key, extract_reader_pages, extract_series_slug, finalize_chapters,
    parse_deep_link,
};

#[test]
fn toonaki_routing_and_slug_validation() {
    assert_eq!(
        build_search_url(Some("damn reincarnation"), &[]),
        "https://toonaki.com/fr/search?q=damn%20reincarnation"
    );
    assert_eq!(
        build_search_url(
            None,
            &[FilterValue::Select {
                id: "genre".into(),
                value: "action".into(),
            }]
        ),
        "https://toonaki.com/fr/genre/action"
    );
    assert_eq!(
        build_listing_url("updates"),
        "https://toonaki.com/fr/updates"
    );

    assert_eq!(
        extract_series_slug("/fr/damn-reincarnation-8810"),
        Some("damn-reincarnation-8810".into())
    );
    assert_eq!(extract_series_slug("/fr/damn-reincarnation-8810/88"), None);
    assert_eq!(extract_series_slug("/fr/blog/nouveautes"), None);
    assert_eq!(extract_series_slug("/fr/genre/action"), None);

    assert_eq!(
        extract_chapter_key("https://toonaki.com/fr/damn-reincarnation-8810/88"),
        Some("damn-reincarnation-8810/88".into())
    );
    assert_eq!(
        extract_chapter_key("/fr/damn-reincarnation-8810/not-a-number"),
        None
    );

    let card = build_card_manga(
        "/fr/swordmaster-s-youngest-son-4464",
        "Swordmaster&#x27;s Youngest Son",
        Some("https://cdn.toonaki.com/webtoons/sword/cover_1.jpg".into()),
    )
    .expect("valid card");
    assert_eq!(card.title, "Swordmaster's Youngest Son");
    assert_eq!(card.key, "swordmaster-s-youngest-son-4464");
}

#[test]
fn toonaki_jsonld_details_and_chapters() {
    let jsonld = r#"{
        "@context":"https://schema.org",
        "@type":"CreativeWorkSeries",
        "name":"Damn Reincarnation",
        "alternateName":["Bireomeogeul Hwansaeng","Fichue Réincarnation"],
        "description":"Hamel était un guerrier.",
        "url":"https://toonaki.com/fr/damn-reincarnation-8810",
        "image":"https://cdn.toonaki.com/webtoons/damn-reincarnation-8810/cover_1790499998810.jpg",
        "genre":["Action","Fantaisie","Drame"]
    }"#;

    let mut manga = Manga {
        key: "damn-reincarnation-8810".into(),
        ..Default::default()
    };
    apply_jsonld_details(
        &mut manga,
        &[jsonld.to_string()],
        None,
        Some("En cours"),
    );
    assert_eq!(manga.title, "Damn Reincarnation");
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    assert_eq!(
        manga.tags,
        Some(vec!["Action".into(), "Fantaisie".into(), "Drame".into()])
    );
    assert!(
        manga
            .description
            .as_deref()
            .unwrap()
            .contains("Titres alternatifs: Bireomeogeul Hwansaeng, Fichue Réincarnation")
    );

    let now = 1_796_992_800;
    let chapters = finalize_chapters(vec![
        build_chapter("/fr/damn-reincarnation-8810/88", "Ch. 88", Some("il y a 1 jour"), now)
            .unwrap(),
        build_chapter("/fr/damn-reincarnation-8810/88", "Commencer Ch. 88", None, now).unwrap(),
        build_chapter("/fr/damn-reincarnation-8810/89", "Ch. 89", Some("aujourd'hui"), now)
            .unwrap(),
    ]);
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].chapter_number, Some(89.0));
    assert_eq!(chapters[1].chapter_number, Some(88.0));
}

#[test]
fn toonaki_reader_locked_shell_and_image_filtering() {
    let locked_html = r#"<main><script>self.__next_f.push([1,"54:\"ReaderLockedShell\""]);</script><p>Crée ton compte gratuit pour lire</p></main>"#;
    let err = extract_reader_pages(
        locked_html,
        &[
            "https://toonaki.com/Logo-192px.png".into(),
            "https://cdn.toonaki.com/users/abc/avatar_123.png".into(),
            "https://cdn.toonaki.com/users/abc/banner_123.jpg".into(),
        ],
    )
    .expect_err("locked chapter must return login prompt");
    assert!(err.contains("WebView"));

    let unlocked = extract_reader_pages(
        "<html></html>",
        &[
            "https://cdn.toonaki.com/users/abc/avatar_123.png".into(),
            "https://cdn.toonaki.com/webtoons/damn/cover_123.jpg".into(),
            "https://cdn.toonaki.com/chapters/damn/88/001.webp".into(),
            "https://cdn.toonaki.com/chapters/damn/88/002.webp".into(),
        ],
    )
    .expect("unlocked chapter");
    assert_eq!(
        unlocked,
        vec![
            "https://cdn.toonaki.com/chapters/damn/88/001.webp",
            "https://cdn.toonaki.com/chapters/damn/88/002.webp",
        ]
    );

    assert_eq!(
        parse_deep_link("https://toonaki.com/fr/damn-reincarnation-8810"),
        Some(DeepLinkResult::Manga {
            key: "damn-reincarnation-8810".into()
        })
    );
    assert_eq!(
        parse_deep_link("https://toonaki.com/fr/damn-reincarnation-8810/88"),
        None
    );
}
