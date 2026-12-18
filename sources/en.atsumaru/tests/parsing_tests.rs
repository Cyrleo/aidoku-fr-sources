use en_atsumaru::parser::{
    MangaPageResponse, ReadChapterResponse, SearchResponse, build_read_chapter_url,
    build_search_url, extract_page_urls, map_chapters, map_manga_detail, map_search_response,
    parse_deep_link,
};

#[test]
fn atsumaru_search_detail_and_pages_parsing() {
    let url = build_search_url(Some("Witch Hat"), 1, Some("Trending"));
    assert!(url.contains("sort_by=trending%3Adesc") || url.contains("sort_by=trending:desc"));

    let search_json = r#"{"found":42,"hits":[{"document":{
        "id":"2VgNt",
        "title":"Witch Hat Atelier",
        "poster":"posters/witch.jpg",
        "authors":["Kamome Shirahama"],
        "status":"Ongoing",
        "synopsis":"<p>Magic</p>",
        "tags":["Fantasy"],
        "isAdult":false
    }}]}"#;
    let search: SearchResponse = serde_json::from_str(search_json).unwrap();
    let res = map_search_response(search, 1);
    assert!(res.has_next_page);
    assert_eq!(res.entries[0].key, "2VgNt");
    assert_eq!(
        res.entries[0].cover.as_deref(),
        Some("https://atsu.moe/static/posters/witch.jpg")
    );

    let detail_json = r#"{"mangaPage":{
        "id":"2VgNt",
        "title":"Witch Hat Atelier",
        "authors":["Kamome Shirahama"],
        "chapters":[{"id":"0S_52R","title":"Chapter 0","number":0.0}]
    }}"#;
    let detail: MangaPageResponse = serde_json::from_str(detail_json).unwrap();
    assert_eq!(map_manga_detail(&detail.manga_page).title, "Witch Hat Atelier");
    let ch = map_chapters("2VgNt", detail.manga_page.chapters);
    assert_eq!(ch.len(), 1);
    assert_eq!(ch[0].chapter_number, Some(0.0));
    assert_eq!(
        build_read_chapter_url("2VgNt", "0S_52R"),
        "https://atsu.moe/api/read/chapter?mangaId=2VgNt&chapterId=0S_52R"
    );

    let read_json = r#"{"readChapter":{"pages":[{"image":"/static/pages/01.avif"}]}}"#;
    let read: ReadChapterResponse = serde_json::from_str(read_json).unwrap();
    assert_eq!(extract_page_urls(read).len(), 1);
    assert!(parse_deep_link("https://atsu.moe/manga/2VgNt").is_some());
}
