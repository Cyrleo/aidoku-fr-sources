use common::themes::mangaplus::crypto::matches_language_for;
use common::themes::mangaplus::models::{Language, Title};

#[test]
fn mangaplus_en_filters_to_english_only() {
    let en = Title {
        title_id: 1,
        name: "One Piece".into(),
        author: None,
        portrait_image_url: "https://example.com/1.jpg".into(),
        language_code: Some(Language::English as i32),
    };
    let fr = Title {
        title_id: 2,
        name: "One Piece FR".into(),
        author: None,
        portrait_image_url: "https://example.com/2.jpg".into(),
        language_code: Some(Language::French as i32),
    };
    assert!(matches_language_for(&en, Language::English, false));
    assert!(!matches_language_for(&fr, Language::English, false));
}
