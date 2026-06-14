use gpui::*;
use gpui_component::chart::LineChart;

use crate::storage::models::KeyEvent;
use crate::ui::theme::Theme;

/// A data point for the rolling performance chart.
#[derive(Clone)]
struct RollingPoint {
    label: SharedString,
    accuracy: f64,
    wpm: f64,
}

/// Shown after completing a fixed-length lesson session.
/// Displays final WPM, accuracy, errors, duration, and rolling performance charts.
pub struct SessionResults {
    wpm: f64,
    accuracy: f64,
    errors: usize,
    word_count: usize,
    duration_secs: f64,
    level: u32,
    level_description: String,
    best_accuracy: Option<f64>,
    best_wpm: Option<f64>,
    chart_points: Vec<RollingPoint>,
}

/// Target number of data points in the rolling chart
const TARGET_POINTS: usize = 10;

impl SessionResults {
    pub fn new(
        wpm: f64,
        accuracy: f64,
        errors: usize,
        word_count: usize,
        duration_secs: f64,
        level: u32,
        level_description: String,
        best_accuracy: Option<f64>,
        best_wpm: Option<f64>,
        events: &[KeyEvent],
    ) -> Self {
        let chart_points = Self::compute_rolling_stats(events);

        Self {
            wpm,
            accuracy,
            errors,
            word_count,
            duration_secs,
            level,
            level_description,
            best_accuracy,
            best_wpm,
            chart_points,
        }
    }

    fn compute_rolling_stats(events: &[KeyEvent]) -> Vec<RollingPoint> {
        let mut points = Vec::new();

        let bucket_size = (events.len() / TARGET_POINTS).max(10);

        if events.len() < bucket_size {
            return points;
        }

        let first_ts = events[0].timestamp;

        for (i, chunk) in events.chunks(bucket_size).enumerate() {
            let end = ((i + 1) * bucket_size).min(events.len());
            let events_so_far = &events[..end];
            let correct = events_so_far.iter().filter(|e| e.correct).count();
            let acc = correct as f64 / events_so_far.len() as f64 * 100.0;

            let last_event = chunk.last().unwrap();
            let elapsed_ms = (last_event.timestamp - first_ts).num_milliseconds() as f64;
            let elapsed_min = elapsed_ms / 60_000.0;
            let wpm = if elapsed_min > 0.0 {
                (events_so_far.len() as f64 / 5.0) / elapsed_min
            } else {
                0.0
            };

            let pct = (end as f64 / events.len() as f64 * 100.0).round() as u32;
            let label: SharedString = format!("{pct}%").into();

            points.push(RollingPoint { label, accuracy: acc, wpm });
        }

        points
    }

    fn render_stat(&self, label: &str, value: String, color: Hsla) -> Div {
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
                    .child(label.to_uppercase()),
            )
            .child(
                div()
                    .text_2xl()
                    .text_color(color)
                    .child(value),
            )
    }

    fn render_stat_with_best(&self, label: &str, value: String, color: Hsla, best: Option<String>) -> Div {
        let mut stat = self.render_stat(label, value, color);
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

impl Render for SessionResults {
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

        let minutes = (self.duration_secs / 60.0).floor() as u32;
        let seconds = (self.duration_secs % 60.0).round() as u32;
        let duration_str = if minutes > 0 {
            format!("{}m {}s", minutes, seconds)
        } else {
            format!("{}s", seconds)
        };

        let mut container = div()
            .w_full()
            .max_w(px(900.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_8()
            .bg(Theme::mantle())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::cyan_dim())
            // Header
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_2xl()
                            .text_color(Theme::amber())
                            .child("SESSION COMPLETE"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(Theme::overlay0())
                            .child(format!("Level {} \u{2014} {}", self.level, self.level_description)),
                    ),
            )
            // Stats
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap_8()
                    .py_4()
                    .child(self.render_stat_with_best(
                        "ACC",
                        format!("{:.1}%", self.accuracy * 100.0),
                        accuracy_color,
                        self.best_accuracy.map(|a| format!("{:.1}%", a * 100.0)),
                    ))
                    .child(self.render_stat_with_best(
                        "WPM",
                        format!("{:.0}", self.wpm),
                        wpm_color,
                        self.best_wpm.map(|w| format!("{:.0}", w)),
                    ))
                    .child(self.render_stat(
                        "ERRORS",
                        self.errors.to_string(),
                        if self.errors == 0 { Theme::green() } else { Theme::red() },
                    ))
                    .child(self.render_stat(
                        "WORDS",
                        self.word_count.to_string(),
                        Theme::text(),
                    ))
                    .child(self.render_stat(
                        "TIME",
                        duration_str,
                        Theme::text(),
                    )),
            );

        // Rolling performance chart (accuracy + WPM overlaid)
        if self.chart_points.len() >= 2 {
            // Accuracy line: draws grid and axis
            let accuracy_chart = LineChart::new(self.chart_points.clone())
                .x(|d: &RollingPoint| d.label.clone())
                .y(|d: &RollingPoint| d.accuracy)
                .stroke(Theme::green())
                .dot()
                .grid(true);

            // WPM line: no grid/axis, just the line overlaid
            let wpm_chart = LineChart::new(self.chart_points.clone())
                .x(|d: &RollingPoint| d.label.clone())
                .y(|d: &RollingPoint| d.wpm)
                .stroke(Theme::amber())
                .dot()
                .grid(false)
                .x_axis(false);

            container = container.child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap_2()
                    // Legend
                    .child(
                        div()
                            .flex()
                            .justify_center()
                            .gap_6()
                            .child(
                                div().flex().items_center().gap_2()
                                    .child(div().size(px(10.0)).rounded(px(2.0)).bg(Theme::green()))
                                    .child(div().text_xs().text_color(Theme::overlay0()).child("ACCURACY (%)")),
                            )
                            .child(
                                div().flex().items_center().gap_2()
                                    .child(div().size(px(10.0)).rounded(px(2.0)).bg(Theme::amber()))
                                    .child(div().text_xs().text_color(Theme::overlay0()).child("WPM")),
                            ),
                    )
                    // Chart area: two charts stacked absolutely
                    .child(
                        div()
                            .w_full()
                            .h(px(180.0))
                            .p_2()
                            .bg(Theme::base())
                            .rounded(px(4.0))
                            .border_1()
                            .border_color(Theme::surface0())
                            .relative()
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .p_2()
                                    .child(accuracy_chart),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .size_full()
                                    .p_2()
                                    .child(wpm_chart),
                            ),
                    ),
            );
        }

        // Prompt
        container = container.child(
            div()
                .pt_2()
                .flex()
                .justify_center()
                .child(
                    div()
                        .text_sm()
                        .text_color(Theme::overlay0())
                        .child("PRESS ANY KEY TO CONTINUE"),
                ),
        );

        container
    }
}
