use std::path::{Path, PathBuf};

use exam_simulator::console::Console;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, ElementId, TestAppContext, WindowHandle, base::Root};

fn open(cx: &mut TestAppContext) -> WindowHandle<Root> {
    cx.update(gpui_kit::init);
    cx.add_window(|window, cx| {
        let console = cx.new(|_| Console::default());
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

fn label(window: WindowHandle<Root>, id: &'static str, cx: &mut TestAppContext) -> Option<String> {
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
        "LPIC-1 101 練習題, 10 questions · 15 min · pass 65%"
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
        assert_eq!(label(window, "submit", cx), None);
        click(window, ("option", option), cx);
        click(window, "next", cx);
    }
    click(window, "next", cx);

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
