//! What people see after an exam, on screen and in the exported PDF.

use std::collections::BTreeSet;
use std::path::Path;

use typst::foundations::{Array, Dict, IntoValue, Value};
use typst_as_lib::TypstEngine;

use crate::bank::Bank;
use crate::score::Score;
use crate::settings::Language;
use crate::text;

/// Latin text, Chinese, then a wide fallback for other scripts. All ship with macOS.
const FONTS: [&str; 3] = [
    "/System/Library/Fonts/HelveticaNeue.ttc",
    "/System/Library/Fonts/STHeiti Medium.ttc",
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
];

pub struct Report {
    pub title: String,
    pub passed: bool,
    pub result: String,
    pub time_up: Option<String>,
    pub score: String,
    pub pass_mark: String,
    pub explanation_label: String,
    pub questions: Vec<Reviewed>,
}

pub struct Reviewed {
    pub correct: bool,
    pub heading: String,
    pub text: String,
    /// Each option with a note about the person's choice.
    pub options: Vec<(String, Option<String>)>,
    pub explanation: Option<String>,
}

impl Report {
    pub fn new(
        bank: &Bank,
        answers: &[BTreeSet<usize>],
        time_up: bool,
        language: Language,
    ) -> Self {
        let score = Score::new(bank, answers);
        let questions = (1..).zip(bank.questions.iter().zip(answers));
        Self {
            title: bank.title.clone(),
            passed: score.passed,
            result: text::result(score.passed).get(language),
            time_up: time_up.then(|| text::TIME_UP.get(language)),
            score: text::score(&score).get(language),
            pass_mark: text::pass_mark(bank.pass_percent).get(language),
            explanation_label: text::EXPLANATION.get(language),
            questions: questions
                .map(|(number, (question, chosen))| {
                    let correct = question.answer == *chosen;
                    let options = question.options.iter().enumerate();
                    Reviewed {
                        correct,
                        heading: text::reviewed(number, correct, chosen.is_empty()).get(language),
                        text: question.text.clone(),
                        options: options
                            .map(|(i, option)| {
                                let note = text::option_note(
                                    chosen.contains(&i),
                                    question.answer.contains(&i),
                                );
                                (option.clone(), note.map(|note| note.get(language)))
                            })
                            .collect(),
                        explanation: question.explanation.clone(),
                    }
                })
                .collect(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        std::fs::write(path, self.pdf()?).map_err(|e| e.to_string())
    }

    pub fn pdf(&self) -> Result<Vec<u8>, String> {
        let fonts = FONTS
            .iter()
            .map(|font| std::fs::read(font).map_err(|e| format!("{font}: {e}")))
            .collect::<Result<Vec<_>, _>>()?;
        let engine = TypstEngine::builder()
            .main_file(include_str!("report.typ"))
            .fonts(fonts)
            .build();
        let document = engine
            .compile_with_input(self.inputs())
            .output
            .map_err(|e| e.to_string())?;
        typst_pdf::pdf(&document, &Default::default()).map_err(|e| format!("{e:?}"))
    }

    /// Passed as values, not markup, so characters such as # and * stay as written.
    fn inputs(&self) -> Dict {
        let questions: Array = self
            .questions
            .iter()
            .map(|question| {
                let options: Array = question
                    .options
                    .iter()
                    .map(|(option, note)| {
                        dict([
                            ("text", option.as_str().into_value()),
                            ("note", note.as_deref().unwrap_or_default().into_value()),
                        ])
                    })
                    .collect();
                dict([
                    ("correct", question.correct.into_value()),
                    ("heading", question.heading.as_str().into_value()),
                    ("text", question.text.as_str().into_value()),
                    ("options", options.into_value()),
                    (
                        "explanation",
                        question
                            .explanation
                            .as_deref()
                            .unwrap_or_default()
                            .into_value(),
                    ),
                ])
            })
            .collect();
        let time_up = self.time_up.as_deref().unwrap_or_default();
        [
            ("title", self.title.as_str().into_value()),
            ("passed", self.passed.into_value()),
            ("result", self.result.as_str().into_value()),
            ("time_up", time_up.into_value()),
            ("score", self.score.as_str().into_value()),
            ("pass_mark", self.pass_mark.as_str().into_value()),
            (
                "explanation_label",
                self.explanation_label.as_str().into_value(),
            ),
            ("questions", questions.into_value()),
        ]
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect()
    }
}

fn dict<const N: usize>(entries: [(&str, Value); N]) -> Value {
    let dict: Dict = entries
        .into_iter()
        .map(|(key, value)| (key.into(), value))
        .collect();
    dict.into_value()
}
