use aidoku::{ContentRating, MangaStatus};
use common::cloudflare::{HttpFailure, classify_response, failure_to_aidoku_error};
use common::text::{
    decode_html_entities, extract_balanced_json, extract_slug, infer_content_rating, join_url,
    parse_french_status, strip_html_tags,
};
use common::themes::mangathemesia::MangaThemesiaCatalogParams;
use common::themes::{fuzzydoodle, mangathemesia, origines};

#[test]
fn cloudflare_classification_cases() {
    assert_eq!(classify_response(200, None, Some("cloudflare"), None), None);
    assert_eq!(
        classify_response(403, Some("challenge"), None, None),
        Some(HttpFailure::CloudflareChallenge)
    );
    assert_eq!(
        classify_response(
            503,
            None,
            Some("cloudflare"),
            Some("<html><title>Just a moment...</title></html>")
        ),
        Some(HttpFailure::CloudflareChallenge)
    );
    assert_eq!(
        classify_response(403, None, Some("nginx"), Some("Forbidden")),
        Some(HttpFailure::Forbidden)
    );
    assert_eq!(
        classify_response(429, None, None, None),
        Some(HttpFailure::RateLimited)
    );
    assert_eq!(
        classify_response(404, None, None, None),
        Some(HttpFailure::NotFound)
    );
    assert_eq!(
        classify_response(500, None, None, None),
        Some(HttpFailure::HttpStatus(500))
    );

    let err = format!("{:?}", failure_to_aidoku_error(HttpFailure::CloudflareChallenge, "SushiScan"));
    assert!(err.contains("Cloudflare"));
    assert!(err.contains("WebView"));
}

#[test]
fn text_entities_tags_urls_status_and_nsfw() {
    assert_eq!(
        decode_html_entities("L&#x27;attaque &amp; l&rsquo;&eacute;veil&#39;&nbsp;&laquo;ok&raquo;"),
        "L'attaque & l’&eacute;veil' «ok»"
    );
    assert_eq!(
        decode_html_entities("Caf&#233;"),
        "Café"
    );
    assert_eq!(
        strip_html_tags("<p>Bonjour  &amp; <strong>salut</strong>\n\t!</p>"),
        "Bonjour & salut !"
    );

    assert_eq!(
        join_url("https://sushiscan.net/catalogue", "//cdn.sushiscan.net/img.jpg"),
        "https://cdn.sushiscan.net/img.jpg"
    );
    assert_eq!(
        join_url("https://sushiscan.net/catalogue", "/wp-content/a.png"),
        "https://sushiscan.net/wp-content/a.png"
    );
    assert_eq!(
        join_url("https://sushiscan.net/catalogue/", "ellie"),
        "https://sushiscan.net/catalogue/ellie"
    );

    assert_eq!(
        extract_slug("https://mangas-origines.fr/oeuvre/solo-leveling/?style=list", &["oeuvre", "catalogues"]),
        "solo-leveling"
    );

    assert_eq!(parse_french_status("En cours"), MangaStatus::Ongoing);
    assert_eq!(parse_french_status("Terminé"), MangaStatus::Completed);
    assert_eq!(parse_french_status("En pause"), MangaStatus::Hiatus);
    assert_eq!(parse_french_status("Abandonné"), MangaStatus::Cancelled);
    assert_eq!(parse_french_status("???"), MangaStatus::Unknown);

    assert_eq!(
        infer_content_rating(&["Action".into(), "Hentai".into()]),
        ContentRating::NSFW
    );
    assert_eq!(
        infer_content_rating(&["Action".into(), "Ecchi".into()]),
        ContentRating::Suggestive
    );
    assert_eq!(
        infer_content_rating(&["Action".into(), "Aventure".into()]),
        ContentRating::Safe
    );
}

#[test]
fn extract_balanced_json_handles_braces_in_strings() {
    let html = r#"<script>ts_reader.run({"note":"foo {bar} \"baz\"","sources":[{"source":"s1","images":[]},{"source":"s2","images":["https:\/\/cdn.example.com\/1.webp","https://cdn.example.com/2.webp"]}]});</script>"#;
    let json = extract_balanced_json(html, "ts_reader.run(").expect("balanced json");
    assert!(json.starts_with('{') && json.ends_with('}'));

    let images = mangathemesia::extract_ts_reader_images(html);
    assert_eq!(
        images,
        vec![
            "https://cdn.example.com/1.webp".to_string(),
            "https://cdn.example.com/2.webp".to_string(),
        ]
    );
}

#[test]
fn theme_url_and_payload_helpers() {
    let genres = vec!["action".to_string()];
    let mt_url = mangathemesia::build_catalog_url(
        "https://sushiscan.net/",
        "catalogue",
        &MangaThemesiaCatalogParams {
            page: 2,
            query: Some("one piece"),
            order: Some("popular"),
            status: Some("ongoing"),
            manga_type: Some("manga"),
            genres: &genres,
        },
    );
    assert!(mt_url.starts_with("https://sushiscan.net/catalogue/?"));
    assert!(mt_url.contains("page=2"));
    assert!(mt_url.contains("title=one%20piece"));
    assert!(mt_url.contains("order=popular"));
    assert!(mt_url.contains("genre%5B%5D=action"));

    let ajax_json = r#"{"success":true,"data":{"html":"<a class=\"ori-card\" href=\"/oeuvre/test/\"><span class=\"ori-card-title\">Test</span></a>","more":true}}"#;
    let parsed = origines::parse_catalogue_response(ajax_json).expect("valid ajax json");
    assert!(parsed.more);
    assert!(parsed.html.contains("ori-card"));

    let form = origines::build_catalogue_form(&origines::OriginesCatalogueParams {
        page: 3,
        query: "solo",
        sort: "populaire",
        ..Default::default()
    });
    assert!(form.contains("action=madara_child_catalogue"));
    assert!(form.contains("s=solo"));
    assert!(form.contains("tri=populaire"));
    assert!(form.contains("page=3"));

    assert_eq!(
        origines::to_manga_slug("https://mangas-origines.fr/oeuvre/solo-leveling/", &["oeuvre", "catalogues"]),
        "solo-leveling"
    );
    assert_eq!(
        origines::to_chapter_slug("https://mangas-origines.fr/catalogues/solo-leveling/chapitre-12/", &["oeuvre", "catalogues"]),
        "solo-leveling/chapitre-12"
    );

    let fd_url = fuzzydoodle::build_search_url(
        "https://www.lelscanfr.com",
        2,
        Some("maria"),
        Some("manga"),
        Some("ongoing"),
        &["Drame".into()],
    );
    assert_eq!(
        fd_url,
        "https://www.lelscanfr.com/manga?title=maria&type=manga&status=ongoing&genre%5B%5D=Drame&page=2"
    );
    assert_eq!(
        fuzzydoodle::extract_manga_slug("https://www.lelscanfr.com/manga/random"),
        None
    );
    assert_eq!(
        fuzzydoodle::extract_manga_slug("https://www.lelscanfr.com/manga/maria-no-danzai"),
        Some("maria-no-danzai".into())
    );
    assert_eq!(
        fuzzydoodle::extract_chapter_key("https://www.lelscanfr.com/manga/maria-no-danzai/12"),
        Some("maria-no-danzai/12".into())
    );
}
