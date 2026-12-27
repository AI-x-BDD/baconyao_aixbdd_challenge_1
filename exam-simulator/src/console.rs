//! The start screen, where people prepare an exam before it begins.

use std::path::Path;

use gpui_kit::component::{ActiveTheme as _, button::*, scroll::ScrollableElement as _};
use gpui_kit::{prelude::*, *};

use crate::bank::{self, Bank};
use crate::text;

#[derive(Default)]
pub struct Console {
    import: Import,
}

#[derive(Default)]
enum Import {
    #[default]
    None,
    Loaded(Bank),
    Failed {
        file: String,
        problems: Vec<String>,
    },
}

impl Console {
    pub fn import(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.import = match bank::load(path) {
            Ok(bank) => Import::Loaded(bank),
            Err(problems) => Import::Failed {
                file: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into(),
                problems,
            },
        };
        cx.notify();
    }

    fn choose_file(&mut self, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelling keeps the current bank.
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.first()
            {
                this.update(cx, |this, cx| this.import(path, cx)).ok();
            }
        })
        .detach();
    }
}

impl Render for Console {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (muted, danger) = (theme.muted_foreground, theme.danger);
        let status = |label: String| {
            div()
                .id("status")
                .role(Role::Status)
                .test_support()
                .aria_label(label)
        };
        let result = match &self.import {
            Import::None => status(text::NO_BANK.into())
                .text_color(muted)
                .child(text::NO_BANK),
            Import::Loaded(bank) => {
                let summary = text::bank_summary(bank);
                status(format!("{}, {summary}", bank.title))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(bank.title.clone()),
                    )
                    .child(div().text_color(muted).child(summary))
            }
            Import::Failed { file, problems } => {
                let heading = text::problems_found(problems.len(), file);
                status(format!("{heading}. {}", problems.join(". ")))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(danger)
                            .child(heading),
                    )
                    .children(problems.iter().map(|p| div().child(p.clone())))
            }
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(text::QUESTION_BANK),
                    )
                    .child(
                        Button::new("import")
                            .primary()
                            .label(text::IMPORT)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_file(cx))),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(result.flex().flex_col().gap_1())
                    .overflow_y_scrollbar(),
            )
    }
}
