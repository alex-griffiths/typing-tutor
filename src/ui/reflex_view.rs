use gpui::*;

use crate::ui::theme::Theme;

const CHAR_FONT: &str = "Anonymous Pro";

/// Display state for the reflex mode.
pub enum ReflexState {
    /// Waiting for user to start
    Idle,
    /// Hidden countdown running (screen blank)
    Countdown,
    /// Character revealed, waiting for input
    Showing(char),
    /// Showing result briefly
    Feedback {
        correct: bool,
        expected: char,
        reaction_ms: u64,
    },
}

impl ReflexState {
    pub fn is_idle(&self) -> bool {
        matches!(self, ReflexState::Idle)
    }

    pub fn showing_char(&self) -> Option<char> {
        match self {
            ReflexState::Showing(ch) => Some(*ch),
            _ => None,
        }
    }
}

/// Rendering component for reflex mode.
pub struct ReflexView {
    pub state: ReflexState,
    pub total_attempts: u32,
    pub accuracy: f64,
    pub avg_reaction_ms: f64,
    pub streak: u32,
}

impl ReflexView {
    pub fn new() -> Self {
        Self {
            state: ReflexState::Idle,
            total_attempts: 0,
            accuracy: 0.0,
            avg_reaction_ms: 0.0,
            streak: 0,
        }
    }

    fn display_char(ch: char) -> String {
        if ch == ' ' {
            "\u{00B7}".to_string()
        } else {
            ch.to_string()
        }
    }
}

impl Render for ReflexView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let font = SharedString::from(CHAR_FONT);

        // Stats bar
        let reaction_str = if self.avg_reaction_ms > 0.0 {
            format!("{:.0}ms", self.avg_reaction_ms)
        } else {
            "\u{2014}".into()
        };
        let accuracy_str = if self.total_attempts > 0 {
            format!("{:.0}%", self.accuracy * 100.0)
        } else {
            "\u{2014}".into()
        };
        let accuracy_color = if self.total_attempts == 0 {
            Theme::text()
        } else if self.accuracy >= 0.85 {
            Theme::green()
        } else if self.accuracy >= 0.70 {
            Theme::amber()
        } else {
            Theme::red()
        };

        let stats = div()
            .flex()
            .justify_center()
            .gap_8()
            .py_3()
            .child(render_stat("REACTION", reaction_str, Theme::cyan()))
            .child(render_stat("ACCURACY", accuracy_str, accuracy_color))
            .child(render_stat("STREAK", self.streak.to_string(), Theme::amber()))
            .child(render_stat("ROUND", self.total_attempts.to_string(), Theme::text()));

        // Character display area
        let char_area = match &self.state {
            ReflexState::Idle => div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(200.0))
                .child(
                    div()
                        .text_lg()
                        .text_color(Theme::overlay0())
                        .child("PRESS ANY KEY TO BEGIN"),
                ),

            ReflexState::Countdown => div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(200.0))
                .child(
                    div()
                        .text_size(px(48.0))
                        .text_color(Theme::surface1())
                        .child("\u{00B7}"),
                ),

            ReflexState::Showing(ch) => {
                let display = Self::display_char(*ch);
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(200.0))
                    .child(
                        div()
                            .text_size(px(96.0))
                            .font_family(font.clone())
                            .font_weight(FontWeight::BOLD)
                            .text_color(Theme::cyan())
                            .child(display),
                    )
            }

            ReflexState::Feedback {
                correct,
                expected,
                reaction_ms,
            } => {
                let display = Self::display_char(*expected);
                let color = if *correct {
                    Theme::green()
                } else {
                    Theme::red()
                };
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .h(px(200.0))
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(96.0))
                            .font_family(font.clone())
                            .font_weight(FontWeight::BOLD)
                            .text_color(color)
                            .child(display),
                    )
                    .child(
                        div()
                            .text_xl()
                            .text_color(Theme::overlay0())
                            .child(format!("{}ms", reaction_ms)),
                    )
            }
        };

        div()
            .w_full()
            .max_w(px(600.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(Theme::mantle())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::cyan_dim())
            .child(stats)
            .child(char_area)
    }
}

fn render_stat(label: &str, value: String, color: Hsla) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .px_6()
        .child(
            div()
                .text_xs()
                .text_color(Theme::overlay0())
                .child(label.to_string()),
        )
        .child(div().text_2xl().text_color(color).child(value))
}
