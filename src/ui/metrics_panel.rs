use gpui::*;

use crate::ui::theme::Theme;

/// Displays live typing metrics: WPM, accuracy, errors, progress.
pub struct MetricsPanel {
    wpm: f64,
    accuracy: f64,
    errors: usize,
    progress: f64,
    streak: usize, // consecutive correct keystrokes
    level: Option<u32>,
    level_description: Option<String>,
}

impl MetricsPanel {
    pub fn new() -> Self {
        Self {
            wpm: 0.0,
            accuracy: 0.0,
            errors: 0,
            progress: 0.0,
            streak: 0,
            level: None,
            level_description: None,
        }
    }

    pub fn update(
        &mut self,
        wpm: f64,
        accuracy: f64,
        errors: usize,
        progress: f64,
        streak: usize,
    ) {
        self.wpm = wpm;
        self.accuracy = accuracy;
        self.errors = errors;
        self.progress = progress;
        self.streak = streak;
    }

    pub fn set_level(&mut self, level: u32, description: &str) {
        self.level = Some(level);
        self.level_description = Some(description.to_string());
    }

    fn render_stat(
        &self,
        label: &str,
        value: String,
        color: Hsla,
    ) -> Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .px_4()
            .child(
                div()
                    .text_sm()
                    .text_color(Theme::overlay0())
                    .child(label.to_string()),
            )
            .child(
                div()
                    .text_xl()
                    .text_color(color)
                    .child(value),
            )
    }
}

impl Render for MetricsPanel {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let accuracy_color = if self.accuracy >= 0.95 {
            Theme::green()
        } else if self.accuracy >= 0.85 {
            Theme::yellow()
        } else {
            Theme::red()
        };

        let wpm_color = if self.wpm >= 40.0 {
            Theme::green()
        } else if self.wpm >= 20.0 {
            Theme::blue()
        } else {
            Theme::text()
        };

        let progress_pct = (self.progress * 100.0).round() as u32;

        let mut container = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(Theme::mantle())
            .rounded(px(8.0))
            .border_1()
            .border_color(Theme::surface0())
            .child(
                div()
                    .flex()
                    .gap_6()
                    .child(self.render_stat("WPM", format!("{:.0}", self.wpm), wpm_color))
                    .child(self.render_stat(
                        "Accuracy",
                        format!("{:.0}%", self.accuracy * 100.0),
                        accuracy_color,
                    ))
                    .child(self.render_stat("Errors", self.errors.to_string(), Theme::red()))
                    .child(self.render_stat("Streak", self.streak.to_string(), Theme::mauve()))
                    .child(self.render_stat(
                        "Progress",
                        format!("{progress_pct}%"),
                        Theme::blue(),
                    )),
            );

        // Show level info if available
        if let Some(ref desc) = self.level_description {
            container = container.child(
                div()
                    .text_sm()
                    .text_color(Theme::subtext0())
                    .max_w(px(300.0))
                    .child(desc.clone()),
            );
        }

        container
    }
}
