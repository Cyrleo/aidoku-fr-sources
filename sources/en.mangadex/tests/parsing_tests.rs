use common::themes::mangadex::{
    build_search_url, extract_page_urls, map_chapters, map_manga_list, parse_deep_link,
    AtHomeResponse, ChapterFeedResponse, MangaListResponse,
};

#[test]
fn mangadex_en_urls_and_parsing() {
    let url = build_search_url("en", 2, Some("One Piece"), Some("Popular"));
    assert!(url.contains("availableTranslatedLanguage%5B%5D=en"));
    assert!(url.contains("offset=24"));
    assert!(url.contains("title=One+Piece") || url.contains("title=One%20Piece"));

    let list_json = r#"{
        "data": [{
            "id": "dc07afaa-643a-4bf4-a9d0-b21ecc101736",
            "attributes": {
                "title": {"en": "I Met the Male Lead in Prison"},
                "description": {"en": "Desc"},
                "status": "ongoing",
                "contentRating": "safe",
                "tags": []
            },
            "relationships": [
                {"type": "author", "attributes": {"name": "Author A"}},
                {"type": "cover_art", "attributes": {"fileName": "cover.jpg"}}
            ]
        }],
        "limit": 24,
        "offset": 0,
        "total": 30
    }"#;
    let parsed: MangaListResponse = serde_json::from_str(list_json).unwrap();
    let res = map_manga_list(parsed, "en");
    assert!(res.has_next_page);
    assert_eq!(res.entries.len(), 1);
    assert_eq!(res.entries[0].title, "I Met the Male Lead in Prison");

    let feed_json = r#"{
        "data": [
            {
                "id": "ch-valid",
                "attributes": {"volume": "1", "chapter": "14", "title": "Ch 14", "externalUrl": null, "isUnavailable": false, "pages": 16},
                "relationships": [{"type": "scanlation_group", "attributes": {"name": "Group"}}]
            },
            {
                "id": "ch-ext",
                "attributes": {"volume": "1", "chapter": "15", "title": "External", "externalUrl": "https://mangaplus.shueisha.co.jp", "isUnavailable": false, "pages": 0},
                "relationships": []
            }
        ],
        "total": 2
    }"#;
    let feed: ChapterFeedResponse = serde_json::from_str(feed_json).unwrap();
    let chapters = map_chapters(feed.data, "en");
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].key, "ch-valid");
    assert_eq!(chapters[0].chapter_number, Some(14.0));

    let at_home_json = r#"{"baseUrl":"https://cdn.example.org","chapter":{"hash":"abc","data":["1.png","2.png"]}}"#;
    let at_home: AtHomeResponse = serde_json::from_str(at_home_json).unwrap();
    let pages = extract_page_urls(at_home);
    assert_eq!(pages.len(), 2);

    assert!(parse_deep_link("https://mangadex.org/title/dc07afaa-643a-4bf4-a9d0-b21ecc101736/test").is_some());
}
