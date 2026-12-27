use std::collections::BTreeSet;

use crate::bank::Bank;

pub struct Score {
    pub correct: usize,
    pub total: usize,
    pub passed: bool,
}

impl Score {
    /// A question counts only when the chosen options match the answer exactly.
    pub fn new(bank: &Bank, answers: &[BTreeSet<usize>]) -> Self {
        let total = bank.questions.len();
        let correct = bank
            .questions
            .iter()
            .zip(answers)
            .filter(|(question, chosen)| question.answer == **chosen)
            .count();
        Self {
            correct,
            total,
            passed: correct as f64 * 100.0 >= bank.pass_percent * total as f64,
        }
    }

    /// Percent correct in tenths, rounded down so a fail never looks like a pass.
    pub fn percent_tenths(&self) -> usize {
        self.correct * 1000 / self.total
    }
}
