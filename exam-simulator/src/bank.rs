//! Loads a JSON question bank and reports every problem at once.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use crate::text::{self, Text};

#[derive(Debug, PartialEq)]
pub struct Bank {
    pub title: String,
    pub duration_minutes: u64,
    pub pass_percent: f64,
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub text: String,
    pub options: Vec<String>,
    pub multiple: bool,
    /// Indexes into `options`; the file counts from 1.
    pub answer: BTreeSet<usize>,
    pub explanation: Option<String>,
}

impl Bank {
    /// The same bank with its questions, and the options of each, in random order.
    pub fn shuffled(&self, rng: &mut fastrand::Rng) -> Self {
        let mut questions: Vec<_> = self.questions.iter().map(|q| q.shuffled(rng)).collect();
        rng.shuffle(&mut questions);
        Self {
            title: self.title.clone(),
            questions,
            ..*self
        }
    }
}

impl Question {
    fn shuffled(&self, rng: &mut fastrand::Rng) -> Self {
        let mut order: Vec<usize> = (0..self.options.len()).collect();
        rng.shuffle(&mut order);
        Self {
            options: order.iter().map(|&old| self.options[old].clone()).collect(),
            // The answer follows its options to their new places.
            answer: (0..order.len())
                .filter(|&new| self.answer.contains(&order[new]))
                .collect(),
            ..self.clone()
        }
    }
}

pub fn load(path: &Path) -> Result<Bank, Vec<Text>> {
    let bytes = std::fs::read(path).map_err(|e| vec![text::cannot_read(&e)])?;
    parse(&bytes)
}

pub fn parse(bytes: &[u8]) -> Result<Bank, Vec<Text>> {
    let json = std::str::from_utf8(bytes).map_err(|_| vec![text::NOT_UTF8])?;
    // Some Windows editors put a byte order mark at the start of UTF-8 files.
    let json = json.strip_prefix('\u{feff}').unwrap_or(json);
    let value: Value = serde_json::from_str(json).map_err(|e| vec![text::invalid_json(&e)])?;
    if !value.is_object() {
        return Err(vec![text::BANK_NOT_AN_OBJECT]);
    }

    let mut problems = Vec::new();
    let title = filled_text(&value["title"]);
    if title.is_none() {
        problems.push(text::required_text("title"));
    }
    let duration = value["durationMinutes"].as_u64().filter(|&m| m > 0);
    if duration.is_none() {
        problems.push(text::DURATION);
    }
    let pass = value["passPercent"]
        .as_f64()
        .filter(|p| (0.0..=100.0).contains(p));
    if pass.is_none() {
        problems.push(text::PASS_PERCENT);
    }
    let questions = value["questions"].as_array().filter(|q| !q.is_empty());
    match questions {
        Some(questions) => problems.extend(check_questions(questions)),
        None => problems.push(text::QUESTIONS),
    }

    match (title, duration, pass, questions) {
        (Some(title), Some(duration_minutes), Some(pass_percent), Some(questions))
            if problems.is_empty() =>
        {
            Ok(Bank {
                title: title.to_string(),
                duration_minutes,
                pass_percent,
                questions: questions.iter().map(to_question).collect(),
            })
        }
        _ => Err(problems),
    }
}

/// Only for questions that passed `check_question`.
fn to_question(question: &Value) -> Question {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    Question {
        text: text(&question["text"]),
        options: question["options"]
            .as_array()
            .into_iter()
            .flatten()
            .map(text)
            .collect(),
        multiple: question["type"] == "multiple",
        answer: question["answer"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
            .map(|n| n as usize - 1)
            .collect(),
        explanation: filled_text(&question["explanation"]).map(Into::into),
    }
}

fn filled_text(value: &Value) -> Option<&str> {
    value.as_str().filter(|s| !s.trim().is_empty())
}

fn check_questions(questions: &[Value]) -> Vec<Text> {
    let mut problems = Vec::new();
    let mut first_use = HashMap::new();
    for (number, question) in (1..).zip(questions) {
        let mut found = check_question(question);
        if let Some(id) = filled_text(&question["id"]) {
            let first = *first_use.entry(id).or_insert(number);
            if first != number {
                found.push(text::duplicate_id(id, first));
            }
        }
        problems.extend(found.iter().map(|p| text::in_question(number, p)));
    }
    problems
}

fn check_question(question: &Value) -> Vec<Text> {
    let Some(fields) = question.as_object() else {
        return vec![text::NOT_AN_OBJECT];
    };
    let mut problems = Vec::new();
    for field in ["id", "text"] {
        if filled_text(&question[field]).is_none() {
            problems.push(text::required_text(field));
        }
    }
    for field in ["topic", "explanation"] {
        if fields.get(field).is_some_and(|v| !v.is_string()) {
            problems.push(text::optional_text(field));
        }
    }
    let kind = question["type"].as_str();
    if !matches!(kind, Some("single" | "multiple")) {
        problems.push(text::TYPE);
    }

    let options = question["options"]
        .as_array()
        .filter(|o| o.len() >= 2 && o.iter().all(|v| filled_text(v).is_some()));
    let Some(options) = options else {
        // The answer cannot be checked without valid options.
        problems.push(text::OPTIONS);
        return problems;
    };
    let answer: Option<Vec<i64>> = question["answer"]
        .as_array()
        .filter(|a| !a.is_empty())
        .and_then(|a| a.iter().map(Value::as_i64).collect());
    match answer {
        None => problems.push(text::ANSWER),
        Some(a) if a.iter().any(|&n| n < 1 || n > options.len() as i64) => {
            problems.push(text::answer_range(options.len()));
        }
        Some(a) if a.iter().collect::<HashSet<_>>().len() != a.len() => {
            problems.push(text::ANSWER_REPEATED);
        }
        Some(a) if kind == Some("single") && a.len() != 1 => {
            problems.push(text::ANSWER_SINGLE);
        }
        Some(_) => {}
    }
    problems
}
