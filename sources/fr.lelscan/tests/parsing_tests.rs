use aidoku::{ContentRating, DeepLinkResult, FilterValue, MangaStatus, Viewer};
use fr_lelscan::parser::{
    apply_details, build_card_manga, build_catalog_url, build_chapter, build_listing_url,
    clean_series_title, collect_search_params, finalize_chapters, normalize_page_urls,
    parse_deep_link,
};

#[test]
fn lelscan_filter_and_listing_urls() {
    let filters = vec![
        FilterValue::Select {
            id: "type".into(),
            value: "manga".into(),
        },
        FilterValue::Select {
            id: "status".into(),
            value: "termin".into(),
        },
        FilterValue::MultiSelect {
            id: "genre".into(),
            included: vec!["action".into(), "science-fiction".into()],
            excluded: vec![],
        },
    ];
    let params = collect_search_params(&filters);
    let url = build_catalog_url(Some("maria"), 2, &params);
    assert_eq!(
        url,
        "https://www.lelscanfr.com/manga?title=maria&type=manga&status=termin&genre%5B%5D=action&genre%5B%5D=science-fiction&page=2"
    );

    assert_eq!(build_listing_url("latest", 1), "https://www.lelscanfr.com/");
    assert_eq!(
        build_listing_url("latest", 2),
        "https://www.lelscanfr.com/?page=2"
    );
    assert_eq!(
        build_listing_url("popular", 1),
        "https://www.lelscanfr.com/manga"
    );
}

#[test]
fn lelscan_cards_random_skip_and_title_bracket_cleaning() {
    assert_eq!(
        build_card_manga(
            "https://www.lelscanfr.com/manga/random",
            "Random",
            None
        ),
        None
    );

    assert_eq!(clean_series_title("Maria No Danzai [Manga]"), "Maria No Danzai");
    assert_eq!(clean_series_title("Solo Leveling [Manhwa]"), "Solo Leveling");

    let mut manga = build_card_manga(
        "https://www.lelscanfr.com/manga/maria-no-danzai",
        "Maria No Danzai",
        Some("https://www.lelscanfr.com/storage/covers/6886be30dad35.webp".into()),
    )
    .expect("valid card");
    assert_eq!(manga.key, "maria-no-danzai");

    let infos = vec![
        ("Statut".into(), "En cours".into()),
        ("Type".into(), "Manga".into()),
        ("Auteur".into(), "Kazuki".into()),
        ("Artiste".into(), "Kamejima Junto".into()),
    ];
    apply_details(
        &mut manga,
        Some("Maria No Danzai [Manga]"),
        None,
        &infos,
        Some("La famille Nagare est une famille &agrave; trois."),
        Some("Seibo no Danzai"),
        vec!["Drame".into(), "Thriller".into()],
    );
    assert_eq!(manga.title, "Maria No Danzai");
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.viewer, Viewer::RightToLeft);
    assert_eq!(manga.content_rating, ContentRating::Safe);
    assert_eq!(manga.authors, Some(vec!["Kazuki".into()]));
    assert_eq!(manga.artists, Some(vec!["Kamejima Junto".into()]));
    assert!(
        manga
            .description
            .as_deref()
            .unwrap()
            .contains("Titre alternatif: Seibo no Danzai")
    );
}

#[test]
fn lelscan_chapters_eager_plus_lazyload_pages_and_deeplinks() {
    let now = 1_796_992_800;
    let mut chapters = vec![
        build_chapter(
            "https://www.lelscanfr.com/manga/maria-no-danzai/1",
            "Chapitre 1",
            Some("il y a 1 an"),
            now,
        )
        .unwrap(),
        build_chapter(
            "https://www.lelscanfr.com/manga/maria-no-danzai/32",
            "Chapitre 32",
            Some("il y a 2 jours"),
            now,
        )
        .unwrap(),
    ];
    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].key, "maria-no-danzai/32");
    assert_eq!(chapters[0].chapter_number, Some(32.0));
    assert_eq!(chapters[0].date_uploaded, Some(now - 2 * 86_400));
    assert_eq!(chapters[1].date_uploaded, Some(now - 365 * 86_400));

    // Page 1 uses eager `src`, pages 2+ use lazy `data-src`
    let pages = normalize_page_urls(&[
        Some("https://www.lelscanfr.com/storage/content/maria-no-danzai/1/68874d1a71416.webp".into()),
        Some("https://www.lelscanfr.com/storage/content/maria-no-danzai/1/68874d1b5f9c4.webp".into()),
        Some("data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==".into()),
    ]);
    assert_eq!(pages.len(), 2);
    assert!(pages[0].ends_with("68874d1a71416.webp"));
    assert!(pages[1].ends_with("68874d1b5f9c4.webp"));

    assert_eq!(
        parse_deep_link("https://www.lelscanfr.com/manga/maria-no-danzai"),
        Some(DeepLinkResult::Manga {
            key: "maria-no-danzai".into()
        })
    );
    assert_eq!(
        parse_deep_link("https://www.lelscanfr.com/manga/random"),
        None
    );
}
