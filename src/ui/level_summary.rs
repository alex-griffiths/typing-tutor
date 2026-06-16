use gpui::*;
use gpui_component::chart::LineChart;

use crate::storage::models::TypingSession;
use crate::ui::theme::Theme;

/// Data point for the session performance chart.
#[derive(Clone)]
struct SessionPoint {
    label: SharedString,
    accuracy: f64,
    wpm: f64,
}

/// Level completion summary shown when the user advances to a new level.
pub struct LevelSummary {
    completed_level: u32,
    new_level: u32,
    level_description: String,
    avg_accuracy: f64,
    avg_wpm: f64,
    data_points: Vec<SessionPoint>,
}

impl LevelSummary {
    pub fn new(
        completed_level: u32,
        new_level: u32,
        level_description: String,
        sessions: Vec<TypingSession>,
    ) -> Self {
        let count = sessions.len().max(1) as f64;
        let avg_accuracy = sessions.iter().map(|s| s.accuracy).sum::<f64>() / count;
        let avg_wpm = sessions.iter().map(|s| s.wpm).sum::<f64>() / count;

        let data_points: Vec<SessionPoint> = sessions
            .iter()
            .enumerate()
            .map(|(i, s)| SessionPoint {
                label: format!("{}", i + 1).into(),
                accuracy: s.accuracy * 100.0,
                wpm: s.wpm,
            })
            .collect();

        Self {
            completed_level,
            new_level,
            level_description,
            avg_accuracy,
            avg_wpm,
            data_points,
        }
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
}

impl Render for LevelSummary {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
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
                            .text_color(Theme::green())
                            .child(format!("LEVEL {} COMPLETE", self.completed_level)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(Theme::overlay0())
                            .child(self.level_description.clone()),
                    ),
            )
            // Summary stats
            .child(
                div()
                    .flex()
                    .justify_center()
                    .gap_8()
                    .py_4()
                    .child(self.render_stat(
                        "Avg Accuracy",
                        format!("{:.1}%", self.avg_accuracy * 100.0),
                        if self.avg_accuracy >= 0.95 { Theme::green() } else { Theme::amber() },
                    ))
                    .child(self.render_stat(
                        "Avg WPM",
                        format!("{:.0}", self.avg_wpm),
                        Theme::cyan(),
                    ))
                    .child(self.render_stat(
                        "Sessions",
                        self.data_points.len().to_string(),
                        Theme::mauve(),
                    ))
                    .child(self.render_stat(
                        "Next Level",
                        self.new_level.to_string(),
                        Theme::cyan(),
                    )),
            );

        // Overlaid accuracy + WPM chart
        if self.data_points.len() >= 2 {
            let accuracy_chart = LineChart::new(self.data_points.clone())
                .x(|d: &SessionPoint| d.label.clone())
                .y(|d: &SessionPoint| d.accuracy)
                .stroke(Theme::green())
                .dot()
                .grid(true);

            let wpm_chart = LineChart::new(self.data_points.clone())
                .x(|d: &SessionPoint| d.label.clone())
                .y(|d: &SessionPoint| d.wpm)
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

        // Continue prompt
        container = container.child(
            div()
                .pt_2()
                .text_center()
                .child(
                    div()
                        .text_sm()
                        .text_color(Theme::cyan_dim())
                        .child("PRESS ANY KEY TO CONTINUE"),
                ),
        );

        container
    }
}
