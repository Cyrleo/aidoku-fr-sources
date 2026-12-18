use en_weebcentral::parser::{
    build_chapters_url, build_images_url, build_search_url, build_series_url, extract_chapter_id,
    extract_series_id, parse_deep_link,
};

#[test]
fn weebcentral_urls_and_extractors() {
    let url = build_search_url(Some("One Piece"), 2, Some("Latest"));
    assert!(url.contains("offset=32"));
    assert!(url.contains("sort=Latest"));
    assert!(url.contains("text=One"));

    assert_eq!(
        build_series_url("01J76XY7E9FNDZ1DBBM6PBJPFK"),
        "https://weebcentral.com/series/01J76XY7E9FNDZ1DBBM6PBJPFK"
    );
    assert_eq!(
        build_chapters_url("01J76XY7E9FNDZ1DBBM6PBJPFK"),
        "https://weebcentral.com/series/01J76XY7E9FNDZ1DBBM6PBJPFK/full-chapter-list"
    );
    assert!(build_images_url("01M90J88AA6N6JJXB1K4ZKJSP8").contains("/images?is_prev=False"));

    assert_eq!(
        extract_series_id("https://weebcentral.com/series/01J76XY7E9FNDZ1DBBM6PBJPFK/One-Piece")
            .as_deref(),
        Some("01J76XY7E9FNDZ1DBBM6PBJPFK")
    );
    assert_eq!(
        extract_chapter_id("/chapters/01M90J88AA6N6JJXB1K4ZKJSP8").as_deref(),
        Some("01M90J88AA6N6JJXB1K4ZKJSP8")
    );
    assert!(
        parse_deep_link("https://weebcentral.com/series/01J76XY7E9FNDZ1DBBM6PBJPFK/One-Piece")
            .is_some()
    );
}
