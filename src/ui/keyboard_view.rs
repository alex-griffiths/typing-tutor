use gpui::*;

use crate::layout::*;
use crate::ui::theme::Theme;

/// Renders a visual keyboard layout with finger coloring and key highlights.
pub struct KeyboardView {
    physical_layout: PhysicalLayout,
    logical_layout: LogicalLayout,
    /// Key IDs that should be highlighted (e.g., the next expected key)
    highlighted_keys: Vec<&'static str>,
    /// Key IDs that were pressed correctly (flash green)
    correct_keys: Vec<&'static str>,
    /// Key IDs that were pressed incorrectly (flash red)
    incorrect_keys: Vec<&'static str>,
    /// Whether to show finger coloring on the home row
    show_finger_hints: bool,
}

impl KeyboardView {
    pub fn new(
        physical_layout: PhysicalLayout,
        logical_layout: LogicalLayout,
    ) -> Self {
        Self {
            physical_layout,
            logical_layout,
            highlighted_keys: Vec::new(),
            correct_keys: Vec::new(),
            incorrect_keys: Vec::new(),
            show_finger_hints: true,
        }
    }

    pub fn set_highlighted_keys(&mut self, keys: Vec<&'static str>) {
        self.highlighted_keys = keys;
    }

    pub fn set_correct_keys(&mut self, keys: Vec<&'static str>) {
        self.correct_keys = keys;
    }

    pub fn set_incorrect_keys(&mut self, keys: Vec<&'static str>) {
        self.incorrect_keys = keys;
    }

    pub fn clear_feedback(&mut self) {
        self.correct_keys.clear();
        self.incorrect_keys.clear();
    }

    /// Highlight the physical key that produces a given target character
    pub fn highlight_for_char(&mut self, ch: char) {
        let key_id = self.logical_layout.key_for_char(ch).map(|(id, _)| id);
        self.highlighted_keys.clear();
        if let Some(id) = key_id {
            self.highlighted_keys.push(id);
        }
    }

    fn render_key(&self, key: &PhysicalKey, _cx: &mut Context<Self>) -> Div {
        let key_size = Theme::key_size();
        let gap = Theme::key_gap();

        let label = self
            .logical_layout
            .char_for_key(key.id, false)
            .map(|c| {
                if c == ' ' {
                    "SPACE".to_string()
                } else {
                    c.to_uppercase().to_string()
                }
            })
            .unwrap_or_else(|| {
                match key.id {
                    "Tab" => "TAB".to_string(),
                    "CapsLock" => "CAPS".to_string(),
                    "ShiftLeft" | "ShiftRight" => "SHIFT".to_string(),
                    "Enter" => "ENTER".to_string(),
                    "Backspace" => "BKSP".to_string(),
                    _ => key.id.to_string(),
                }
            });

        let is_highlighted = self.highlighted_keys.contains(&key.id);
        let is_correct = self.correct_keys.contains(&key.id);
        let is_incorrect = self.incorrect_keys.contains(&key.id);

        let bg_color = if is_correct {
            Theme::green()
        } else if is_incorrect {
            Theme::red()
        } else if is_highlighted {
            Theme::cyan()
        } else if key.is_home && self.show_finger_hints {
            let mut color = Theme::finger_color(&key.finger);
            color.a = 0.15;
            color
        } else {
            Theme::surface0()
        };

        let text_color = if is_highlighted || is_correct || is_incorrect {
            Theme::crust()
        } else if key.is_home && self.show_finger_hints {
            let mut color = Theme::finger_color(&key.finger);
            color.a = 0.8;
            color
        } else {
            Theme::subtext0()
        };

        let border_color = if is_highlighted {
            Theme::cyan()
        } else if is_correct {
            Theme::green()
        } else if is_incorrect {
            Theme::red()
        } else if key.is_home && self.show_finger_hints {
            let mut color = Theme::finger_color(&key.finger);
            color.a = 0.4;
            color
        } else {
            Theme::surface1()
        };

        div()
            .absolute()
            .left(px(key.x * (key_size + gap)))
            .top(px(key.y * (key_size + gap)))
            .w(px(key.width * key_size + (key.width - 1.0) * gap))
            .h(px(key.height * key_size + (key.height - 1.0) * gap))
            .bg(bg_color)
            .border_1()
            .border_color(border_color)
            .rounded(px(Theme::key_radius()))
            .flex()
            .items_center()
            .justify_center()
            .text_color(text_color)
            .text_xs()
            .child(label)
    }
}

impl Render for KeyboardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let key_size = Theme::key_size();
        let gap = Theme::key_gap();

        let max_x = self
            .physical_layout
            .keys
            .iter()
            .map(|k| k.x + k.width)
            .fold(0.0f32, f32::max);
        let max_y = self
            .physical_layout
            .keys
            .iter()
            .map(|k| k.y + k.height)
            .fold(0.0f32, f32::max);

        let total_width = max_x * (key_size + gap);
        let total_height = max_y * (key_size + gap);

        let mut container = div()
            .relative()
            .w(px(total_width))
            .h(px(total_height));

        for key in &self.physical_layout.keys {
            container = container.child(self.render_key(key, cx));
        }

        div()
            .flex()
            .justify_center()
            .py_4()
            .child(container)
    }
}
