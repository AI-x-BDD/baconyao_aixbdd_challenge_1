//! The exam screen: one question at a time, then the score.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, button::*, checkbox::Checkbox, radio::*,
    scroll::ScrollableElement as _,
};
use gpui_kit::{prelude::*, *};

use crate::bank::Bank;
use crate::score::Score;
use crate::text;

pub struct Exam {
    bank: Rc<Bank>,
    current: usize,
    /// Chosen option indexes for each question.
    answers: Vec<BTreeSet<usize>>,
    started: Instant,
    limit: Duration,
    finish: Option<Finish>,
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
            started: cx.background_executor().now(),
            limit: Duration::from_secs(minutes.saturating_mul(60)),
            finish: None,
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
        cx.notify();
    }

    fn choose_only(&mut self, option: usize, cx: &mut Context<Self>) {
        self.answers[self.current] = BTreeSet::from([option]);
        cx.notify();
    }

    fn toggle(&mut self, option: usize, cx: &mut Context<Self>) {
        let chosen = &mut self.answers[self.current];
        if !chosen.remove(&option) {
            chosen.insert(option);
        }
        cx.notify();
    }

    fn confirm_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unanswered = self.answers.iter().filter(|a| a.is_empty()).count();
        let answer = window.prompt(
            PromptLevel::Info,
            text::CONFIRM_SUBMIT,
            Some(&text::confirm_detail(unanswered)),
            &[
                PromptButton::ok(text::SUBMIT),
                PromptButton::cancel(text::CANCEL),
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

    fn render_score(&self, finish: Finish, cx: &App) -> AnyElement {
        let score = Score::new(&self.bank, &self.answers);
        let theme = cx.theme();
        let color = if score.passed {
            theme.success
        } else {
            theme.danger
        };
        let result = text::result(score.passed);
        let details = text::score(&score);
        let pass_mark = text::pass_mark(self.bank.pass_percent);
        let time_up = (finish == Finish::TimeUp).then_some(text::TIME_UP);
        let mut label = format!("{result}. {details}. {pass_mark}");
        if let Some(time_up) = time_up {
            label = format!("{time_up} {label}");
        }

        div()
            .id("result")
            .role(Role::Status)
            .test_support()
            .aria_label(label)
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_6()
            .child(
                div()
                    .pb_2()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.bank.title.clone()),
            )
            .children(time_up)
            .child(
                div()
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(result),
            )
            .child(details)
            .child(div().text_color(theme.muted_foreground).child(pass_mark))
            .into_any_element()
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
}

impl Render for Exam {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(finish) = self.finish {
            return self.render_score(finish, cx);
        }

        let question = &self.bank.questions[self.current];
        let progress = text::progress(
            self.current + 1,
            self.bank.questions.len(),
            question.multiple,
        );
        let last = self.current + 1 == self.bank.questions.len();
        let muted = cx.theme().muted_foreground;
        let left = self.time_left(cx);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(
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
                            .aria_label(text::time_left(left))
                            .flex_shrink_0()
                            .child(text::clock(left)),
                    ),
            )
            .child(
                div()
                    .id("progress")
                    .role(Role::Status)
                    .test_support()
                    .aria_label(progress.clone())
                    .text_color(muted)
                    .child(progress),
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
                            .label(text::PREVIOUS)
                            .disabled(self.current == 0)
                            .on_click(
                                cx.listener(|this, _, _, cx| this.go_to(this.current - 1, cx)),
                            ),
                    )
                    .child(if last {
                        Button::new("submit")
                            .primary()
                            .label(text::SUBMIT)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.confirm_submit(window, cx)),
                            )
                    } else {
                        Button::new("next").primary().label(text::NEXT).on_click(
                            cx.listener(|this, _, _, cx| this.go_to(this.current + 1, cx)),
                        )
                    }),
            )
            .into_any_element()
    }
}
