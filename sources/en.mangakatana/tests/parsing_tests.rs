use en_mangakatana::parser::{
    build_search_url, extract_chapter_image_urls_js, extract_chapter_key, extract_manga_slug,
    parse_deep_link,
};

#[test]
fn mangakatana_urls_and_js_parsing() {
    assert_eq!(
        build_search_url(Some("One Piece"), 1, None),
        "https://mangakatana.com/?search=One%20Piece&search_by=book_name"
    );
    assert_eq!(
        build_search_url(None, 2, Some("Directory")),
        "https://mangakatana.com/manga/page/2"
    );

    assert_eq!(
        extract_manga_slug("https://mangakatana.com/manga/one-piece.49").as_deref(),
        Some("one-piece.49")
    );
    assert_eq!(
        extract_chapter_key("https://mangakatana.com/manga/one-piece.49/c1134").as_deref(),
        Some("one-piece.49/c1134")
    );

    let js = r#"<script>var thzq=['https://i1.mangakatana.com/0.jpg','https://i1.mangakatana.com/1.jpg',];</script>"#;
    let pages = extract_chapter_image_urls_js(js);
    assert_eq!(pages.len(), 2);

    assert!(parse_deep_link("https://mangakatana.com/manga/one-piece.49").is_some());
}
