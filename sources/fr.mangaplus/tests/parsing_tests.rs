use aidoku::{Chapter, DeepLinkResult, Manga, MangaStatus};
use fr_mangaplus::crypto::{
    decode_xor_image, generate_session_token, matches_language, paginate_titles, parse_deep_link,
};
use fr_mangaplus::models::{
    AllTitlesV3Entry, AllTitlesViewV3, ChapterListGroup, ErrorResult, Language, MangaPlusChapter,
    MangaPlusResponse, Popup, SuccessResult, Title, TitleDetailView,
};
use prost::Message;

fn make_title(id: i32, name: &str, lang: Language) -> Title {
    Title {
        title_id: id,
        name: name.into(),
        author: Some("Author".into()),
        portrait_image_url: format!("https://cdn.example.com/{id}.jpg"),
        language_code: Some(lang as i32),
    }
}

#[test]
fn mangaplus_protobuf_roundtrip_and_french_filtering() {
    let titles = vec![
        make_title(100, "One Piece FR", Language::French),
        make_title(101, "One Piece EN", Language::English),
        make_title(102, "One Piece ES", Language::Spanish),
    ];
    let fr_only: Vec<&Title> = titles
        .iter()
        .filter(|t| matches_language(t, false))
        .collect();
    assert_eq!(fr_only.len(), 1);
    assert_eq!(fr_only[0].title_id, 100);

    let fr_and_en: Vec<&Title> = titles
        .iter()
        .filter(|t| matches_language(t, true))
        .collect();
    assert_eq!(fr_and_en.len(), 2);

    let response = MangaPlusResponse {
        success: Some(SuccessResult {
            all_titles_view_v3: Some(AllTitlesViewV3 {
                titles: titles
                    .into_iter()
                    .map(|title| AllTitlesV3Entry { title })
                    .collect(),
            }),
            ..Default::default()
        }),
        error: None,
    };
    let encoded = response.encode_to_vec();
    let decoded = MangaPlusResponse::decode_bytes(&encoded).expect("valid protobuf");
    let view = decoded
        .into_success("fallback")
        .unwrap()
        .all_titles_view_v3
        .unwrap();
    assert_eq!(view.titles.len(), 3);

    let err_resp = MangaPlusResponse {
        success: None,
        error: Some(ErrorResult {
            english_popup: Some(Popup {
                body: "Account Banned".into(),
            }),
            spanish_popup: None,
        }),
    };
    let err_bytes = err_resp.encode_to_vec();
    let err = MangaPlusResponse::decode_bytes(&err_bytes)
        .unwrap()
        .into_success("fallback")
        .unwrap_err();
    assert!(format!("{err:?}").contains("Account Banned"));
}

#[test]
fn mangaplus_details_expired_chapters_and_pagination() {
    let detail = TitleDetailView {
        title: make_title(200, "Kagurabachi", Language::French),
        overview: Some("Un jeune forgeron.".into()),
        viewing_period_description: "Les 3 derniers chapitres sont gratuits.".into(),
        non_appearance_info: String::new(),
        chapter_list_group: vec![ChapterListGroup {
            first_chapter_list: vec![
                MangaPlusChapter {
                    chapter_id: 1001,
                    name: "#001".into(),
                    sub_title: Some("Mission".into()),
                    start_time_stamp: 1_700_000_000,
                },
                MangaPlusChapter {
                    chapter_id: 1002,
                    name: "#002".into(),
                    sub_title: None, // expired
                    start_time_stamp: 1_700_600_000,
                },
            ],
            last_chapter_list: vec![MangaPlusChapter {
                chapter_id: 1050,
                name: "#1124".into(),
                sub_title: Some("Final".into()),
                start_time_stamp: 1_790_000_000,
            }],
        }],
    };
    let chapters: Vec<Chapter> = detail
        .chapter_list()
        .into_iter()
        .filter(|c| !c.is_expired())
        .cloned()
        .map(Chapter::from)
        .collect();
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].chapter_number, Some(1.0));
    assert_eq!(chapters[1].chapter_number, Some(1124.0));

    let manga = Manga::from(detail);
    assert_eq!(manga.status, MangaStatus::Ongoing);

    let batch: Vec<Title> = (1..=25)
        .map(|i| make_title(i, "Series", Language::French))
        .collect();
    let page1 = paginate_titles(&batch, 1, 20);
    assert_eq!(page1.entries.len(), 20);
    assert!(page1.has_next_page);
    let page2 = paginate_titles(&batch, 2, 20);
    assert_eq!(page2.entries.len(), 5);
    assert!(!page2.has_next_page);
}

#[test]
fn mangaplus_xor_decryption_session_token_and_deeplinks() {
    let plain = b"PNG-IMAGE-DATA-1234";
    let key_hex = "a55a0f";
    let key_bytes = [0xa5_u8, 0x5a_u8, 0x0f_u8];
    let encrypted: Vec<u8> = plain
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ key_bytes[i % key_bytes.len()])
        .collect();

    let decoded = decode_xor_image(&encrypted, key_hex).expect("valid xor");
    assert_eq!(decoded, plain);
    assert!(decode_xor_image(&encrypted, "abc").is_err());
    assert!(decode_xor_image(&encrypted, "zzzz").is_err());

    let token = generate_session_token(1_796_992_800);
    assert_eq!(token.len(), 36);
    assert_eq!(token.chars().filter(|&c| c == '-').count(), 4);

    assert_eq!(
        parse_deep_link("https://mangaplus.shueisha.co.jp/titles/100171"),
        Some(DeepLinkResult::Manga {
            key: "100171".into()
        })
    );
    assert_eq!(
        parse_deep_link("https://mangaplus.shueisha.co.jp/viewer/1009921"),
        None
    );
}
