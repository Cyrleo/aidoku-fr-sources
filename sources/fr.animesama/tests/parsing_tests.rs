use aidoku::{DeepLinkResult, FilterValue, MangaStatus};
use fr_animesama::parser::{
    apply_details, build_card_manga, build_catalog_url, build_count_api_url, build_page_urls,
    build_panel_chapters, extract_scan_panels, finalize_chapters, normalize_series_key,
    parse_deep_link,
};
use std::collections::BTreeMap;

#[test]
fn animesama_catalog_urls_and_latest_cards() {
    let filters = vec![FilterValue::MultiSelect {
        id: "genre".into(),
        included: vec!["Action".into(), "Science-fiction".into()],
        excluded: vec![],
    }];
    let url = build_catalog_url(Some("one piece"), 2, &filters);
    assert!(url.starts_with("https://anime-sama.to/catalogue/?"));
    assert!(url.contains("type%5B%5D=Scans"));
    assert!(url.contains("search=one%20piece"));
    assert!(url.contains("genre%5B%5D=Action"));
    assert!(url.contains("genre%5B%5D=Science-fiction"));
    assert!(url.contains("page=2"));

    let card = build_card_manga(
        "/catalogue/the-mighty-teacher-is-a-roleplayer/scan/vf/",
        "The Mighty Teacher Is a Roleplayer",
        Some("https://cdn.jsdelivr.net/gh/Anime-Sama/IMG@img/contenu/thumb/x.webp".into()),
    )
    .expect("valid card");
    assert_eq!(card.key, "/catalogue/the-mighty-teacher-is-a-roleplayer/");
}

#[test]
fn animesama_scan_panels_and_creer_liste_specials() {
    let html = r#"
    <script>
    function panneauScan(nom, url) { /* template */ }
    panneauScan("nom", "url");
    panneauScan("Scans (couleur)", "scan/vf");
    panneauScan("Scans (noir et blanc)", "scan_noir-et-blanc/vf");
    panneauScan("Scans (English)", "scan/va");
    </script>
    "#;
    let panels = extract_scan_panels(html);
    assert_eq!(
        panels,
        vec![
            ("Couleur".to_string(), "scan/vf".to_string()),
            (
                "Noir et blanc".to_string(),
                "scan_noir-et-blanc/vf".to_string()
            ),
        ]
    );

    let sub_html = r#"<script>resetListe();creerListe(1, 3);newSP(3.5);</script>"#;
    let mut counts = BTreeMap::new();
    counts.insert("1".into(), 20);
    counts.insert("2".into(), 22);
    counts.insert("3".into(), 19);
    counts.insert("4".into(), 12);
    counts.insert("5".into(), 21);

    let mut chapters = build_panel_chapters(
        sub_html,
        "One Piece Couleur",
        "Couleur",
        "scan/vf",
        "/catalogue/one-piece/",
        &counts,
    );
    assert_eq!(chapters.len(), 5);
    assert_eq!(chapters[3].key, "One Piece Couleur|4");
    assert_eq!(chapters[3].chapter_number, Some(3.5));
    // 5th entry compensates 1 special chapter -> Chapitre 4
    assert_eq!(chapters[4].key, "One Piece Couleur|5");
    assert_eq!(chapters[4].chapter_number, Some(4.0));

    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].chapter_number, Some(4.0));
}

#[test]
fn animesama_details_page_urls_and_deeplinks() {
    let mut manga = build_card_manga("/catalogue/one-piece/", "One Piece", None).unwrap();
    apply_details(
        &mut manga,
        Some("One Piece"),
        None,
        Some("Gold Roger le roi des pirates."),
        Some("Eiichiro Oda"),
        Some("En cours"),
        vec!["Action".into(), "Shônen".into()],
    );
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.authors, Some(vec!["Eiichiro Oda".into()]));

    assert_eq!(
        build_count_api_url("One Piece Couleur"),
        "https://anime-sama.to/s2/scans/get_nb_chap_et_img.php?oeuvre=One%20Piece%20Couleur"
    );
    let pages = build_page_urls("One Piece Couleur", "1", 2);
    assert_eq!(
        pages,
        vec![
            "https://anime-sama.to/s2/scans/One%20Piece%20Couleur/1/1.jpg",
            "https://anime-sama.to/s2/scans/One%20Piece%20Couleur/1/2.jpg",
        ]
    );

    assert_eq!(
        normalize_series_key("https://anime-sama.org/catalogue/one-piece/scan/vf/"),
        Some("/catalogue/one-piece/".into())
    );
    assert_eq!(
        parse_deep_link("https://anime-sama.to/catalogue/one-piece/"),
        Some(DeepLinkResult::Manga {
            key: "/catalogue/one-piece/".into()
        })
    );
}
