use std::borrow::Cow;

use gpui::*;
use gpui_component::Root;
use gpui_component::TitleBar;

mod engine;
mod layout;
mod storage;
mod ui;

use storage::sqlite::SqliteStore;
use ui::app::AppShell;

fn main() {
    // Create tokio runtime for async storage operations
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create tokio runtime");

    // Initialize SQLite database
    let store = rt.block_on(async {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let data_dir = std::path::PathBuf::from(home).join(".local/share/typing-tutor");
        std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");
        let db_url = format!("sqlite:{}", data_dir.join("data.db").display());
        SqliteStore::new(&db_url)
            .await
            .expect("Failed to initialize database")
    });

    let app = gpui_platform::application();

    app.run(move |cx| {
        // Initialize gpui-component theme and defaults
        gpui_component::init(cx);
        gpui_component::theme::Theme::change(gpui_component::theme::ThemeMode::Dark, None, cx);

        // Load Quantico font
        let fonts = vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Regular.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Bold.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Italic.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-BoldItalic.ttf") as &[u8]),
        ];
        cx.text_system()
            .add_fonts(fonts)
            .expect("Failed to load Quantico font");

        // Set Quantico as the app font
        let theme = gpui_component::theme::Theme::global_mut(cx);
        theme.font_family = "Quantico".into();

        let mut titlebar_options = TitleBar::title_bar_options();
        titlebar_options.title = Some("Colemak-DH Typing Tutor".into());

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.0), px(800.0)),
                cx,
            ))),
            titlebar: Some(titlebar_options),
            ..Default::default()
        };

        cx.open_window(window_options, |window, cx| {
            let app_shell = cx.new(|cx| AppShell::new(window, cx, store, rt));
            cx.new(|cx| Root::new(app_shell, window, cx))
        })
        .expect("Failed to open window");
    });
}
