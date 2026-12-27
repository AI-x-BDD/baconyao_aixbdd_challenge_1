use std::path::{Path, PathBuf};
use std::time::Duration;

use exam_simulator::bank::load;
use exam_simulator::console::Console;
use gpui_kit::component::ActiveTheme;
use gpui_kit::test::{TestQueryExt, TestWindowExt};
use gpui_kit::{AppContext, ElementId, TestAppContext, WindowHandle, base::Root, px};

fn open(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.update(gpui_kit::init);
    cx.add_window(|window, cx| {
        let console = cx.new(|cx| Console::new(window, cx));
        Root::new(console, window, cx)
    })
}

/// Clicks the import button and answers the system file dialog.
fn import(window: WindowHandle<Root>, choice: Option<PathBuf>, cx: &mut TestAppContext) {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click("import", cx);
    })
    .unwrap();
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| choice.map(|path| vec![path]));
    cx.run_until_parked();
}

fn click(window: WindowHandle<Root>, id: impl Into<ElementId>, cx: &mut TestAppContext) {
    let id = id.into();
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.click(id, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn label(
    window: WindowHandle<Root>,
    id: impl Into<ElementId>,
    cx: &mut TestAppContext,
) -> Option<String> {
    let id = id.into();
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window
            .try_find(id)
            .map(|found| found.label().unwrap_or_default().to_string())
    })
    .unwrap()
}

/// Labels of the options chosen on the current question.
fn chosen(window: WindowHandle<Root>, cx: &mut TestAppContext) -> Vec<String> {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        (0..)
            .map_while(|i| window.try_find(("option", i as usize)))
            .filter(|option| option.checked() == Some(true))
            .map(|option| option.label().unwrap().to_string())
            .collect()
    })
    .unwrap()
}

fn status(window: WindowHandle<Root>, cx: &mut TestAppContext) -> String {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        window.find("status").label().unwrap().to_string()
    })
    .unwrap()
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("questions/lpic1-101.json")
}

#[gpui_kit::test]
fn importing_a_bank_shows_its_details(cx: &mut TestAppContext) {
    let window = open(cx);
    assert!(status(window, cx).starts_with("No question bank yet"));

    import(window, Some(sample()), cx);
    assert_eq!(
        status(window, cx),
        "LPIC-1 101 練習題, 10 questions · pass 65%"
    );
}

#[gpui_kit::test]
fn importing_a_broken_bank_shows_where_the_problem_is(cx: &mut TestAppContext) {
    let file = std::env::temp_dir().join(format!("exam-broken-{}.json", std::process::id()));
    let json = std::fs::read_to_string(sample()).unwrap();
    std::fs::write(
        &file,
        json.replacen("\"answer\": [2]", "\"answer\": [9]", 1),
    )
    .unwrap();

    let window = open(cx);
    import(window, Some(file.clone()), cx);
    std::fs::remove_file(&file).unwrap();

    assert_eq!(label(window, "start", cx), None);
    let status = status(window, cx);
    assert!(status.starts_with("1 problem in exam-broken-"), "{status}");
    assert!(
        status.contains("Question 1: answer must use numbers from 1 to 4"),
        "{status}"
    );
}

#[gpui_kit::test]
fn cancelling_the_dialog_keeps_the_current_bank(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    import(window, None, cx);
    assert!(status(window, cx).starts_with("LPIC-1 101"));
}

#[gpui_kit::test]
fn answers_are_kept_while_moving_between_questions(cx: &mut TestAppContext) {
    let window = open(cx);
    assert_eq!(label(window, "start", cx), None);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    assert_eq!(
        label(window, "progress", cx).unwrap(),
        "Question 1 of 10 · Choose one"
    );

    // A single-choice answer replaces the previous one.
    click(window, ("option", 0usize), cx);
    click(window, ("option", 1usize), cx);
    assert_eq!(chosen(window, cx), ["lspci"]);

    for _ in 0..7 {
        click(window, "next", cx);
        assert_eq!(chosen(window, cx), [""; 0]);
    }
    assert_eq!(
        label(window, "progress", cx).unwrap(),
        "Question 8 of 10 · Choose all that apply"
    );
    for option in [0usize, 1, 2, 1] {
        click(window, ("option", option), cx);
    }
    assert_eq!(chosen(window, cx), ["kill", "pkill"]);

    for _ in 0..7 {
        click(window, "previous", cx);
    }
    assert_eq!(chosen(window, cx), ["lspci"]);
}

#[gpui_kit::test]
fn submitting_asks_first_and_then_shows_the_score(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    // Correct answers for questions 1 to 7, then one option too few in question 8.
    for option in [1usize, 0, 2, 3, 1, 2, 0, 0] {
        click(window, ("option", option), cx);
        click(window, "next", cx);
    }
    click(window, "next", cx);

    assert_eq!(label(window, "submit", cx), None);
    click(window, "overview", cx);
    click(window, "submit", cx);
    let (_, detail) = cx.pending_prompt().unwrap();
    assert!(
        detail.starts_with("2 questions are unanswered."),
        "{detail}"
    );
    cx.simulate_prompt_answer("Cancel");
    cx.run_until_parked();
    assert_eq!(label(window, "result", cx), None);

    click(window, "submit", cx);
    cx.simulate_prompt_answer("Submit");
    cx.run_until_parked();
    assert_eq!(
        label(window, "result", cx).unwrap(),
        "Passed. 70% · 7 of 10 correct. Pass mark: 65%"
    );
    // The answers can no longer be changed.
    assert_eq!(label(window, "previous", cx), None);
}

/// Replaces the exam time by typing into the focused input.
fn type_minutes(window: WindowHandle<Root>, minutes: &str, cx: &mut TestAppContext) {
    cx.update_window(window.into(), |_, window, cx| {
        window.render_frame(cx);
        let input = window.find_by_label("Exam time (minutes)").bounds();
        let center = input.center();
        window.drag(center, center, cx);
        window.press("cmd-a", cx);
        window.press("backspace", cx);
        window.input(minutes, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn pass_time(seconds: u64, cx: &mut TestAppContext) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn the_exam_counts_down_from_the_time_in_the_bank(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 15:00");
    pass_time(1, cx);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 14:59");
    pass_time(840, cx);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 0:59");
}

#[gpui_kit::test]
fn the_exam_time_can_be_changed_before_starting(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    for bad in ["0", "", "1.5", "abc"] {
        type_minutes(window, bad, cx);
        assert!(label(window, "invalid-minutes", cx).is_some(), "{bad}");
        click(window, "start", cx);
        assert_eq!(label(window, "time-left", cx), None, "{bad}");
    }
    type_minutes(window, "90", cx);
    assert_eq!(label(window, "invalid-minutes", cx), None);
    click(window, "start", cx);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 1:30:00");
}

#[gpui_kit::test]
fn time_up_submits_even_while_the_confirmation_is_open(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    click(window, ("option", 1usize), cx);
    for _ in 0..9 {
        click(window, "next", cx);
    }
    click(window, "overview", cx);
    click(window, "submit", cx);
    pass_time(15 * 60, cx);

    let expected = "Time is up. The exam was submitted automatically. \
                    Not passed. 10% · 1 of 10 correct. Pass mark: 65%";
    assert_eq!(label(window, "result", cx).unwrap(), expected);
    cx.simulate_prompt_answer("Submit");
    cx.run_until_parked();
    assert_eq!(label(window, "result", cx).unwrap(), expected);
}

#[gpui_kit::test]
fn the_clock_stops_after_submitting(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    for _ in 0..9 {
        click(window, "next", cx);
    }
    click(window, "overview", cx);
    click(window, "submit", cx);
    cx.simulate_prompt_answer("Submit");
    cx.run_until_parked();
    pass_time(15 * 60, cx);
    assert!(
        label(window, "result", cx)
            .unwrap()
            .starts_with("Not passed")
    );
}

#[gpui_kit::test]
fn the_overview_leads_to_unanswered_and_flagged_questions(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    click(window, ("option", 1usize), cx);
    click(window, "next", cx);
    click(window, "flag", cx);
    click(window, "next", cx);
    click(window, ("option", 2usize), cx);
    click(window, "flag", cx);

    click(window, "overview", cx);
    assert_eq!(
        label(window, "overview-summary", cx).unwrap(),
        "8 unanswered · 2 flagged"
    );
    let items: Vec<_> = (0..4usize)
        .map(|i| label(window, ("go-to", i), cx).unwrap())
        .collect();
    assert_eq!(
        items,
        [
            "1 · Answered",
            "2 · Unanswered · Flagged",
            "3 · Answered · Flagged",
            "4 · Unanswered"
        ]
    );
    pass_time(60, cx);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 14:00");

    // Going back keeps the place; choosing a number jumps there.
    click(window, "back", cx);
    assert!(
        label(window, "progress", cx)
            .unwrap()
            .starts_with("Question 3 of 10")
    );
    click(window, "overview", cx);
    click(window, ("go-to", 1usize), cx);
    assert!(
        label(window, "progress", cx)
            .unwrap()
            .starts_with("Question 2 of 10")
    );

    // Unflag it and clear nothing else.
    click(window, "flag", cx);
    click(window, "overview", cx);
    assert_eq!(
        label(window, "overview-summary", cx).unwrap(),
        "8 unanswered · 1 flagged"
    );
}

#[gpui_kit::test]
fn the_review_can_be_exported_as_a_pdf(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    click(window, ("option", 1usize), cx);
    click(window, "overview", cx);
    click(window, "submit", cx);
    cx.simulate_prompt_answer("Submit");
    cx.run_until_parked();
    assert_eq!(
        label(window, ("review", 0usize), cx).unwrap(),
        "Question 1 · Correct"
    );
    assert_eq!(
        label(window, ("review", 9usize), cx).unwrap(),
        "Question 10 · Unanswered"
    );

    // Cancelling the save dialog says nothing.
    click(window, "export", cx);
    cx.simulate_new_path_selection(|_| None);
    cx.run_until_parked();
    assert_eq!(label(window, "exported", cx), None);

    let file = std::env::temp_dir().join(format!("exam-report-{}.pdf", std::process::id()));
    click(window, "export", cx);
    cx.simulate_new_path_selection(|_| Some(file.clone()));
    cx.run_until_parked();
    let message = label(window, "exported", cx).unwrap();
    let pdf = std::fs::read(&file).expect(&message);
    std::fs::remove_file(&file).unwrap();
    assert!(message.starts_with("Saved to "), "{message}");
    assert!(pdf.starts_with(b"%PDF"));
}

#[gpui_kit::test]
fn settings_can_change_during_the_exam(cx: &mut TestAppContext) {
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "start", cx);
    click(window, ("option", 1usize), cx);
    pass_time(60, cx);
    let rem_size = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.render_frame(cx);
            window.rem_size()
        })
        .unwrap()
    };
    assert_eq!(rem_size(cx), px(16.));

    click(window, "settings", cx);
    click(window, ("font-size", 3usize), cx);
    click(window, ("appearance", 2usize), cx);
    assert_eq!(rem_size(cx), px(24.));
    assert!(cx.update(|cx| cx.theme().is_dark()));
    click(window, ("appearance", 1usize), cx);
    assert!(!cx.update(|cx| cx.theme().is_dark()));
    assert_eq!(rem_size(cx), px(24.));

    click(window, "settings", cx);
    assert_eq!(chosen(window, cx), ["lspci"]);
    assert_eq!(label(window, "time-left", cx).unwrap(), "Time left 14:00");
}

#[gpui_kit::test]
fn the_language_switches_the_interface_but_not_the_questions(cx: &mut TestAppContext) {
    let window = open(cx);
    let broken = std::env::temp_dir().join(format!("exam-language-{}.json", std::process::id()));
    std::fs::write(&broken, "[]").unwrap();
    import(window, Some(broken.clone()), cx);
    std::fs::remove_file(&broken).unwrap();
    assert!(status(window, cx).ends_with("The top level must be an object { … }"));

    // Text that is already on screen switches too.
    click(window, "settings", cx);
    click(window, ("language", 1usize), cx);
    assert!(status(window, cx).ends_with("最外層必須是物件 { … }"));

    import(window, Some(sample()), cx);
    assert_eq!(
        status(window, cx),
        "LPIC-1 101 練習題, 10 題 · 及格標準 65%"
    );
    click(window, "start", cx);
    assert_eq!(
        label(window, "progress", cx).unwrap(),
        "第 1 題，共 10 題 · 單選"
    );
    assert_eq!(
        label(window, ("option", 1usize), cx).as_deref(),
        Some("lspci")
    );

    click(window, "overview", cx);
    click(window, "submit", cx);
    let (message, detail) = cx.pending_prompt().unwrap();
    assert_eq!(message, "確定要交卷嗎？");
    assert_eq!(detail, "還有 10 題未作答。交卷後不能再修改答案。");
    cx.simulate_prompt_answer("交卷");
    cx.run_until_parked();
    assert!(label(window, "result", cx).unwrap().starts_with("不及格"));
}

#[gpui_kit::test]
fn a_shuffled_exam_still_scores_the_right_options(cx: &mut TestAppContext) {
    let bank = load(&sample()).unwrap();
    let window = open(cx);
    import(window, Some(sample()), cx);
    click(window, "random-order", cx);
    click(window, "start", cx);

    let mut moved = false;
    for number in 0..bank.questions.len() {
        let mut shown = Vec::new();
        while let Some(option) = label(window, ("option", shown.len()), cx) {
            shown.push(option);
        }
        let question = bank
            .questions
            .iter()
            .find(|q| q.options.len() == shown.len() && q.options.iter().all(|o| shown.contains(o)))
            .unwrap();
        moved |= question.options != shown || question != &bank.questions[number];
        for &i in &question.answer {
            let place = shown.iter().position(|o| o == &question.options[i]);
            click(window, ("option", place.unwrap()), cx);
        }
        if number + 1 < bank.questions.len() {
            click(window, "next", cx);
        }
    }
    assert!(moved);

    click(window, "overview", cx);
    click(window, "submit", cx);
    cx.simulate_prompt_answer("Submit");
    cx.run_until_parked();
    assert_eq!(
        label(window, "result", cx).unwrap(),
        "Passed. 100% · 10 of 10 correct. Pass mark: 65%"
    );
}
