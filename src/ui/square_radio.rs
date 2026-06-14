use gpui::*;

use crate::ui::theme::Theme;

const BOX_SIZE: f32 = 16.0;
const INNER_SIZE: f32 = 8.0;
const BORDER_WIDTH: f32 = 1.5;

/// Renders a square radio indicator (the box only, no label).
pub fn square_radio_indicator(selected: bool) -> Div {
    let mut box_el = div()
        .size(px(BOX_SIZE))
        .rounded(px(1.0))
        .border(px(BORDER_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0();

    if selected {
        box_el = box_el
            .border_color(Theme::amber())
            .child(
                div()
                    .size(px(INNER_SIZE))
                    .rounded(px(1.0))
                    .bg(Theme::amber()),
            );
    } else {
        box_el = box_el.border_color(Theme::overlay0());
    }

    box_el
}

/// Renders a square radio option: indicator + label, as a clickable row.
/// Caller must attach their own `on_mouse_down` to the returned div.
pub fn square_radio_option(
    id: impl Into<ElementId>,
    label: &str,
    selected: bool,
) -> Stateful<Div> {
    let label_color = if selected {
        Theme::text()
    } else {
        Theme::subtext0()
    };

    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .cursor_pointer()
        .child(square_radio_indicator(selected))
        .child(
            div()
                .text_sm()
                .text_color(label_color)
                .child(label.to_string()),
        )
}
