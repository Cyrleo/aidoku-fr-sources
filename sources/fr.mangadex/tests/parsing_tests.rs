use common::themes::mangadex::{build_chapters_url, build_search_url};

#[test]
fn mangadex_fr_urls_filter_french() {
    let search_url = build_search_url("fr", 1, None, Some("Latest"));
    assert!(search_url.contains("availableTranslatedLanguage%5B%5D=fr"));
    assert!(search_url.contains("order%5BlatestUploadedChapter%5D=desc"));

    let chapters_url = build_chapters_url("manga-1", "fr", 0);
    assert!(chapters_url.contains("translatedLanguage%5B%5D=fr"));
}
