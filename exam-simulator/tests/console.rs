use std::path::{Path, PathBuf};

use exam_simulator::console::Console;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, TestAppContext, WindowHandle, base::Root};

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
