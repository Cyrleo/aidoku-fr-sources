use aidoku::{DeepLinkResult, FilterValue, MangaStatus, Viewer};
use fr_mangascantrad::parser::{
    apply_details, build_card_manga, build_catalog_url, build_chapter, build_listing_url,
    finalize_chapters, normalize_slug, parse_deep_link,
};

#[test]
fn mangascantrad_urls_and_slug_filtering() {
    assert_eq!(
        normalize_slug("https://manga-scantrad.com/manga/villain-to-kill/"),
        Some("villain-to-kill".into())
    );
    assert_eq!(
        normalize_slug("https://manga-scantrad.com/manga/feed/"),
        None
    );

    assert_eq!(
        build_listing_url("popular", 2),
        "https://manga-scantrad.com/manga/page/2/?m_orderby=views"
    );
    let filters = vec![FilterValue::Select {
        id: "genre".into(),
        value: "action".into(),
    }];
    assert_eq!(
        build_catalog_url(None, 1, &filters),
        "https://manga-scantrad.com/manga-genre/action/?m_orderby=latest"
    );
    assert_eq!(
        build_catalog_url(Some("solo leveling"), 1, &[]),
        "https://manga-scantrad.com/?s=solo%20leveling&post_type=wp-manga"
    );
}

#[test]
fn mangascantrad_details_chapters_and_deeplinks() {
    let mut manga = build_card_manga(
        "https://manga-scantrad.com/manga/villain-to-kill/",
        "Villain To Kill",
        Some("https://manga-scantrad.com/wp-content/uploads/cover.webp".into()),
    )
    .expect("card should parse");

    apply_details(
        &mut manga,
        Some("Villain To Kill"),
        None,
        &[
            ("Author(s)".into(), "Fupin".into()),
            ("Status".into(), "En cours".into()),
            ("Type".into(), "Webtoon".into()),
        ],
        Some("Cassien revient dans le corps d'un jeune garçon."),
        vec!["Action".into(), "Webtoons".into()],
    );
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    assert_eq!(manga.authors, Some(vec!["Fupin".into()]));

    let now_ts = 1_765_476_000;
    let c1 = build_chapter(
        "https://manga-scantrad.com/manga/villain-to-kill/chapitre-258/",
        "Chapitre 258",
        Some("10 Décembre 2026"),
        now_ts,
    )
    .expect("ch 258");
    let c2 = build_chapter(
        "https://manga-scantrad.com/manga/villain-to-kill/chapitre-259/",
        "Chapitre 259",
        Some("33 minutes ago"),
        now_ts,
    )
    .expect("ch 259");
    let mut chapters = vec![c1, c2];
    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].chapter_number, Some(259.0));
    assert_eq!(chapters[1].chapter_number, Some(258.0));

    assert_eq!(
        parse_deep_link("https://manga-scantrad.com/manga/villain-to-kill/"),
        Some(DeepLinkResult::Manga {
            key: "villain-to-kill".into()
        })
    );
}
