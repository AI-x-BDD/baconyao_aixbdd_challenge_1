use std::path::Path;

use exam_simulator::bank;
use exam_simulator::report::Report;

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
    let report = Report::new(&bank, &answers, false);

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

    let notes = |i: usize| -> Vec<_> { report.questions[i].options.iter().map(|o| o.1).collect() };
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
    let report = Report::new(&sample(), &vec![[].into(); 10], true);
    let error = report
        .save(Path::new("/no-such-folder/report.pdf"))
        .unwrap_err();
    assert!(error.contains("No such file or directory"), "{error}");
}
