use gpui::*;
use gpui_component::Root;

mod engine;
mod layout;
mod storage;
mod ui;

use ui::app::AppShell;

fn main() {
    let app = gpui_platform::application();

    app.run(|cx| {
        // Initialize gpui-component theme and defaults
        gpui_component::init(cx);

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.0), px(800.0)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("Colemak-DH Typing Tutor".into()),
                ..Default::default()
            }),
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            let app_shell = cx.new(|cx| AppShell::new(window, cx));
            cx.new(|cx| Root::new(app_shell, window, cx))
        })
        .expect("Failed to open window");
    });
}
