use gpui::*;

use crate::ui::theme::Theme;

/// Number of characters visible on each side of the cursor
const VISIBLE_BEHIND: usize = 15;
const VISIBLE_AHEAD: usize = 50;

/// Font family for the typing area (monospace for stable cursor)
const TYPING_FONT: &str = "Anonymous Pro";

/// Displays the target text scrolling horizontally through a fixed cursor position.
/// Typed characters scroll off to the left, upcoming characters approach from the right.
pub struct TypingArea {
    /// Characters of the target text
    target: Vec<char>,
    /// Current cursor position
    cursor: usize,
    /// Characters typed so far (including errors)
    typed_results: Vec<TypingResult>,
}

#[derive(Debug, Clone, Copy)]
enum TypingResult {
    Correct,
    Incorrect(char), // stores what was actually typed
}

impl TypingArea {
    pub fn new(target: &str) -> Self {
        Self {
            target: target.chars().collect(),
            cursor: 0,
            typed_results: Vec::new(),
        }
    }

    /// Record a correct keystroke at the current position.
    pub fn mark_correct(&mut self) {
        if self.cursor < self.target.len() {
            self.typed_results.push(TypingResult::Correct);
            self.cursor += 1;
        }
    }

    /// Record an incorrect keystroke (cursor doesn't advance in the engine,
    /// but we show the error).
    pub fn mark_incorrect(&mut self, typed: char) {
        self.typed_results.push(TypingResult::Incorrect(typed));
    }

    /// Reset with new target text.
    pub fn reset(&mut self, target: &str) {
        self.target = target.chars().collect();
        self.cursor = 0;
        self.typed_results.clear();
    }

    /// Get current cursor position.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn display_char(ch: char) -> String {
        if ch == ' ' { "\u{00B7}".to_string() } else { ch.to_string() }
    }
}

impl Render for TypingArea {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut text_container = div().flex().gap_0().overflow_hidden();

        // Calculate visible window
        let window_start = self.cursor.saturating_sub(VISIBLE_BEHIND);
        let window_end = (self.cursor + VISIBLE_AHEAD).min(self.target.len());

        let font = SharedString::from(TYPING_FONT);

        // Render characters in the visible window.
        // Anonymous Pro is monospace so the cursor stays perfectly stable.
        for i in window_start..window_end {
            let target_char = self.target[i];
            let display = Self::display_char(target_char);

            if i < self.cursor {
                let distance_behind = self.cursor - i;
                let opacity = if distance_behind <= 3 {
                    0.7
                } else if distance_behind <= 8 {
                    0.4
                } else {
                    0.2
                };
                let mut color = Theme::green();
                color.a = opacity as f32;

                text_container = text_container.child(
                    div().text_xl().font_family(font.clone()).font_weight(FontWeight::BOLD).text_color(color).child(display),
                );
            } else if i == self.cursor {
                text_container = text_container.child(
                    div()
                        .text_xl()
                        .font_family(font.clone())
                        .font_weight(FontWeight::BOLD)
                        .text_color(Theme::crust())
                        .bg(Theme::cyan())
                        .rounded(px(2.0))
                        .px(px(2.0))
                        .child(display),
                );
            } else {
                let distance_ahead = i - self.cursor;
                let color = if distance_ahead <= 5 {
                    Theme::text()
                } else if distance_ahead <= 15 {
                    Theme::subtext0()
                } else {
                    Theme::overlay0()
                };

                text_container = text_container.child(
                    div().text_xl().font_family(font.clone()).font_weight(FontWeight::BOLD).text_color(color).child(display),
                );
            }
        }

        // Progress indicator
        let progress = if self.target.is_empty() {
            1.0
        } else {
            self.cursor as f32 / self.target.len() as f32
        };

        div()
            .w_full()
            .bg(Theme::mantle())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::cyan_dim())
            .py_4()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .px_6()
                    .child(text_container),
            )
            .child(
                // Thin progress bar at the bottom
                div()
                    .mx_6()
                    .h(px(2.0))
                    .bg(Theme::surface0())
                    .rounded(px(1.0))
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress))
                            .bg(Theme::amber_dim())
                            .rounded(px(1.0)),
                    ),
            )
    }
}
