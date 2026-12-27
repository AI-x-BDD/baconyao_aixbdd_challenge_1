use exam_simulator::{
    console::Console,
    settings::{Language, Settings},
    text,
};
use gpui_kit::{component::Theme, *};

actions!(exam_simulator, [Quit]);

fn set_menus(cx: &mut App) {
    let quit = text::QUIT.get(Language::get(cx));
    cx.set_menus([Menu::new(text::APP_NAME).items([MenuItem::action(quit, Quit)])]);
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            let file = std::env::home_dir()
                .unwrap_or_default()
                .join("Library/Application Support/Exam Simulator/settings.json");
            Settings::load(&file).apply(cx);
            set_menus(cx);
            cx.observe_global::<Settings>(move |cx| {
                set_menus(cx);
                if let Err(error) = Settings::get(cx).save(&file) {
                    eprintln!("cannot save {}: {error}", file.display());
                }
            })
            .detach();

            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.on_window_closed(|cx, _| cx.quit()).detach();

            let bounds = Bounds::centered(None, size(px(900.), px(680.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(text::APP_NAME.into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                window
                    .observe_window_appearance(|window, cx| {
                        Theme::sync_system_appearance(Some(window), cx)
                    })
                    .detach();
                cx.new(|cx| Console::new(window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
