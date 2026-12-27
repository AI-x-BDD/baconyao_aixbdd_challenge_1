use std::collections::BTreeSet;

use exam_simulator::bank::{Bank, Question};
use exam_simulator::score::Score;
use exam_simulator::settings::Language;
use exam_simulator::text;

/// A bank whose questions all have the answer A and C.
fn bank(questions: usize, pass_percent: f64) -> Bank {
    let question = || Question {
        text: "?".into(),
        options: vec!["A".into(), "B".into(), "C".into()],
        multiple: true,
        answer: [0, 2].into(),
        explanation: None,
    };
    Bank {
        title: "Test".into(),
        duration_minutes: 1,
        pass_percent,
        questions: (0..questions).map(|_| question()).collect(),
    }
}

fn score(correct: usize, total: usize, pass_percent: f64) -> Score {
    let mut answers = vec![BTreeSet::from([0, 2]); correct];
    answers.resize(total, BTreeSet::new());
    Score::new(&bank(total, pass_percent), &answers)
}

#[test]
fn multiple_choice_counts_only_when_fully_correct() {
    let answers: [&[usize]; 5] = [&[0, 2], &[0], &[0, 1, 2], &[0, 1], &[]];
    let answers = answers.map(|chosen| chosen.iter().copied().collect());
    assert_eq!(Score::new(&bank(5, 50.0), &answers).correct, 1);
}

#[test]
fn reaching_the_pass_mark_exactly_passes() {
    assert!(score(13, 20, 65.0).passed);
    assert!(!score(12, 20, 65.0).passed);
    assert!(score(0, 3, 0.0).passed);
    assert!(score(3, 3, 100.0).passed);
}

#[test]
fn a_near_miss_does_not_look_like_a_pass() {
    // 1299 of 2000 is 64.95%, which would round up to 65%.
    let near = score(1299, 2000, 65.0);
    assert!(!near.passed);
    assert_eq!(
        text::score(&near).get(Language::English),
        "64.9% · 1299 of 2000 correct"
    );
    assert_eq!(
        text::score(&score(2, 3, 65.0)).get(Language::English),
        "66.6% · 2 of 3 correct"
    );
}
