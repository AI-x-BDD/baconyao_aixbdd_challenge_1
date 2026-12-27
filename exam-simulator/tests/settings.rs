use exam_simulator::settings::{Appearance, FontSize, Language, Settings};

#[test]
fn settings_survive_a_restart() {
    let folder = std::env::temp_dir().join(format!("exam-settings-{}", std::process::id()));
    let file = folder.join("nested/settings.json");
    assert_eq!(Settings::load(&file), Settings::default());

    let settings = Settings {
        font_size: FontSize::Large,
        appearance: Appearance::Dark,
        language: Language::TraditionalChinese,
    };
    settings.save(&file).unwrap();
    assert_eq!(Settings::load(&file), settings);

    // Files from a version without the language setting still work.
    std::fs::write(&file, r#"{"font_size": "Small"}"#).unwrap();
    let older = Settings::load(&file);
    assert_eq!(older.font_size, FontSize::Small);
    assert_eq!(older.language, Language::English);

    // A damaged file must not stop the app from opening.
    std::fs::write(&file, "{ broken").unwrap();
    assert_eq!(Settings::load(&file), Settings::default());
    std::fs::remove_dir_all(&folder).unwrap();
}
