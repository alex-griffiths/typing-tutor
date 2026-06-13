use gpui::*;

use crate::ui::theme::Theme;

/// Displays the target text and the user's typed text with per-character
/// coloring (correct = green, incorrect = red, pending = dim).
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
}

impl Render for TypingArea {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // Build the character display
        // Show target text with coloring based on typing progress
        let mut text_container = div().flex().flex_wrap().gap_0().px_6().py_4();

        for (i, &target_char) in self.target.iter().enumerate() {
            let display_char = if target_char == ' ' { '\u{00B7}' } else { target_char };

            if i < self.cursor {
                // Already typed correctly
                text_container = text_container.child(
                    div()
                        .text_xl()
                        .text_color(Theme::green())
                        .child(display_char.to_string()),
                );
            } else if i == self.cursor {
                // Current position - show cursor
                text_container = text_container.child(
                    div()
                        .text_xl()
                        .text_color(Theme::text())
                        .bg(Theme::surface1())
                        .rounded(px(2.0))
                        .px(px(1.0))
                        .child(display_char.to_string()),
                );
            } else {
                // Not yet reached
                text_container = text_container.child(
                    div()
                        .text_xl()
                        .text_color(Theme::overlay0())
                        .child(display_char.to_string()),
                );
            }
        }

        div()
            .w_full()
            .bg(Theme::mantle())
            .rounded(px(8.0))
            .border_1()
            .border_color(Theme::surface0())
            .py_4()
            .child(text_container)
    }
}
