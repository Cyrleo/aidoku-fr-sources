use fr_astralmanga::parser::{
    build_catalog_url, extract_chapter_key, extract_manga_id, parse_deep_link,
};

#[test]
fn astralmanga_urls_and_extractors() {
    assert_eq!(
        build_catalog_url(None, 1),
        "https://astral-manga.fr/catalog"
    );
    assert_eq!(
        build_catalog_url(Some("castle"), 2),
        "https://astral-manga.fr/catalog?q=castle&page=2"
    );

    assert_eq!(
        extract_manga_id("/manga/0b319d54-410f-4bff-8d81-fb66a7ae1a63").as_deref(),
        Some("0b319d54-410f-4bff-8d81-fb66a7ae1a63")
    );
    assert!(
        extract_manga_id("/manga/0b319d54-410f-4bff-8d81-fb66a7ae1a63/chapter/0535dc29-c199-4ec1-ad93-5a6f5df2e669")
            .is_none()
    );
    assert_eq!(
        extract_chapter_key("/manga/0b319d54-410f-4bff-8d81-fb66a7ae1a63/chapter/0535dc29-c199-4ec1-ad93-5a6f5df2e669")
            .as_deref(),
        Some("0b319d54-410f-4bff-8d81-fb66a7ae1a63/chapter/0535dc29-c199-4ec1-ad93-5a6f5df2e669")
    );
    assert!(
        parse_deep_link("https://astral-manga.fr/manga/0b319d54-410f-4bff-8d81-fb66a7ae1a63")
            .is_some()
    );
}
