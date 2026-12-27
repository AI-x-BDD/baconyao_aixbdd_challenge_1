//! The start screen, where people prepare an exam before it begins.

use std::path::Path;
use std::rc::Rc;

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _,
    button::*,
    input::{InputState, NumberInput},
    scroll::ScrollableElement as _,
    switch::Switch,
};
use gpui_kit::{prelude::*, *};

use crate::bank::{self, Bank};
use crate::exam::Exam;
use crate::settings::{Language, Settings};
use crate::text::{self, Text};

pub struct Console {
    import: Import,
    minutes: Entity<InputState>,
    exam: Option<Entity<Exam>>,
    settings_open: bool,
    random_order: bool,
}

enum Import {
    None,
    Loaded(Rc<Bank>),
    Failed { file: String, problems: Vec<Text> },
}

impl Console {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let minutes = cx.new(|cx| InputState::new(window, cx).min(1.).step(1.));
        cx.observe(&minutes, |_, _, cx| cx.notify()).detach();
        Self {
            import: Import::None,
            minutes,
            exam: None,
            settings_open: false,
            random_order: false,
        }
    }

    pub fn import(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.import = match bank::load(path) {
            Ok(bank) => {
                let minutes = bank.duration_minutes.to_string();
                self.minutes
                    .update(cx, |input, cx| input.set_value(minutes, window, cx));
                Import::Loaded(Rc::new(bank))
            }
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

    fn start(&mut self, cx: &mut Context<Self>) {
        let (Import::Loaded(bank), Some(minutes)) = (&self.import, self.chosen_minutes(cx)) else {
            return;
        };
        let bank = if self.random_order {
            Rc::new(bank.shuffled(&mut fastrand::Rng::new()))
        } else {
            bank.clone()
        };
        self.exam = Some(cx.new(|cx| Exam::new(bank, minutes, cx)));
        cx.notify();
    }

    fn chosen_minutes(&self, cx: &App) -> Option<u64> {
        let minutes = self.minutes.read(cx).value().trim().parse().ok()?;
        (minutes > 0).then_some(minutes)
    }

    fn render_start(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let language = Language::get(cx);
        let valid = self.chosen_minutes(cx).is_some();
        div()
            .flex()
            .items_end()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        Switch::new("random-order")
                            .label(text::RANDOM_ORDER.get(language))
                            .checked(self.random_order)
                            .on_click(cx.listener(|this, &on, _, cx| {
                                this.random_order = on;
                                cx.notify();
                            })),
                    )
                    .child(text::MINUTES.get(language))
                    .child(
                        div().flex().w(rems(10.)).child(
                            NumberInput::new(&self.minutes)
                                .accessibility_label(text::MINUTES.get(language)),
                        ),
                    )
                    .when(!valid, |this| {
                        this.child(
                            div()
                                .id("invalid-minutes")
                                .role(Role::Alert)
                                .test_support()
                                .aria_label(text::INVALID_MINUTES.get(language))
                                .text_color(cx.theme().danger)
                                .child(text::INVALID_MINUTES.get(language)),
                        )
                    }),
            )
            .child(
                Button::new("start")
                    .primary()
                    .label(text::START.get(language))
                    .disabled(!valid)
                    .on_click(cx.listener(|this, _, _, cx| this.start(cx))),
            )
    }

    fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            // Cancelling keeps the current bank.
            if let Ok(Ok(Some(paths))) = chosen.await
                && let Some(path) = paths.first()
            {
                this.update_in(cx, |this, window, cx| this.import(path, window, cx))
                    .ok();
            }
        })
        .detach();
    }
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = Settings::get(cx);
        let language = settings.language;
        window.set_rem_size(settings.font_size.pixels());
        let content = match &self.exam {
            Some(exam) => exam.clone().into_any_element(),
            None => self.render_start_screen(cx).into_any_element(),
        };

        // The settings stay within reach during the exam.
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div().flex().justify_end().px_6().pt_4().child(
                    Button::new("settings")
                        .ghost()
                        .label(text::SETTINGS.get(language))
                        .toggled(self.settings_open)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings_open = !this.settings_open;
                            cx.notify();
                        })),
                ),
            )
            .when(self.settings_open, |this| {
                this.child(settings.render_panel(cx))
            })
            .child(div().flex_1().min_h_0().child(content))
    }
}

impl Console {
    fn render_start_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let language = Language::get(cx);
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
            Import::None => status(text::NO_BANK.get(language))
                .text_color(muted)
                .child(text::NO_BANK.get(language)),
            Import::Loaded(bank) => {
                let summary = text::bank_summary(bank).get(language);
                status(format!("{}, {summary}", bank.title))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(bank.title.clone()),
                    )
                    .child(div().text_color(muted).child(summary))
            }
            Import::Failed { file, problems } => {
                let problems: Vec<_> = problems.iter().map(|p| p.get(language)).collect();
                let heading = text::problems_found(problems.len(), file).get(language);
                status(format!("{heading}. {}", problems.join(". ")))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(danger)
                            .child(heading),
                    )
                    .children(problems.into_iter().map(|p| div().child(p)))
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
                            .child(text::QUESTION_BANK.get(language)),
                    )
                    .child(
                        Button::new("import")
                            .when(!matches!(self.import, Import::Loaded(_)), |b| b.primary())
                            .label(text::IMPORT.get(language))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.choose_file(window, cx)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(result.flex().flex_col().gap_1())
                    .overflow_y_scrollbar(),
            )
            .when(matches!(self.import, Import::Loaded(_)), |this| {
                this.child(self.render_start(cx))
            })
    }
}
