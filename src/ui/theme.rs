use gpui::Hsla;

/// Military operations center / tactical HUD color palette.
/// Monochromatic dark theme with orange/amber highlights.
pub struct Theme;

impl Theme {
    // ── Base backgrounds (near-black charcoal) ──
    pub fn base() -> Hsla { gpui::rgb(0x0c0c0c).into() }
    pub fn mantle() -> Hsla { gpui::rgb(0x121212).into() }
    pub fn crust() -> Hsla { gpui::rgb(0x080808).into() }

    // ── Surfaces (neutral gray elevation) ──
    pub fn surface0() -> Hsla { gpui::rgb(0x1c1c1c).into() }
    pub fn surface1() -> Hsla { gpui::rgb(0x2a2a2a).into() }
    pub fn surface2() -> Hsla { gpui::rgb(0x383838).into() }

    // ── Text (warm grays) ──
    pub fn text() -> Hsla { gpui::rgb(0xd4d0c8).into() }
    pub fn subtext0() -> Hsla { gpui::rgb(0x8a8680).into() }
    pub fn subtext1() -> Hsla { gpui::rgb(0xa8a49e).into() }
    pub fn overlay0() -> Hsla { gpui::rgb(0x5a5650).into() }

    // ── Primary accent: Amber/Orange ──
    pub fn amber() -> Hsla { gpui::rgb(0xff9800).into() }
    pub fn amber_dim() -> Hsla { gpui::rgb(0x996600).into() }

    // ── Accent aliases (everything routes through amber) ──
    pub fn cyan() -> Hsla { Theme::amber() }
    pub fn cyan_dim() -> Hsla { Theme::amber_dim() }
    pub fn blue() -> Hsla { Theme::amber() }
    pub fn mauve() -> Hsla { gpui::rgb(0xcc8800).into() }
    pub fn peach() -> Hsla { Theme::amber() }
    pub fn teal() -> Hsla { Theme::amber() }
    pub fn lavender() -> Hsla { Theme::amber_dim() }

    // ── Status colors (keep distinct for readability) ──
    pub fn green() -> Hsla { gpui::rgb(0x4caf50).into() }
    pub fn red() -> Hsla { gpui::rgb(0xef5350).into() }
    pub fn yellow() -> Hsla { gpui::rgb(0xffc107).into() }

    // ── Accent glow / tint ──
    pub fn glow_cyan() -> Hsla {
        let mut c: Hsla = gpui::rgb(0xff9800).into();
        c.a = 0.12;
        c
    }
    pub fn grid_line() -> Hsla {
        let mut c: Hsla = gpui::rgb(0xff9800).into();
        c.a = 0.05;
        c
    }

    // ── Finger colors (monochrome orange spectrum + status) ──
    pub fn finger_color(finger: &crate::layout::Finger) -> Hsla {
        use crate::layout::Finger::*;
        match finger {
            LeftPinky | RightPinky => gpui::rgb(0xef5350).into(),    // red (alert)
            LeftRing | RightRing => gpui::rgb(0xff9800).into(),      // amber
            LeftMiddle | RightMiddle => gpui::rgb(0x4caf50).into(),  // green (go)
            LeftIndex | RightIndex => gpui::rgb(0xffb74d).into(),    // light amber
            LeftThumb | RightThumb => gpui::rgb(0xcc8800).into(),    // deep amber
        }
    }

    // ── Key sizing ──
    pub fn key_size() -> f32 { 48.0 }
    pub fn key_gap() -> f32 { 4.0 }
    pub fn key_radius() -> f32 { 4.0 }
}
