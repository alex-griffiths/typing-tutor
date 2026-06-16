use gpui::*;

use crate::ui::theme::Theme;

/// Number of characters visible on each side of the cursor
const VISIBLE_BEHIND: usize = 15;
const VISIBLE_AHEAD: usize = 50;

/// Font family for the typing area (monospace for stable cursor)
const TYPING_FONT: &str = "Anonymous Pro";

/// Per-position state for flow mode rendering.
#[derive(Debug, Clone, Copy)]
enum FlowPositionState {
    /// Typed correctly on first attempt
    Correct,
    /// Typed wrong, cursor advanced (shows correct char in red)
    Incorrect,
    /// Was wrong, backspaced and corrected (shows correct char in orange)
    Corrected,
}

/// Displays the target text scrolling horizontally through a fixed cursor position.
/// Typed characters scroll off to the left, upcoming characters approach from the right.
pub struct TypingArea {
    /// Characters of the target text
    target: Vec<char>,
    /// Current cursor position
    cursor: usize,
    /// Characters typed so far (including errors) — used in normal mode
    typed_results: Vec<TypingResult>,
    /// Whether flow mode is active
    flow_mode: bool,
    /// Per-position state for flow mode rendering (indexed by target position)
    position_state: Vec<Option<FlowPositionState>>,
}

#[derive(Debug, Clone, Copy)]
enum TypingResult {
    Correct,
    Incorrect(char), // stores what was actually typed
}

impl TypingArea {
    pub fn new(target: &str) -> Self {
        let chars: Vec<char> = target.chars().collect();
        let len = chars.len();
        Self {
            target: chars,
            cursor: 0,
            typed_results: Vec::new(),
            flow_mode: false,
            position_state: vec![None; len],
        }
    }

    /// Enable or disable flow mode.
    pub fn set_flow_mode(&mut self, enabled: bool) {
        self.flow_mode = enabled;
    }

    /// Record a correct keystroke at the current position.
    pub fn mark_correct(&mut self) {
        if self.cursor < self.target.len() {
            if self.flow_mode {
                self.position_state[self.cursor] = Some(FlowPositionState::Correct);
            }
            self.typed_results.push(TypingResult::Correct);
            self.cursor += 1;
        }
    }

    /// Record an incorrect keystroke (cursor doesn't advance in the engine,
    /// but we show the error).
    pub fn mark_incorrect(&mut self, typed: char) {
        self.typed_results.push(TypingResult::Incorrect(typed));
    }

    /// Flow mode: record an error that advances the cursor.
    pub fn mark_flow_incorrect(&mut self) {
        if self.cursor < self.target.len() {
            self.position_state[self.cursor] = Some(FlowPositionState::Incorrect);
            self.cursor += 1;
        }
    }

    /// Flow mode: record a corrected position (was wrong, now correct).
    pub fn mark_corrected(&mut self) {
        if self.cursor < self.target.len() {
            self.position_state[self.cursor] = Some(FlowPositionState::Corrected);
            self.cursor += 1;
        }
    }

    /// Flow mode: move cursor back one position.
    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.position_state[self.cursor] = None;
        }
    }

    /// Reset with new target text.
    pub fn reset(&mut self, target: &str) {
        self.target = target.chars().collect();
        self.cursor = 0;
        self.typed_results.clear();
        self.position_state = vec![None; self.target.len()];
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

                // Determine color and display char based on flow mode state
                let base_color = if self.flow_mode {
                    match self.position_state.get(i).copied().flatten() {
                        Some(FlowPositionState::Incorrect) => Theme::red(),
                        Some(FlowPositionState::Corrected) => Theme::amber(),
                        _ => Theme::green(),
                    }
                } else {
                    Theme::green()
                };

                let mut color = base_color;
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
