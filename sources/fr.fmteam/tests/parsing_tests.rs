use common::themes::pizzareader::{
    ComicDetailResponse, ComicsListResponse, ReadChapterResponse, build_read_url,
    extract_page_urls, filter_and_paginate_comics, map_chapters, parse_deep_link,
};

const BASE: &str = "https://fmteam.fr";

#[test]
fn fmteam_pizzareader_json_parsing() {
    let comics_json = r#"{"comics":[{
        "title":"Batuque",
        "slug":"batuque",
        "thumbnail":"https://fmteam.fr/storage/comics/batuque.jpg",
        "description":"Histoire de capoeira",
        "author":"Toshio Sako",
        "status":"En cours",
        "adult":0,
        "genres":[{"name":"Action"}]
    }]}"#;
    let list: ComicsListResponse = serde_json::from_str(comics_json).unwrap();
    let page = filter_and_paginate_comics(&list.comics, BASE, Some("bat"), 1, 24);
    assert_eq!(page.entries.len(), 1);
    assert_eq!(page.entries[0].key, "batuque");

    let detail_json = r#"{"comic":{
        "title":"Batuque",
        "slug":"batuque",
        "chapters":[{
            "title":"La vraie liberté",
            "chapter":157,
            "subchapter":null,
            "volume":null,
            "language":"fr",
            "url":"/read/batuque/fr/ch/157",
            "teams":[{"name":"FMTEAM"},null]
        }]
    }}"#;
    let detail: ComicDetailResponse = serde_json::from_str(detail_json).unwrap();
    let chapters = map_chapters(detail.comic.chapters, BASE);
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].chapter_number, Some(157.0));
    assert_eq!(
        build_read_url(BASE, &chapters[0].key),
        "https://fmteam.fr/api/read/batuque/fr/ch/157"
    );

    let read_json = r#"{"chapter":{"pages":["https://fmteam.fr/storage/01.png"]}}"#;
    let read: ReadChapterResponse = serde_json::from_str(read_json).unwrap();
    assert_eq!(extract_page_urls(read).len(), 1);

    assert!(parse_deep_link("https://fmteam.fr/comics/batuque", BASE).is_some());
}
