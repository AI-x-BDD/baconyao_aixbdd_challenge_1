use std::path::Path;

use exam_simulator::bank::{Bank, Question, load, parse};
use exam_simulator::settings::Language;
use exam_simulator::text::Text;
use serde_json::{Value, json};

fn valid() -> Value {
    json!({
        "title": "測驗", "durationMinutes": 10, "passPercent": 60,
        "questions": [
            {"id": "q1", "type": "single", "text": "一？", "options": ["甲", "乙"], "answer": [1]},
            {"id": "q2", "type": "multiple", "text": "二？", "options": ["甲", "乙", "丙"], "answer": [1, 3]},
        ],
    })
}

fn english(problems: Vec<Text>) -> Vec<String> {
    problems.iter().map(|p| p.get(Language::English)).collect()
}

fn problems(bank: &Value) -> Vec<String> {
    english(parse(bank.to_string().as_bytes()).expect_err(&format!("accepted {bank}")))
}

#[test]
fn sample_bank_is_valid() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("questions/lpic1-101.json");
    assert_eq!(load(&sample).unwrap().questions.len(), 10);
}

#[test]
fn valid_bank_with_or_without_byte_order_mark() {
    let expected = Bank {
        title: "測驗".into(),
        duration_minutes: 10,
        pass_percent: 60.0,
        questions: vec![
            Question {
                text: "一？".into(),
                options: vec!["甲".into(), "乙".into()],
                multiple: false,
                answer: [0].into(),
                explanation: None,
            },
            Question {
                text: "二？".into(),
                options: vec!["甲".into(), "乙".into(), "丙".into()],
                multiple: true,
                answer: [0, 2].into(),
                explanation: None,
            },
        ],
    };
    let json = valid().to_string();
    assert_eq!(parse(json.as_bytes()).as_ref(), Ok(&expected));
    assert_eq!(parse(format!("\u{feff}{json}").as_bytes()), Ok(expected));
}

#[test]
fn unreadable_files() {
    assert!(
        english(load(Path::new("no-such-file.json")).unwrap_err())[0].starts_with("Cannot read")
    );
    assert!(english(parse(b"\"\xff\"").unwrap_err())[0].contains("UTF-8"));
    assert!(english(parse(b"{\n\"title\" \"x\"}").unwrap_err())[0].contains("line 2"));
    assert!(english(parse(b"[]").unwrap_err())[0].contains("top level"));
}

#[test]
fn top_level_problems_name_the_field() {
    for (field, bad) in [
        ("title", json!(" ")),
        ("durationMinutes", json!(0)),
        ("durationMinutes", json!(true)),
        ("durationMinutes", json!(1.5)),
        ("passPercent", json!(101)),
        ("passPercent", json!("60")),
        ("questions", json!([])),
        ("questions", json!(null)),
    ] {
        let mut bank = valid();
        bank[field] = bad;
        let found = problems(&bank);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with(field), "{found:?}");
    }
}

#[test]
fn question_problems_name_the_question_and_field() {
    for (field, bad) in [
        ("id", json!("")),
        ("text", json!(null)),
        ("type", json!("fill")),
        ("type", json!([])),
        ("topic", json!(5)),
        ("explanation", json!(null)),
        ("options", json!(["甲"])),
        ("options", json!(["甲", 2])),
        ("answer", json!(1)),
        ("answer", json!([])),
        ("answer", json!([0])),
        ("answer", json!([4])),
        ("answer", json!([-1])),
        ("answer", json!([true])),
        ("answer", json!([1, 1])),
    ] {
        let mut bank = valid();
        bank["questions"][1][field] = bad;
        let found = problems(&bank);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(&format!("Question 2: {field}")),
            "{found:?}"
        );
    }
}

#[test]
fn single_choice_needs_exactly_one_answer() {
    let mut bank = valid();
    bank["questions"][0]["answer"] = json!([1, 2]);
    assert!(problems(&bank)[0].contains("exactly one"));
}

#[test]
fn question_that_is_not_an_object() {
    let mut bank = valid();
    bank["questions"][0] = json!("一？");
    assert_eq!(problems(&bank), ["Question 1: must be an object { … }"]);
}

#[test]
fn duplicate_id() {
    let mut bank = valid();
    bank["questions"][1]["id"] = json!("q1");
    assert_eq!(
        problems(&bank),
        ["Question 2: id \"q1\" is already used by question 1"]
    );
}

#[test]
fn reports_every_problem_at_once() {
    let mut bank = valid();
    bank["title"] = json!("");
    bank["questions"][0]["text"] = json!("");
    bank["questions"][1]["answer"] = json!([9]);
    assert_eq!(problems(&bank).len(), 3);
}
