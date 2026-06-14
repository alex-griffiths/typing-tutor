use gpui::*;

use crate::storage::models::GoalFocus;
use crate::ui::theme::Theme;

/// Displays live typing metrics: WPM, accuracy, errors, progress.
pub struct MetricsPanel {
    wpm: f64,
    accuracy: f64,
    errors: usize,
    progress: f64,
    streak: usize,
    level: Option<u32>,
    level_description: Option<String>,
    sessions_at_level: u32,
    goal_focus: GoalFocus,
    best_accuracy: Option<f64>,
    best_wpm: Option<f64>,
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
            sessions_at_level: 0,
            goal_focus: GoalFocus::Accuracy,
            best_accuracy: None,
            best_wpm: None,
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

    pub fn set_sessions_at_level(&mut self, sessions: u32) {
        self.sessions_at_level = sessions;
    }

    pub fn set_goal_focus(&mut self, focus: GoalFocus) {
        self.goal_focus = focus;
    }

    pub fn set_best_stats(&mut self, accuracy: Option<f64>, wpm: Option<f64>) {
        self.best_accuracy = accuracy;
        self.best_wpm = wpm;
    }

    fn render_stat(
        &self,
        label: &str,
        value: String,
        color: Hsla,
        primary: bool,
        best: Option<String>,
    ) -> Div {
        let value_el = if primary {
            div().text_2xl().text_color(color)
        } else {
            div().text_xl().text_color(color)
        };

        let container = if primary {
            div()
                .bg(Theme::glow_cyan())
                .border_1()
                .border_color(Theme::cyan_dim())
                .rounded(px(4.0))
                .px_3()
                .py_1()
        } else {
            div()
        };

        let mut stat = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .px_4()
            .child(
                div()
                    .text_xs()
                    .text_color(if primary { Theme::cyan() } else { Theme::overlay0() })
                    .child(label.to_uppercase()),
            )
            .child(
                container.child(value_el.child(value)),
            );

        if let Some(best_val) = best {
            stat = stat.child(
                div()
                    .text_xs()
                    .text_color(Theme::overlay0())
                    .child(format!("best: {best_val}")),
            );
        }

        stat
    }
}

impl Render for MetricsPanel {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let accuracy_color = if self.accuracy >= 0.95 {
            Theme::green()
        } else if self.accuracy >= 0.85 {
            Theme::amber()
        } else {
            Theme::red()
        };

        let wpm_color = if self.wpm >= 40.0 {
            Theme::green()
        } else if self.wpm >= 20.0 {
            Theme::cyan()
        } else {
            Theme::text()
        };

        let progress_pct = (self.progress * 100.0).round() as u32;
        let focus_accuracy = self.goal_focus == GoalFocus::Accuracy;

        let best_wpm_str = self.best_wpm.map(|w| format!("{:.0}", w));
        let best_acc_str = self.best_accuracy.map(|a| format!("{:.0}%", a * 100.0));

        let wpm_stat = self.render_stat(
            "WPM",
            format!("{:.0}", self.wpm),
            wpm_color,
            !focus_accuracy,
            best_wpm_str,
        );
        let accuracy_stat = self.render_stat(
            "ACC",
            format!("{:.0}%", self.accuracy * 100.0),
            accuracy_color,
            focus_accuracy,
            best_acc_str,
        );

        // Put the primary metric first
        let mut stats = div().flex().gap_6();
        if focus_accuracy {
            stats = stats.child(accuracy_stat).child(wpm_stat);
        } else {
            stats = stats.child(wpm_stat).child(accuracy_stat);
        }
        stats = stats
            .child(self.render_stat("ERR", self.errors.to_string(), Theme::red(), false, None))
            .child(self.render_stat("STREAK", self.streak.to_string(), Theme::mauve(), false, None))
            .child(self.render_stat(
                "PROGRESS",
                format!("{progress_pct}%"),
                Theme::cyan(),
                false,
                None,
            ));

        let mut container = div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px_4()
            .py_2()
            .bg(Theme::mantle())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::surface0());

        container = container.child(stats);

        // Show level info if available
        if let Some(ref desc) = self.level_description {
            let sessions_info = format!(
                "SESSIONS: {}/3 AT 95%+ TO ADVANCE",
                self.sessions_at_level
            );
            container = container.child(
                div()
                    .flex()
                    .flex_col()
                    .items_end()
                    .gap_1()
                    .max_w(px(350.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(Theme::amber())
                            .child(desc.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::overlay0())
                            .child(sessions_info),
                    ),
            );
        }

        container
    }
}
