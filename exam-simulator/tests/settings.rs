use exam_simulator::settings::{Appearance, FontSize, Settings};

#[test]
fn settings_survive_a_restart() {
    let folder = std::env::temp_dir().join(format!("exam-settings-{}", std::process::id()));
    let file = folder.join("nested/settings.json");
    assert_eq!(Settings::load(&file), Settings::default());

    let settings = Settings {
        font_size: FontSize::Large,
        appearance: Appearance::Dark,
    };
    settings.save(&file).unwrap();
    assert_eq!(Settings::load(&file), settings);

    // A damaged file must not stop the app from opening.
    std::fs::write(&file, "{ broken").unwrap();
    assert_eq!(Settings::load(&file), Settings::default());
    std::fs::remove_dir_all(&folder).unwrap();
}
