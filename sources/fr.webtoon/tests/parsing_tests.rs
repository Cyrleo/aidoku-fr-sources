use aidoku::{ContentRating, DeepLinkResult, FilterValue, MangaStatus, Viewer};
use fr_webtoon::parser::{
    apply_details, build_card_manga, build_episodes_api_url, build_genres_url, build_search_url,
    clean_author_area, extract_genre_and_sort, extract_title_no, normalize_reader_images,
    parse_deep_link, parse_episodes_json,
};

#[test]
fn webtoon_urls_filters_and_cards() {
    let (sort, genre) = extract_genre_and_sort(&[
        FilterValue::Sort {
            id: "sort".into(),
            index: 1,
            ascending: false,
        },
        FilterValue::Select {
            id: "genre".into(),
            value: "ROMANCE".into(),
        },
    ]);
    assert_eq!(sort, "LIKEIT");
    assert_eq!(genre.as_deref(), Some("ROMANCE"));
    assert_eq!(
        build_genres_url(sort),
        "https://www.webtoons.com/fr/genres?sortOrder=LIKEIT"
    );
    assert_eq!(
        build_search_url("lore olympus", 2),
        "https://www.webtoons.com/fr/search/originals?keyword=lore%20olympus&page=2"
    );
    assert_eq!(
        build_episodes_api_url("11454"),
        "https://m.webtoons.com/api/v1/webtoon/11454/episodes?pageSize=99999"
    );

    let card = build_card_manga(
        "https://www.webtoons.com/fr/romance/the-young-lady-wants-to-have-her-bodyguard/list?title_no=11454",
        "La Demoiselle veut croquer son garde du corps !",
        Some("/20261006_106/1791248389594KpxFF_JPEG/1Thumb_Poster.jpg".into()),
    )
    .expect("valid card");
    assert_eq!(
        card.key,
        "/fr/romance/the-young-lady-wants-to-have-her-bodyguard/list?title_no=11454"
    );
    assert_eq!(
        card.cover.as_deref(),
        Some("https://webtoon-phinf.pstatic.net/20261006_106/1791248389594KpxFF_JPEG/1Thumb_Poster.jpg")
    );
    assert_eq!(extract_title_no(&card.key).as_deref(), Some("11454"));
}

#[test]
fn webtoon_details_episodes_json_and_reader_images() {
    assert_eq!(
        clean_author_area("Keumbumbi , Luk , Seupjaji ... Info Auteur"),
        vec!["Keumbumbi", "Luk", "Seupjaji"]
    );

    let mut manga = build_card_manga(
        "https://www.webtoons.com/fr/romance/test/list?title_no=11454",
        "Test",
        None,
    )
    .unwrap();
    apply_details(
        &mut manga,
        Some("La Demoiselle veut croquer son garde du corps !"),
        None,
        Some("Keumbumbi, Luk Info Auteur"),
        Some("**Contenu mature** Yehui est née au sein d'un conglomérat."),
        vec!["Romance".into()],
        Some("TOUS LES LUNDIS"),
    );
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.content_rating, ContentRating::Suggestive);
    assert_eq!(manga.viewer, Viewer::Webtoon);
    assert_eq!(manga.authors, Some(vec!["Keumbumbi".into(), "Luk".into()]));

    let episodes_json = r#"{"result":{"episodeList":[{"episodeNo":1,"thumbnail":"/20261102_178/thumb.jpeg","episodeTitle":"Ep. 0","viewerLink":"/fr/romance/test/ep-0/viewer?title_no=11454&episode_no=1","exposureDateMillis":1796223645000},{"episodeNo":2,"thumbnail":"/20261109/thumb2.jpeg","episodeTitle":"Ep. 1","viewerLink":"/fr/romance/test/ep-1/viewer?title_no=11454&episode_no=2","exposureDateMillis":1796828445000}]},"success":true}"#;
    let chapters = parse_episodes_json(episodes_json).expect("episodes json");
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].chapter_number, Some(2.0));
    assert_eq!(chapters[0].date_uploaded, Some(1_796_828_445));
    assert_eq!(chapters[1].title.as_deref(), Some("Ep. 0"));

    let imgs = normalize_reader_images(&[
        "https://webtoon-phinf.pstatic.net/static/bg_transparency.png".into(),
        "https://webtoon-phinf.pstatic.net/20261102_69/0001.jpg?type=q90".into(),
    ]);
    assert_eq!(
        imgs,
        vec!["https://webtoon-phinf.pstatic.net/20261102_69/0001.jpg?type=q90"]
    );

    assert_eq!(
        parse_deep_link("https://m.webtoons.com/fr/romance/test/list?title_no=11454"),
        Some(DeepLinkResult::Manga {
            key: "/fr/romance/test/list?title_no=11454".into()
        })
    );
}
