use gpui::*;

use crate::layout::{LogicalLayoutKind, PhysicalLayoutKind};

/// The active mode in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Lesson,
    Drill,
    FreeTyping,
}

/// Root application state
pub struct AppShell {
    mode: AppMode,
    physical_layout: PhysicalLayoutKind,
    logical_layout: LogicalLayoutKind,
    /// Whether the OS is set to QWERTY (so we need to translate keys)
    os_is_qwerty: bool,
}

impl AppShell {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            mode: AppMode::Lesson,
            physical_layout: PhysicalLayoutKind::StandardAnsi,
            logical_layout: LogicalLayoutKind::ColemakDh,
            os_is_qwerty: true,
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mode_label = match self.mode {
            AppMode::Lesson => "Lesson Mode",
            AppMode::Drill => "Drill Mode",
            AppMode::FreeTyping => "Free Typing",
        };

        let layout_label = match self.physical_layout {
            PhysicalLayoutKind::StandardAnsi => "Standard ANSI",
            PhysicalLayoutKind::Kinesis360Pro => "Kinesis 360 Pro",
        };

        let translation_label = if self.os_is_qwerty {
            "QWERTY → Colemak-DH (translating)"
        } else {
            "Colemak-DH (native)"
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(gpui::rgb(0x1e1e2e))
            .text_color(gpui::rgb(0xcdd6f4))
            .child(
                // Header bar
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .bg(gpui::rgb(0x181825))
                    .border_b_1()
                    .border_color(gpui::rgb(0x313244))
                    .child(
                        div()
                            .text_xl()
                            .child("Colemak-DH Typing Tutor")
                    )
                    .child(
                        div()
                            .flex()
                            .gap_4()
                            .child(div().child(mode_label))
                            .child(div().text_color(gpui::rgb(0x6c7086)).child("|"))
                            .child(div().child(layout_label))
                            .child(div().text_color(gpui::rgb(0x6c7086)).child("|"))
                            .child(div().text_sm().text_color(gpui::rgb(0xa6adc8)).child(translation_label))
                    )
            )
            .child(
                // Main content area
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(
                        div()
                            .text_xl()
                            .text_color(gpui::rgb(0x89b4fa))
                            .child("Welcome to the Colemak-DH Typing Tutor")
                    )
                    .child(
                        div()
                            .text_color(gpui::rgb(0xa6adc8))
                            .child("Press any key to begin...")
                    )
            )
    }
}
