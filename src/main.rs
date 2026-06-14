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

/// Ensure display server environment variables are set.
///
/// On Linux, GPUI requires either WAYLAND_DISPLAY or DISPLAY to be set.
/// If neither is present, we probe for common sockets and set the variable
/// so that GPUI can connect without the user having to export it manually.
fn ensure_display_env() {
    #[cfg(target_os = "linux")]
    {
        // Already configured — nothing to do.
        if std::env::var("WAYLAND_DISPLAY").ok().filter(|v| !v.is_empty()).is_some()
            || std::env::var("DISPLAY").ok().filter(|v| !v.is_empty()).is_some()
        {
            return;
        }

        // Try Wayland first (the more modern protocol).
        if let Some(wayland) = detect_wayland_socket() {
            // SAFETY: called at the very start of main, before any other threads
            // are spawned, so there are no concurrent readers of the environment.
            unsafe { std::env::set_var("WAYLAND_DISPLAY", &wayland) };
            return;
        }

        // Fall back to X11.
        if probe_x11_display() {
            // SAFETY: same as above — single-threaded at this point.
            unsafe { std::env::set_var("DISPLAY", ":0") };
        }
    }

    // macOS and Windows handle display server connections internally —
    // no environment variables needed.
    #[cfg(not(target_os = "linux"))]
    {}
}

/// Look for a Wayland compositor socket in `$XDG_RUNTIME_DIR`.
#[cfg(target_os = "linux")]
fn detect_wayland_socket() -> Option<String> {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let dir = std::path::Path::new(&runtime_dir);

    // Check the conventional names first, then scan for any wayland-* socket.
    for name in &["wayland-0", "wayland-1"] {
        if dir.join(name).exists() {
            return Some(name.to_string());
        }
    }

    // Scan for non-standard compositor socket names (e.g. sway, river).
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let fname = fname.to_string_lossy();
            if fname.starts_with("wayland-") && !fname.ends_with(".lock") {
                return Some(fname.into_owned());
            }
        }
    }
    None
}

/// Check whether an X11 server is likely running on the default display.
#[cfg(target_os = "linux")]
fn probe_x11_display() -> bool {
    // The X11 socket for display :0 lives here.
    std::path::Path::new("/tmp/.X11-unix/X0").exists()
}

fn main() {
    ensure_display_env();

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

        // Load fonts
        let fonts = vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Regular.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Bold.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-Italic.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/Quantico-BoldItalic.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/AnonymousPro-Regular.ttf") as &[u8]),
            Cow::Borrowed(include_bytes!("../assets/fonts/AnonymousPro-Bold.ttf") as &[u8]),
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
