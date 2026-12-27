//! Every piece of interface text. Question bank content never belongs here.

use std::path::Path;
use std::time::Duration;

use crate::bank::Bank;
use crate::score::Score;
use crate::settings::{Appearance, FontSize};

pub const APP_NAME: &str = "Exam Simulator";
pub const QUIT: &str = "Quit Exam Simulator";
pub const SETTINGS: &str = "Settings";
pub const FONT_SIZE: &str = "Font size";
pub const APPEARANCE: &str = "Appearance";

pub fn font_size(size: FontSize) -> &'static str {
    match size {
        FontSize::Small => "Small",
        FontSize::Medium => "Medium",
        FontSize::Large => "Large",
        FontSize::ExtraLarge => "Extra large",
    }
}

pub fn appearance(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::System => "System",
        Appearance::Light => "Light",
        Appearance::Dark => "Dark",
    }
}

pub const QUESTION_BANK: &str = "Question bank";
pub const IMPORT: &str = "Import JSON…";
pub const NO_BANK: &str = "No question bank yet. Import a JSON file to begin.";
pub const START: &str = "Start exam";
pub const MINUTES: &str = "Exam time (minutes)";
pub const INVALID_MINUTES: &str = "Enter a whole number of at least 1.";
pub const TIME_UP: &str = "Time is up. The exam was submitted automatically.";

/// Rounds up, so the clock shows 0:00 only when no time is left.
pub fn clock(left: Duration) -> String {
    let seconds = left.as_secs() + u64::from(left.subsec_nanos() > 0);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub fn time_left(left: Duration) -> String {
    format!("Time left {}", clock(left))
}

pub const PREVIOUS: &str = "Previous";
pub const NEXT: &str = "Next";
pub const FLAG: &str = "Flag for review";
pub const OVERVIEW: &str = "Overview";
pub const BACK: &str = "Back to question";

pub fn overview_summary(unanswered: usize, flagged: usize) -> String {
    format!("{unanswered} unanswered · {flagged} flagged")
}

pub fn overview_item(number: usize, answered: bool, flagged: bool) -> String {
    let answered = if answered { "Answered" } else { "Unanswered" };
    let flagged = if flagged { " · Flagged" } else { "" };
    format!("{number} · {answered}{flagged}")
}

pub const SUBMIT: &str = "Submit";
pub const CANCEL: &str = "Cancel";
pub const CONFIRM_SUBMIT: &str = "Submit the exam?";

pub fn confirm_detail(unanswered: usize) -> String {
    let unanswered = match unanswered {
        0 => "You answered every question.".to_string(),
        1 => "1 question is unanswered.".to_string(),
        n => format!("{n} questions are unanswered."),
    };
    format!("{unanswered} You cannot change your answers after submitting.")
}

pub fn result(passed: bool) -> &'static str {
    if passed { "Passed" } else { "Not passed" }
}

pub fn score(score: &Score) -> String {
    let tenths = score.percent_tenths();
    let percent = match tenths % 10 {
        0 => (tenths / 10).to_string(),
        rest => format!("{}.{rest}", tenths / 10),
    };
    format!("{percent}% · {} of {} correct", score.correct, score.total)
}

pub const EXPLANATION: &str = "Explanation";
pub const EXPORT: &str = "Export PDF…";

pub fn reviewed(number: usize, correct: bool, unanswered: bool) -> String {
    let outcome = match (correct, unanswered) {
        (true, _) => "Correct",
        (false, true) => "Unanswered",
        (false, false) => "Incorrect",
    };
    format!("Question {number} · {outcome}")
}

pub fn option_note(chosen: bool, correct: bool) -> &'static str {
    match (chosen, correct) {
        (true, true) => "Your answer, correct",
        (true, false) => "Your answer, incorrect",
        (false, true) => "Correct answer",
        (false, false) => "",
    }
}

pub fn exported(path: &Path) -> String {
    format!("Saved to {}", path.display())
}

pub fn export_failed(error: &str) -> String {
    format!("The PDF was not saved: {error}")
}

pub fn pass_mark(percent: f64) -> String {
    format!("Pass mark: {percent}%")
}

pub fn progress(number: usize, total: usize, multiple: bool) -> String {
    let kind = if multiple {
        "Choose all that apply"
    } else {
        "Choose one"
    };
    format!("Question {number} of {total} · {kind}")
}

pub fn bank_summary(bank: &Bank) -> String {
    format!(
        "{} · pass {}%",
        count(bank.questions.len(), "question"),
        bank.pass_percent
    )
}

pub fn problems_found(count_: usize, file: &str) -> String {
    format!("{} in {file}", count(count_, "problem"))
}

fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

pub fn cannot_read(error: &std::io::Error) -> String {
    format!("Cannot read the file: {error}")
}
pub const NOT_UTF8: &str = "The file must use UTF-8 encoding";
pub fn invalid_json(error: &serde_json::Error) -> String {
    format!("Not valid JSON: {error}")
}
pub const NOT_AN_OBJECT: &str = "must be an object { … }";
pub const BANK_NOT_AN_OBJECT: &str = "The top level must be an object { … }";
pub const DURATION: &str = "durationMinutes must be a whole number greater than 0";
pub const PASS_PERCENT: &str = "passPercent must be a number from 0 to 100";
pub const QUESTIONS: &str = "questions must be a list with at least one question";
pub const TYPE: &str = "type must be \"single\" or \"multiple\"";
pub const OPTIONS: &str = "options must be a list of at least two texts";
pub const ANSWER: &str = "answer must be a list of option numbers, such as [1]";
pub const ANSWER_REPEATED: &str = "answer must not repeat an option number";
pub const ANSWER_SINGLE: &str = "answer must have exactly one number for a single-choice question";

pub fn required_text(field: &str) -> String {
    format!("{field} must be text and cannot be blank")
}
pub fn optional_text(field: &str) -> String {
    format!("{field} must be text")
}
pub fn answer_range(options: usize) -> String {
    format!("answer must use numbers from 1 to {options} (the first option is 1)")
}
pub fn in_question(number: usize, problem: &str) -> String {
    format!("Question {number}: {problem}")
}
pub fn duplicate_id(id: &str, first: usize) -> String {
    format!("id \"{id}\" is already used by question {first}")
}
