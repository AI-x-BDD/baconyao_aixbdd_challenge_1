//! Display settings, shared by every screen and remembered between launches.

use std::path::Path;

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode, radio::*};
use gpui_kit::{prelude::*, *};
use serde::{Deserialize, Serialize};

use crate::text;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: FontSize,
    pub appearance: Appearance,
    pub language: Language,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum FontSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    TraditionalChinese,
}

impl FontSize {
    const ALL: [Self; 4] = [Self::Small, Self::Medium, Self::Large, Self::ExtraLarge];

    pub fn pixels(self) -> Pixels {
        px(match self {
            Self::Small => 14.,
            Self::Medium => 16.,
            Self::Large => 20.,
            Self::ExtraLarge => 24.,
        })
    }
}

impl Appearance {
    const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

impl Language {
    const ALL: [Self; 2] = [Self::English, Self::TraditionalChinese];

    pub fn get(cx: &App) -> Self {
        Settings::get(cx).language
    }
}

impl Global for Settings {}

impl Settings {
    pub fn get(cx: &App) -> Self {
        cx.try_global().copied().unwrap_or_default()
    }

    /// Settings are a convenience, so a missing or damaged file means the defaults.
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|json| serde_json::from_slice(&json).ok())
            .unwrap_or_default()
    }

    pub fn save(self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        std::fs::write(path, serde_json::to_vec_pretty(&self)?)
    }

    pub fn apply(self, cx: &mut App) {
        cx.set_global(self);
        // Also sets the title bar and the system dialogs.
        cx.set_window_appearance(match self.appearance {
            Appearance::System => None,
            Appearance::Light => Some(WindowAppearance::Light),
            Appearance::Dark => Some(WindowAppearance::Dark),
        });
        match self.appearance {
            Appearance::System => Theme::sync_system_appearance(None, cx),
            Appearance::Light => Theme::change(ThemeMode::Light, None, cx),
            Appearance::Dark => Theme::change(ThemeMode::Dark, None, cx),
        }
        Theme::update(cx, |theme| theme.font_size = self.font_size.pixels());
        gpui_kit::component::set_locale(match self.language {
            Language::English => "en",
            Language::TraditionalChinese => "zh-TW",
        });
        cx.refresh_windows();
    }

    pub fn render_panel(self, cx: &App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .mx_6()
            .p_4()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius)
            .child(row(
                "font-size",
                text::FONT_SIZE.get(self.language),
                FontSize::ALL,
                self.font_size,
                |choice| text::font_size(choice).get(self.language),
                |settings, value| settings.font_size = value,
            ))
            .child(row(
                "appearance",
                text::APPEARANCE.get(self.language),
                Appearance::ALL,
                self.appearance,
                |choice| text::appearance(choice).get(self.language),
                |settings, value| settings.appearance = value,
            ))
            .child(row(
                "language",
                text::LANGUAGE.get(self.language),
                Language::ALL,
                self.language,
                |choice| text::language(choice).get(self.language),
                |settings, value| settings.language = value,
            ))
    }
}

fn row<T: Copy + PartialEq + 'static, const N: usize>(
    id: &'static str,
    label: String,
    choices: [T; N],
    current: T,
    name: impl Fn(T) -> String,
    set: impl Fn(&mut Settings, T) + 'static,
) -> impl IntoElement {
    div()
        .flex()
        .gap_4()
        .child(div().w(rems(6.)).flex_shrink_0().child(label))
        .child(
            RadioGroup::horizontal((id, N))
                .selected_index(choices.iter().position(|&choice| choice == current))
                .children(
                    choices
                        .into_iter()
                        .enumerate()
                        .map(|(i, choice)| Radio::new((id, i)).label(name(choice))),
                )
                .on_change(move |&i, _, cx| {
                    let mut settings = Settings::get(cx);
                    set(&mut settings, choices[i]);
                    settings.apply(cx);
                }),
        )
}
