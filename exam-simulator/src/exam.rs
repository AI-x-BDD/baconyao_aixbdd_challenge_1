//! The exam: one question at a time, an overview to submit from, then the review.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, button::*, checkbox::Checkbox, radio::*,
    scroll::ScrollableElement as _,
};
use gpui_kit::{prelude::*, *};

use crate::bank::Bank;
use crate::report::Report;
use crate::settings::Language;
use crate::text::{self, Text};

pub struct Exam {
    bank: Rc<Bank>,
    current: usize,
    /// Chosen option indexes for each question.
    answers: Vec<BTreeSet<usize>>,
    flagged: BTreeSet<usize>,
    overview: bool,
    started: Instant,
    limit: Duration,
    finish: Option<Finish>,
    exported: Option<Result<Text, Text>>,
    _clock: Task<()>,
}

#[derive(Clone, Copy, PartialEq)]
enum Finish {
    Submitted,
    TimeUp,
}

impl Exam {
    pub fn new(bank: Rc<Bank>, minutes: u64, cx: &mut Context<Self>) -> Self {
        let answers = vec![BTreeSet::new(); bank.questions.len()];
        Self {
            bank,
            current: 0,
            answers,
            flagged: BTreeSet::new(),
            overview: false,
            started: cx.background_executor().now(),
            limit: Duration::from_secs(minutes.saturating_mul(60)),
            finish: None,
            exported: None,
            _clock: cx.spawn(async move |this, cx| {
                while let Ok(Some(wait)) = this.update(cx, |this, cx| this.tick(cx)) {
                    cx.background_executor().timer(wait).await;
                }
            }),
        }
    }

    /// Always measured from the start, so late timers never add up.
    fn time_left(&self, cx: &App) -> Duration {
        let now = cx.background_executor().now();
        self.limit.saturating_sub(now.duration_since(self.started))
    }

    /// Ends the exam when time is up; otherwise returns how long the shown second lasts.
    fn tick(&mut self, cx: &mut Context<Self>) -> Option<Duration> {
        let left = self.time_left(cx);
        if left.is_zero() {
            self.finish(Finish::TimeUp, cx);
        }
        if self.finish.is_some() {
            return None;
        }
        cx.notify();
        Some(match left.subsec_nanos() {
            0 => Duration::from_secs(1),
            nanos => Duration::from_nanos(nanos.into()),
        })
    }

    /// Only the first finish counts: the confirmation can still be open when time runs out.
    fn finish(&mut self, finish: Finish, cx: &mut Context<Self>) {
        self.finish.get_or_insert(finish);
        cx.notify();
    }

    fn go_to(&mut self, question: usize, cx: &mut Context<Self>) {
        self.current = question;
        self.overview = false;
        cx.notify();
    }

    fn choose_only(&mut self, option: usize, cx: &mut Context<Self>) {
        self.answers[self.current] = BTreeSet::from([option]);
        cx.notify();
    }

    fn toggle(&mut self, option: usize, cx: &mut Context<Self>) {
        flip(&mut self.answers[self.current], option);
        cx.notify();
    }

    fn toggle_flag(&mut self, cx: &mut Context<Self>) {
        flip(&mut self.flagged, self.current);
        cx.notify();
    }

    fn show_overview(&mut self, cx: &mut Context<Self>) {
        self.overview = true;
        cx.notify();
    }

    fn unanswered(&self) -> usize {
        self.answers.iter().filter(|a| a.is_empty()).count()
    }

    fn confirm_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let language = Language::get(cx);
        let answer = window.prompt(
            PromptLevel::Info,
            &text::CONFIRM_SUBMIT.get(language),
            Some(&text::confirm_detail(self.unanswered()).get(language)),
            &[
                PromptButton::ok(text::SUBMIT.get(language)),
                PromptButton::cancel(text::CANCEL.get(language)),
            ],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                this.update(cx, |this, cx| this.finish(Finish::Submitted, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn report(&self, finish: Finish, cx: &App) -> Report {
        let time_up = finish == Finish::TimeUp;
        Report::new(&self.bank, &self.answers, time_up, Language::get(cx))
    }

    fn export(&mut self, finish: Finish, cx: &mut Context<Self>) {
        let report = self.report(finish, cx);
        // A slash or colon would not work in a file name.
        let name = format!("{}.pdf", self.bank.title.replace(['/', ':'], "-"));
        let folder = std::env::home_dir().unwrap_or_default();
        let target = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = target.await else {
                return;
            };
            let saved = cx
                .background_spawn(async move { report.save(&path).map(|()| text::exported(&path)) })
                .await;
            this.update(cx, |this, cx| {
                this.exported = Some(saved.map_err(|e| text::export_failed(&e)));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn render_review(&self, finish: Finish, cx: &mut Context<Self>) -> Div {
        let language = Language::get(cx);
        let report = self.report(finish, cx);
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let color = |good| if good { theme.success } else { theme.danger };
        let result = report.result;
        let time_up = report.time_up;
        let mut label = format!("{result}. {}. {}", report.score, report.pass_mark);
        if let Some(time_up) = &time_up {
            label = format!("{time_up} {label}");
        }
        let exported = self.exported.as_ref().map(|exported| {
            let (message, color) = match exported {
                Ok(message) => (message.get(language), muted),
                Err(message) => (message.get(language), theme.danger),
            };
            div()
                .id("exported")
                .role(Role::Status)
                .test_support()
                .aria_label(message.clone())
                .text_color(color)
                .child(message)
        });
        let questions = report
            .questions
            .into_iter()
            .enumerate()
            .map(|(i, question)| {
                div()
                    .id(("review", i))
                    .test_support()
                    .aria_label(question.heading.clone())
                    .flex()
                    .flex_col()
                    .gap_2()
                    .py_4()
                    .border_t_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(question.correct))
                            .child(question.heading),
                    )
                    .child(question.text)
                    .children(question.options.into_iter().map(|(option, note)| {
                        div().pl_4().child(option).children(
                            note.map(|note| div().text_sm().text_color(muted).child(note)),
                        )
                    }))
                    .children(question.explanation.map(|explanation| {
                        div()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(text::EXPLANATION.get(language)),
                            )
                            .child(explanation)
                    }))
            });

        screen()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .id("result")
                            .role(Role::Status)
                            .test_support()
                            .aria_label(label)
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(report.title),
                            )
                            .children(time_up)
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(color(report.passed))
                                    .child(result),
                            )
                            .child(report.score)
                            .child(div().text_color(muted).child(report.pass_mark)),
                    )
                    .child(
                        Button::new("export")
                            .primary()
                            .label(text::EXPORT.get(language))
                            .on_click(cx.listener(move |this, _, _, cx| this.export(finish, cx))),
                    ),
            )
            .children(exported)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .children(questions)
                    .overflow_y_scrollbar(),
            )
    }

    fn options(&self, cx: &mut Context<Self>) -> AnyElement {
        let question = &self.bank.questions[self.current];
        let chosen = &self.answers[self.current];
        let options = question.options.iter().cloned().enumerate();
        if question.multiple {
            div()
                .flex()
                .flex_col()
                .gap_3()
                .children(options.map(|(i, label)| {
                    Checkbox::new(("option", i))
                        .label(label)
                        .checked(chosen.contains(&i))
                        .on_change(cx.listener(move |this, _, _, cx| this.toggle(i, cx)))
                }))
                .into_any_element()
        } else {
            RadioGroup::vertical("options")
                .selected_index(chosen.first().copied())
                .children(options.map(|(i, label)| Radio::new(("option", i)).label(label)))
                .on_change(cx.listener(|this, &i, _, cx| this.choose_only(i, cx)))
                .into_any_element()
        }
    }

    fn render_header(&self, cx: &App) -> impl IntoElement {
        let language = Language::get(cx);
        let left = self.time_left(cx);
        div()
            .flex()
            .justify_between()
            .gap_4()
            .text_lg()
            .font_weight(FontWeight::SEMIBOLD)
            .child(div().min_w_0().child(self.bank.title.clone()))
            .child(
                div()
                    .id("time-left")
                    .role(Role::Timer)
                    .test_support()
                    .aria_label(text::time_left(left).get(language))
                    .flex_shrink_0()
                    .child(text::clock(left)),
            )
    }

    fn render_question(&self, cx: &mut Context<Self>) -> Div {
        let language = Language::get(cx);
        let question = &self.bank.questions[self.current];
        let progress = text::progress(
            self.current + 1,
            self.bank.questions.len(),
            question.multiple,
        )
        .get(language);
        let last = self.current + 1 == self.bank.questions.len();
        let overview = Button::new("overview")
            .label(text::OVERVIEW.get(language))
            .on_click(cx.listener(|this, _, _, cx| this.show_overview(cx)));

        screen()
            .child(self.render_header(cx))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        div()
                            .id("progress")
                            .role(Role::Status)
                            .test_support()
                            .aria_label(progress.clone())
                            .text_color(cx.theme().muted_foreground)
                            .child(progress),
                    )
                    .child(
                        Checkbox::new("flag")
                            .label(text::FLAG.get(language))
                            .checked(self.flagged.contains(&self.current))
                            .on_change(cx.listener(|this, _, _, cx| this.toggle_flag(cx))),
                    ),
            )
            .child(
                div()
                    .id(("question", self.current))
                    .flex_1()
                    .min_h_0()
                    .child(div().pb_4().child(question.text.clone()))
                    .child(self.options(cx))
                    .overflow_y_scrollbar()
                    // Each question starts at the top.
                    .id(("question-scroll", self.current)),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        Button::new("previous")
                            .label(text::PREVIOUS.get(language))
                            .disabled(self.current == 0)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.go_to(this.current - 1, cx)),
                            ),
                    )
                    .child(if last {
                        overview.primary().into_any_element()
                    } else {
                        div()
                            .flex()
                            .gap_2()
                            .child(overview)
                            .child(
                                Button::new("next")
                                    .primary()
                                    .label(text::NEXT.get(language))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.go_to(this.current + 1, cx)
                                    })),
                            )
                            .into_any_element()
                    }),
            )
    }

    fn render_overview(&self, cx: &mut Context<Self>) -> Div {
        let language = Language::get(cx);
        let summary = text::overview_summary(self.unanswered(), self.flagged.len()).get(language);
        let questions = self.answers.iter().enumerate().map(|(i, chosen)| {
            let (answered, flagged) = (!chosen.is_empty(), self.flagged.contains(&i));
            // Only questions that may need another look get an outline.
            let done = answered && !flagged;
            Button::new(("go-to", i))
                .map(|button| {
                    if done {
                        button.ghost()
                    } else {
                        button.outline()
                    }
                })
                .w(rems(13.))
                .label(text::overview_item(i + 1, answered, flagged).get(language))
                .on_click(cx.listener(move |this, _, _, cx| this.go_to(i, cx)))
        });

        screen()
            .child(self.render_header(cx))
            .child(
                div()
                    .id("overview-summary")
                    .role(Role::Status)
                    .test_support()
                    .aria_label(summary.clone())
                    .text_color(cx.theme().muted_foreground)
                    .child(summary),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(div().flex().flex_wrap().gap_2().children(questions))
                    .overflow_y_scrollbar(),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        Button::new("back")
                            .label(text::BACK.get(language))
                            .on_click(cx.listener(|this, _, _, cx| this.go_to(this.current, cx))),
                    )
                    .child(
                        Button::new("submit")
                            .primary()
                            .label(text::SUBMIT.get(language))
                            .on_click(
                                cx.listener(|this, _, window, cx| this.confirm_submit(window, cx)),
                            ),
                    ),
            )
    }
}

fn screen() -> Div {
    div().size_full().flex().flex_col().gap_4().p_6()
}

fn flip(set: &mut BTreeSet<usize>, item: usize) {
    if !set.remove(&item) {
        set.insert(item);
    }
}

impl Render for Exam {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(finish) = self.finish {
            self.render_review(finish, cx).into_any_element()
        } else if self.overview {
            self.render_overview(cx).into_any_element()
        } else {
            self.render_question(cx).into_any_element()
        }
    }
}
