//! The exam screen: one question at a time, with answers kept while moving.

use std::collections::BTreeSet;
use std::rc::Rc;

use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, button::*, checkbox::Checkbox, radio::*,
    scroll::ScrollableElement as _,
};
use gpui_kit::{prelude::*, *};

use crate::bank::Bank;
use crate::text;

/// Emitted when the person leaves the exam.
pub struct Exit;

pub struct Exam {
    bank: Rc<Bank>,
    current: usize,
    /// Chosen option indexes for each question.
    answers: Vec<BTreeSet<usize>>,
}

impl EventEmitter<Exit> for Exam {}

impl Exam {
    pub fn new(bank: Rc<Bank>) -> Self {
        let answers = vec![BTreeSet::new(); bank.questions.len()];
        Self {
            bank,
            current: 0,
            answers,
        }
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
        let question = &self.bank.questions[self.current];
        let progress = text::progress(
            self.current + 1,
            self.bank.questions.len(),
            question.multiple,
        );
        let last = self.current + 1 == self.bank.questions.len();
        let muted = cx.theme().muted_foreground;

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .child(
                div()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.bank.title.clone()),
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
            .when(last, |this| {
                this.child(div().text_color(muted).child(text::ANSWERS_NOT_KEPT))
            })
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
                        Button::new("exit")
                            .label(text::BACK_TO_START)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Exit)))
                    } else {
                        Button::new("next").primary().label(text::NEXT).on_click(
                            cx.listener(|this, _, _, cx| this.go_to(this.current + 1, cx)),
                        )
                    }),
            )
    }
}
