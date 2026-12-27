use std::path::Path;

use exam_simulator::bank;
use exam_simulator::report::Report;
use exam_simulator::settings::Language;

fn sample() -> bank::Bank {
    bank::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("questions/lpic1-101.json")).unwrap()
}

#[test]
fn shows_the_choice_the_answer_and_the_explanation() {
    let bank = sample();
    // Right, wrong, then nothing answered; question 8 has one option too few.
    let mut answers = vec![[].into(); 10];
    answers[0] = [1].into();
    answers[1] = [2].into();
    answers[7] = [0].into();
    let report = Report::new(&bank, &answers, false, Language::English);

    let headings: Vec<_> = report
        .questions
        .iter()
        .map(|q| q.heading.as_str())
        .collect();
    assert_eq!(
        headings[..3],
        [
            "Question 1 · Correct",
            "Question 2 · Incorrect",
            "Question 3 · Unanswered"
        ]
    );
    assert_eq!(headings[7], "Question 8 · Incorrect");

    let notes = |i: usize| -> Vec<&str> {
        report.questions[i]
            .options
            .iter()
            .map(|o| o.1.as_deref().unwrap_or_default())
            .collect()
    };
    assert_eq!(notes(0), ["", "Your answer, correct", "", ""]);
    assert_eq!(
        notes(1),
        ["Correct answer", "", "Your answer, incorrect", ""]
    );
    assert_eq!(notes(7), ["Your answer, correct", "", "Correct answer", ""]);
    let explanation = report.questions[0].explanation.as_deref().unwrap();
    assert!(explanation.starts_with("lspci 列出 PCI 裝置"));
}

#[test]
fn saving_to_an_impossible_place_reports_the_reason() {
    let report = Report::new(&sample(), &vec![[].into(); 10], true, Language::English);
    let error = report
        .save(Path::new("/no-such-folder/report.pdf"))
        .unwrap_err();
    assert!(error.contains("No such file or directory"), "{error}");
}

#[test]
fn changing_the_language_leaves_the_question_bank_as_written() {
    let bank = sample();
    let answers = vec![[1].into(); 10];
    let english = Report::new(&bank, &answers, true, Language::English);
    let chinese = Report::new(&bank, &answers, true, Language::TraditionalChinese);

    assert_eq!(chinese.result, "不及格");
    assert_eq!(chinese.questions[0].heading, "第 1 題 · 答對");
    assert_eq!(
        chinese.questions[0].options[1].1.as_deref(),
        Some("你的答案，正確")
    );

    assert_eq!(chinese.title, english.title);
    for (chinese, english) in chinese.questions.iter().zip(&english.questions) {
        assert_eq!(chinese.text, english.text);
        assert_eq!(chinese.explanation, english.explanation);
        assert!(
            chinese
                .options
                .iter()
                .zip(&english.options)
                .all(|(c, e)| c.0 == e.0)
        );
    }
}
