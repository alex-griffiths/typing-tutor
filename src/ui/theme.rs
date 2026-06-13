use gpui::Hsla;

/// Catppuccin Mocha-inspired color palette
pub struct Theme;

impl Theme {
    // Base colors
    pub fn base() -> Hsla { gpui::rgb(0x1e1e2e).into() }
    pub fn mantle() -> Hsla { gpui::rgb(0x181825).into() }
    pub fn crust() -> Hsla { gpui::rgb(0x11111b).into() }
    pub fn surface0() -> Hsla { gpui::rgb(0x313244).into() }
    pub fn surface1() -> Hsla { gpui::rgb(0x45475a).into() }
    pub fn surface2() -> Hsla { gpui::rgb(0x585b70).into() }

    // Text colors
    pub fn text() -> Hsla { gpui::rgb(0xcdd6f4).into() }
    pub fn subtext0() -> Hsla { gpui::rgb(0xa6adc8).into() }
    pub fn subtext1() -> Hsla { gpui::rgb(0xbac2de).into() }
    pub fn overlay0() -> Hsla { gpui::rgb(0x6c7086).into() }

    // Accent colors
    pub fn blue() -> Hsla { gpui::rgb(0x89b4fa).into() }
    pub fn green() -> Hsla { gpui::rgb(0xa6e3a1).into() }
    pub fn red() -> Hsla { gpui::rgb(0xf38ba8).into() }
    pub fn yellow() -> Hsla { gpui::rgb(0xf9e2af).into() }
    pub fn peach() -> Hsla { gpui::rgb(0xfab387).into() }
    pub fn mauve() -> Hsla { gpui::rgb(0xcba6f7).into() }
    pub fn teal() -> Hsla { gpui::rgb(0x94e2d5).into() }
    pub fn lavender() -> Hsla { gpui::rgb(0xb4befe).into() }

    // Finger colors for keyboard visualization
    pub fn finger_color(finger: &crate::layout::Finger) -> Hsla {
        use crate::layout::Finger::*;
        match finger {
            LeftPinky | RightPinky => gpui::rgb(0xf38ba8).into(),   // red
            LeftRing | RightRing => gpui::rgb(0xfab387).into(),     // peach
            LeftMiddle | RightMiddle => gpui::rgb(0xa6e3a1).into(), // green
            LeftIndex | RightIndex => gpui::rgb(0x89b4fa).into(),   // blue
            LeftThumb | RightThumb => gpui::rgb(0xcba6f7).into(),   // mauve
        }
    }

    // Key sizes
    pub fn key_size() -> f32 { 48.0 }
    pub fn key_gap() -> f32 { 4.0 }
    pub fn key_radius() -> f32 { 6.0 }
}
