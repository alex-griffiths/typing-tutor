use gpui::*;
use gpui_component::radio::{Radio, RadioGroup};

use crate::storage::models::GoalFocus;
use crate::ui::theme::Theme;

/// Settings view for configuring per-mode goal focus.
pub struct SettingsView {
    pub lesson_focus: GoalFocus,
    pub drill_focus: GoalFocus,
    pub free_typing_focus: GoalFocus,
    pub changed: bool,
}

impl SettingsView {
    pub fn new(lesson: GoalFocus, drill: GoalFocus, free_typing: GoalFocus) -> Self {
        Self {
            lesson_focus: lesson,
            drill_focus: drill,
            free_typing_focus: free_typing,
            changed: false,
        }
    }

    fn render_focus_row(
        &self,
        label: &str,
        mode_id: SharedString,
        current: GoalFocus,
        cx: &mut Context<Self>,
        on_change: impl Fn(&mut Self, GoalFocus) + 'static,
    ) -> Div {
        let selected = match current {
            GoalFocus::Accuracy => Some(0),
            GoalFocus::Speed => Some(1),
        };

        let accuracy_id: SharedString = format!("{mode_id}-accuracy").into();
        let speed_id: SharedString = format!("{mode_id}-speed").into();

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
                RadioGroup::horizontal(mode_id)
                    .selected_index(selected)
                    .on_click(cx.listener(move |this, index: &usize, _window, cx| {
                        let focus = if *index == 0 { GoalFocus::Accuracy } else { GoalFocus::Speed };
                        on_change(this, focus);
                        this.changed = true;
                        cx.notify();
                    }))
                    .child(Radio::new(accuracy_id).label("ACCURACY"))
                    .child(Radio::new(speed_id).label("SPEED (WPM)")),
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
                "lesson-focus".into(),
                self.lesson_focus,
                cx,
                |this, f| this.lesson_focus = f,
            ))
            .child(self.render_focus_row(
                "Drill",
                "drill-focus".into(),
                self.drill_focus,
                cx,
                |this, f| this.drill_focus = f,
            ))
            .child(self.render_focus_row(
                "Free Typing",
                "free-typing-focus".into(),
                self.free_typing_focus,
                cx,
                |this, f| this.free_typing_focus = f,
            ))
            .child(
                div()
                    .pt_3()
                    .text_xs()
                    .text_color(Theme::overlay0())
                    .child("PRESS F4 OR ESCAPE TO CLOSE"),
            )
    }
}
