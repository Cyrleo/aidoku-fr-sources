use aidoku::{DeepLinkResult, MangaStatus};
use base64::{Engine, engine::general_purpose::STANDARD};
use fr_scanmanga::decode::{decode_lel_payload, extract_chapter_id};
use fr_scanmanga::parser::{
    apply_details, build_card_manga, build_chapter, finalize_chapters, parse_deep_link,
    parse_search_json,
};
use miniz_oxide::deflate::compress_to_vec_zlib;

#[test]
fn scanmanga_search_json_empty_and_results() {
    assert!(parse_search_json("[]").unwrap().is_empty());

    let raw = r#"{"title":[{"nom_match":"One Piece","url":"/1-123/one-piece.html","image":"one_piece.jpg"}]}"#;
    let results = parse_search_json(raw).expect("valid search json");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].key, "/1-123/one-piece.html");
    assert_eq!(results[0].title, "One Piece");
    assert_eq!(
        results[0].cover.as_deref(),
        Some("https://static.scan-manga.com/img/manga/one_piece.jpg")
    );
}

#[test]
fn scanmanga_decode_lel_payload_roundtrip_and_placeholder_rejection() {
    let chapter_url = "https://m.scan-manga.com/lecture-en-ligne/One-Piece-Chapitre-1124_456789.html";
    let chapter_id = extract_chapter_id(chapter_url).expect("chapter id");
    assert_eq!(chapter_id, 456_789);

    let json = r#"{"dN":"cdn.scan-manga.com","s":"img","v":"12","c":"456789","p":{"2":{"f":"page02","e":"webp"},"1":{"f":"page01","e":"jpg"},"99":{"f":"lelsec/blocked","e":"png"}}}"#;
    let inner_b64 = STANDARD.encode(json.as_bytes());
    let mut reversed: String = inner_b64.chars().rev().collect();
    reversed.push_str(&format!("{chapter_id:x}"));
    let compressed = compress_to_vec_zlib(reversed.as_bytes(), 6);
    let outer_b64 = STANDARD.encode(&compressed);

    let urls = decode_lel_payload(&outer_b64, chapter_id).expect("decoded payload");
    assert_eq!(
        urls,
        vec![
            "https://cdn.scan-manga.com/img/12/456789/page01.jpg",
            "https://cdn.scan-manga.com/img/12/456789/page02.webp",
        ]
    );

    assert!(decode_lel_payload("error: denied", chapter_id).is_err());
}

#[test]
fn scanmanga_details_chapters_and_deeplinks() {
    let mut manga = build_card_manga(
        "https://www.scan-manga.com/12-345/one-piece.html",
        "One Piece",
        Some("https://static.scan-manga.com/img/manga/op.jpg".into()),
    )
    .unwrap();
    apply_details(
        &mut manga,
        Some("One Piece"),
        None,
        Some("Eiichiro Oda"),
        Some("Le roi des pirates."),
        vec!["Shonen".into(), "Action".into()],
        Some("En cours"),
    );
    assert_eq!(manga.status, MangaStatus::Ongoing);
    assert_eq!(manga.authors, Some(vec!["Eiichiro Oda".into()]));

    let mut chapters = vec![
        build_chapter("/lecture-en-ligne/op_100.html", "Chapitre 100", Some("Début")).unwrap(),
        build_chapter("/lecture-en-ligne/op_101.html", "Chapitre 101", None).unwrap(),
    ];
    finalize_chapters(&mut chapters);
    assert_eq!(chapters[0].chapter_number, Some(101.0));
    assert_eq!(chapters[1].title.as_deref(), Some("Début"));

    assert_eq!(
        parse_deep_link("https://m.scan-manga.com/12-345/one-piece.html"),
        Some(DeepLinkResult::Manga {
            key: "/12-345/one-piece.html".into()
        })
    );
    assert_eq!(
        parse_deep_link("https://m.scan-manga.com/lecture-en-ligne/op_100.html"),
        None
    );
}
