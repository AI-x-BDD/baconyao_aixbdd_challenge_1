//! Every piece of interface text, always in both languages.
//! Question bank content never belongs here.

use std::borrow::Cow;
use std::path::Path;
use std::time::Duration;

use crate::bank::Bank;
use crate::score::Score;
use crate::settings::{Appearance, FontSize, Language};

/// Holds both languages, so text already on screen can switch too.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    en: Cow<'static, str>,
    zh: Cow<'static, str>,
}

impl Text {
    pub fn get(&self, language: Language) -> String {
        match language {
            Language::English => self.en.to_string(),
            Language::TraditionalChinese => self.zh.to_string(),
        }
    }
}

const fn fixed(en: &'static str, zh: &'static str) -> Text {
    Text {
        en: Cow::Borrowed(en),
        zh: Cow::Borrowed(zh),
    }
}

fn filled(en: String, zh: String) -> Text {
    Text {
        en: en.into(),
        zh: zh.into(),
    }
}

pub const APP_NAME: &str = "Exam Simulator";
pub const QUIT: Text = fixed("Quit Exam Simulator", "結束 Exam Simulator");

pub const SETTINGS: Text = fixed("Settings", "設定");
pub const FONT_SIZE: Text = fixed("Font size", "字體大小");
pub const APPEARANCE: Text = fixed("Appearance", "外觀");
pub const LANGUAGE: Text = fixed("Language", "語言");

pub fn font_size(size: FontSize) -> Text {
    match size {
        FontSize::Small => fixed("Small", "小"),
        FontSize::Medium => fixed("Medium", "中"),
        FontSize::Large => fixed("Large", "大"),
        FontSize::ExtraLarge => fixed("Extra large", "特大"),
    }
}

pub fn appearance(appearance: Appearance) -> Text {
    match appearance {
        Appearance::System => fixed("System", "跟隨系統"),
        Appearance::Light => fixed("Light", "淺色"),
        Appearance::Dark => fixed("Dark", "深色"),
    }
}

/// Each language names itself, so people can always find their own.
pub fn language(language: Language) -> Text {
    match language {
        Language::English => fixed("English", "English"),
        Language::TraditionalChinese => fixed("繁體中文", "繁體中文"),
    }
}

pub const QUESTION_BANK: Text = fixed("Question bank", "題庫");
pub const IMPORT: Text = fixed("Import JSON…", "匯入 JSON…");
pub const NO_BANK: Text = fixed(
    "No question bank yet. Import a JSON file to begin.",
    "還沒有題庫。請先匯入 JSON 檔案。",
);
pub const START: Text = fixed("Start exam", "開始考試");
pub const RANDOM_ORDER: Text = fixed("Shuffle questions and options", "隨機排列題目和選項");
pub const MINUTES: Text = fixed("Exam time (minutes)", "考試時間（分鐘）");
pub const INVALID_MINUTES: Text = fixed(
    "Enter a whole number of at least 1.",
    "請輸入大於或等於 1 的整數。",
);
pub const TIME_UP: Text = fixed(
    "Time is up. The exam was submitted automatically.",
    "時間到，已自動交卷。",
);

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

pub fn time_left(left: Duration) -> Text {
    let clock = clock(left);
    filled(format!("Time left {clock}"), format!("剩餘時間 {clock}"))
}

pub const PREVIOUS: Text = fixed("Previous", "上一題");
pub const NEXT: Text = fixed("Next", "下一題");
pub const FLAG: Text = fixed("Flag for review", "標記複查");
pub const OVERVIEW: Text = fixed("Overview", "總覽");
pub const BACK: Text = fixed("Back to question", "回到題目");

pub fn overview_summary(unanswered: usize, flagged: usize) -> Text {
    filled(
        format!("{unanswered} unanswered · {flagged} flagged"),
        format!("{unanswered} 題未作答 · {flagged} 題已標記"),
    )
}

pub fn overview_item(number: usize, answered: bool, flagged: bool) -> Text {
    let (en, zh) = if answered {
        ("Answered", "已作答")
    } else {
        ("Unanswered", "未作答")
    };
    let (en_flag, zh_flag) = if flagged {
        (" · Flagged", " · 已標記")
    } else {
        ("", "")
    };
    filled(
        format!("{number} · {en}{en_flag}"),
        format!("{number} · {zh}{zh_flag}"),
    )
}

pub const SUBMIT: Text = fixed("Submit", "交卷");
pub const CANCEL: Text = fixed("Cancel", "取消");
pub const CONFIRM_SUBMIT: Text = fixed("Submit the exam?", "確定要交卷嗎？");

pub fn confirm_detail(unanswered: usize) -> Text {
    let (en, zh) = match unanswered {
        0 => (
            "You answered every question.".to_string(),
            "所有題目都已作答。".to_string(),
        ),
        1 => (
            "1 question is unanswered.".to_string(),
            "還有 1 題未作答。".to_string(),
        ),
        n => (
            format!("{n} questions are unanswered."),
            format!("還有 {n} 題未作答。"),
        ),
    };
    filled(
        format!("{en} You cannot change your answers after submitting."),
        format!("{zh}交卷後不能再修改答案。"),
    )
}

pub fn result(passed: bool) -> Text {
    if passed {
        fixed("Passed", "及格")
    } else {
        fixed("Not passed", "不及格")
    }
}

pub fn score(score: &Score) -> Text {
    let tenths = score.percent_tenths();
    let percent = match tenths % 10 {
        0 => (tenths / 10).to_string(),
        rest => format!("{}.{rest}", tenths / 10),
    };
    let (correct, total) = (score.correct, score.total);
    filled(
        format!("{percent}% · {correct} of {total} correct"),
        format!("{percent}% · 答對 {correct} 題，共 {total} 題"),
    )
}

pub fn pass_mark(percent: f64) -> Text {
    filled(
        format!("Pass mark: {percent}%"),
        format!("及格標準：{percent}%"),
    )
}

pub const EXPLANATION: Text = fixed("Explanation", "解析");
pub const EXPORT: Text = fixed("Export PDF…", "匯出 PDF…");

pub fn reviewed(number: usize, correct: bool, unanswered: bool) -> Text {
    let (en, zh) = match (correct, unanswered) {
        (true, _) => ("Correct", "答對"),
        (false, true) => ("Unanswered", "未作答"),
        (false, false) => ("Incorrect", "答錯"),
    };
    filled(
        format!("Question {number} · {en}"),
        format!("第 {number} 題 · {zh}"),
    )
}

/// `None` for an option that needs no remark.
pub fn option_note(chosen: bool, correct: bool) -> Option<Text> {
    match (chosen, correct) {
        (true, true) => Some(fixed("Your answer, correct", "你的答案，正確")),
        (true, false) => Some(fixed("Your answer, incorrect", "你的答案，錯誤")),
        (false, true) => Some(fixed("Correct answer", "正確答案")),
        (false, false) => None,
    }
}

pub fn exported(path: &Path) -> Text {
    let path = path.display();
    filled(format!("Saved to {path}"), format!("已儲存到 {path}"))
}

pub fn export_failed(error: &str) -> Text {
    filled(
        format!("The PDF was not saved: {error}"),
        format!("PDF 沒有儲存成功：{error}"),
    )
}

pub fn progress(number: usize, total: usize, multiple: bool) -> Text {
    let (en, zh) = if multiple {
        ("Choose all that apply", "複選")
    } else {
        ("Choose one", "單選")
    };
    filled(
        format!("Question {number} of {total} · {en}"),
        format!("第 {number} 題，共 {total} 題 · {zh}"),
    )
}

pub fn bank_summary(bank: &Bank) -> Text {
    let (questions, pass) = (bank.questions.len(), bank.pass_percent);
    filled(
        format!("{} · pass {pass}%", count(questions, "question")),
        format!("{questions} 題 · 及格標準 {pass}%"),
    )
}

pub fn problems_found(problems: usize, file: &str) -> Text {
    filled(
        format!("{} in {file}", count(problems, "problem")),
        format!("{file} 有 {problems} 個問題"),
    )
}

fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

pub fn cannot_read(error: &std::io::Error) -> Text {
    filled(
        format!("Cannot read the file: {error}"),
        format!("無法讀取檔案：{error}"),
    )
}

pub fn invalid_json(error: &serde_json::Error) -> Text {
    filled(
        format!("Not valid JSON: {error}"),
        format!("不是正確的 JSON：{error}"),
    )
}

pub const NOT_UTF8: Text = fixed(
    "The file must use UTF-8 encoding",
    "檔案必須使用 UTF-8 編碼",
);
pub const NOT_AN_OBJECT: Text = fixed("must be an object { … }", "必須是物件 { … }");
pub const BANK_NOT_AN_OBJECT: Text = fixed(
    "The top level must be an object { … }",
    "最外層必須是物件 { … }",
);
pub const DURATION: Text = fixed(
    "durationMinutes must be a whole number greater than 0",
    "durationMinutes 必須是大於 0 的整數",
);
pub const PASS_PERCENT: Text = fixed(
    "passPercent must be a number from 0 to 100",
    "passPercent 必須是 0 到 100 的數字",
);
pub const QUESTIONS: Text = fixed(
    "questions must be a list with at least one question",
    "questions 必須是陣列，而且至少有一題",
);
pub const TYPE: Text = fixed(
    "type must be \"single\" or \"multiple\"",
    "type 必須是 \"single\" 或 \"multiple\"",
);
pub const OPTIONS: Text = fixed(
    "options must be a list of at least two texts",
    "options 必須是陣列，而且至少有兩個文字選項",
);
pub const ANSWER: Text = fixed(
    "answer must be a list of option numbers, such as [1]",
    "answer 必須是選項編號的陣列，例如 [1]",
);
pub const ANSWER_REPEATED: Text = fixed(
    "answer must not repeat an option number",
    "answer 的編號不可重複",
);
pub const ANSWER_SINGLE: Text = fixed(
    "answer must have exactly one number for a single-choice question",
    "answer 在單選題只能有一個編號",
);

pub fn required_text(field: &str) -> Text {
    filled(
        format!("{field} must be text and cannot be blank"),
        format!("{field} 必須是文字，而且不可空白"),
    )
}

pub fn optional_text(field: &str) -> Text {
    filled(
        format!("{field} must be text"),
        format!("{field} 必須是文字"),
    )
}

pub fn answer_range(options: usize) -> Text {
    filled(
        format!("answer must use numbers from 1 to {options} (the first option is 1)"),
        format!("answer 的編號必須在 1 到 {options} 之間（第一個選項是 1）"),
    )
}

pub fn in_question(number: usize, problem: &Text) -> Text {
    filled(
        format!("Question {number}: {}", problem.en),
        format!("第 {number} 題：{}", problem.zh),
    )
}

pub fn duplicate_id(id: &str, first: usize) -> Text {
    filled(
        format!("id \"{id}\" is already used by question {first}"),
        format!("id「{id}」與第 {first} 題重複"),
    )
}
