use gpui::*;

use crate::storage::models::GoalFocus;
use crate::ui::square_radio::square_radio_option;
use crate::ui::theme::Theme;

/// Settings view for configuring per-mode goal focus.
pub struct SettingsView {
    pub lesson_focus: GoalFocus,
    pub drill_focus: GoalFocus,
    pub free_typing_focus: GoalFocus,
    pub flow_mode: bool,
    pub changed: bool,
}

impl SettingsView {
    pub fn new(lesson: GoalFocus, drill: GoalFocus, free_typing: GoalFocus, flow_mode: bool) -> Self {
        Self {
            lesson_focus: lesson,
            drill_focus: drill,
            free_typing_focus: free_typing,
            flow_mode,
            changed: false,
        }
    }

    fn render_focus_row(
        &self,
        label: &str,
        mode_id: &str,
        current: GoalFocus,
        cx: &mut Context<Self>,
        on_accuracy: impl Fn(&mut Self, &mut Context<Self>) + 'static,
        on_speed: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> Div {
        let is_accuracy = current == GoalFocus::Accuracy;

        let accuracy_opt = square_radio_option(
            SharedString::from(format!("{mode_id}-accuracy")),
            "ACCURACY",
            is_accuracy,
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, cx| {
                on_accuracy(this, cx);
            }),
        );

        let speed_opt = square_radio_option(
            SharedString::from(format!("{mode_id}-speed")),
            "SPEED (WPM)",
            !is_accuracy,
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _event, _window, cx| {
                on_speed(this, cx);
            }),
        );

        div()
            .flex()
            .items_center()
            .justify_between()
            .py_3()
            .px_4()
            .bg(Theme::surface0())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::surface1())
            .child(
                div()
                    .text_base()
                    .text_color(Theme::text())
                    .min_w(px(120.0))
                    .child(label.to_uppercase()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(accuracy_opt)
                    .child(speed_opt),
            )
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .max_w(px(500.0))
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .bg(Theme::mantle())
            .rounded(px(4.0))
            .border_1()
            .border_color(Theme::cyan_dim())
            .child(
                div()
                    .text_lg()
                    .text_color(Theme::cyan())
                    .pb_2()
                    .child("CONFIGURATION"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(Theme::overlay0())
                    .pb_2()
                    .child("Select primary metric focus for each training mode."),
            )
            .child(self.render_focus_row(
                "Lesson",
                "lesson-focus",
                self.lesson_focus,
                cx,
                |this, cx| { this.lesson_focus = GoalFocus::Accuracy; this.changed = true; cx.notify(); },
                |this, cx| { this.lesson_focus = GoalFocus::Speed; this.changed = true; cx.notify(); },
            ))
            .child(self.render_focus_row(
                "Drill",
                "drill-focus",
                self.drill_focus,
                cx,
                |this, cx| { this.drill_focus = GoalFocus::Accuracy; this.changed = true; cx.notify(); },
                |this, cx| { this.drill_focus = GoalFocus::Speed; this.changed = true; cx.notify(); },
            ))
            .child(self.render_focus_row(
                "Free Typing",
                "free-typing-focus",
                self.free_typing_focus,
                cx,
                |this, cx| { this.free_typing_focus = GoalFocus::Accuracy; this.changed = true; cx.notify(); },
                |this, cx| { this.free_typing_focus = GoalFocus::Speed; this.changed = true; cx.notify(); },
            ))
            // Flow mode section
            .child(
                div()
                    .text_sm()
                    .text_color(Theme::overlay0())
                    .pt_3()
                    .pb_1()
                    .child("Errors advance cursor instead of blocking. Wrong keys show red, corrections show orange."),
            )
            .child({
                let flow_on = self.flow_mode;

                let on_opt = square_radio_option(
                    SharedString::from("flow-mode-on"),
                    "ON",
                    flow_on,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _event, _window, cx| {
                        this.flow_mode = true;
                        this.changed = true;
                        cx.notify();
                    }),
                );

                let off_opt = square_radio_option(
                    SharedString::from("flow-mode-off"),
                    "OFF",
                    !flow_on,
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _event, _window, cx| {
                        this.flow_mode = false;
                        this.changed = true;
                        cx.notify();
                    }),
                );

                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py_3()
                    .px_4()
                    .bg(Theme::surface0())
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(Theme::surface1())
                    .child(
                        div()
                            .text_base()
                            .text_color(Theme::text())
                            .min_w(px(120.0))
                            .child("FLOW MODE"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(on_opt)
                            .child(off_opt),
                    )
            })
            .child(
                div()
                    .pt_3()
                    .text_xs()
                    .text_color(Theme::overlay0())
                    .child("PRESS F4 OR ESCAPE TO CLOSE"),
            )
    }
}
