mod colemak_dh;
mod kinesis360;
mod qwerty;
mod staggered;

pub use colemak_dh::*;
pub use kinesis360::*;
pub use qwerty::*;
pub use staggered::*;

use serde::{Deserialize, Serialize};

/// Which physical keyboard the user has
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhysicalLayoutKind {
    /// Standard staggered ANSI keyboard
    StandardAnsi,
    /// Kinesis Advantage 360 Pro split columnar keyboard
    Kinesis360Pro,
}

/// Which logical (character) layout is active
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LogicalLayoutKind {
    Qwerty,
    ColemakDh,
}

/// A finger assignment for a key
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Finger {
    LeftPinky,
    LeftRing,
    LeftMiddle,
    LeftIndex,
    LeftThumb,
    RightThumb,
    RightIndex,
    RightMiddle,
    RightRing,
    RightPinky,
}

/// Which hand a key belongs to
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hand {
    Left,
    Right,
}

impl Finger {
    pub fn hand(self) -> Hand {
        match self {
            Finger::LeftPinky
            | Finger::LeftRing
            | Finger::LeftMiddle
            | Finger::LeftIndex
            | Finger::LeftThumb => Hand::Left,
            _ => Hand::Right,
        }
    }

    /// Whether this is a home row resting finger
    pub fn is_home_finger(self) -> bool {
        !matches!(self, Finger::LeftThumb | Finger::RightThumb)
    }
}

/// A physical key on the keyboard with its position and size
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicalKey {
    /// Unique identifier for this key (e.g., "KeyA", "Space", "ShiftLeft")
    pub id: &'static str,
    /// Row index (0 = top/number row, 1 = top alpha, 2 = home, 3 = bottom)
    pub row: u8,
    /// Column position (in abstract units, supports fractional for stagger)
    pub x: f32,
    /// Row position
    pub y: f32,
    /// Width in key units (1.0 = standard key)
    pub width: f32,
    /// Height in key units
    pub height: f32,
    /// Which finger should press this key
    pub finger: Finger,
    /// Whether this is a home row key (resting position)
    pub is_home: bool,
}

/// A physical keyboard layout (positions of keys)
#[derive(Debug, Clone)]
pub struct PhysicalLayout {
    pub kind: PhysicalLayoutKind,
    pub name: &'static str,
    pub keys: Vec<PhysicalKey>,
    /// Split offset for the right half (only meaningful for split keyboards)
    pub split_gap: f32,
}

/// Mapping from physical key ID to the character it produces
#[derive(Debug, Clone)]
pub struct KeyMapping {
    /// Physical key ID (e.g., "KeyA")
    pub key_id: &'static str,
    /// Character produced without modifier
    pub base: char,
    /// Character produced with Shift
    pub shifted: Option<char>,
}

/// A logical keyboard layout (what characters each key produces)
#[derive(Debug, Clone)]
pub struct LogicalLayout {
    pub kind: LogicalLayoutKind,
    pub name: &'static str,
    pub mappings: Vec<KeyMapping>,
}

impl LogicalLayout {
    /// Find the character for a given physical key ID
    pub fn char_for_key(&self, key_id: &str, shifted: bool) -> Option<char> {
        self.mappings.iter().find(|m| m.key_id == key_id).map(|m| {
            if shifted {
                m.shifted.unwrap_or(m.base)
            } else {
                m.base
            }
        })
    }

    /// Find the physical key ID that produces a given character
    pub fn key_for_char(&self, ch: char) -> Option<(&'static str, bool)> {
        for m in &self.mappings {
            if m.base == ch {
                return Some((m.key_id, false));
            }
            if m.shifted == Some(ch) {
                return Some((m.key_id, true));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finger_hand() {
        assert_eq!(Finger::LeftPinky.hand(), Hand::Left);
        assert_eq!(Finger::LeftIndex.hand(), Hand::Left);
        assert_eq!(Finger::RightPinky.hand(), Hand::Right);
        assert_eq!(Finger::RightThumb.hand(), Hand::Right);
    }

    #[test]
    fn test_finger_is_home() {
        assert!(Finger::LeftIndex.is_home_finger());
        assert!(Finger::RightPinky.is_home_finger());
        assert!(!Finger::LeftThumb.is_home_finger());
        assert!(!Finger::RightThumb.is_home_finger());
    }

    #[test]
    fn test_logical_layout_lookup() {
        let layout = LogicalLayout {
            kind: LogicalLayoutKind::Qwerty,
            name: "test",
            mappings: vec![
                KeyMapping {
                    key_id: "KeyA",
                    base: 'a',
                    shifted: Some('A'),
                },
                KeyMapping {
                    key_id: "Key1",
                    base: '1',
                    shifted: Some('!'),
                },
            ],
        };

        assert_eq!(layout.char_for_key("KeyA", false), Some('a'));
        assert_eq!(layout.char_for_key("KeyA", true), Some('A'));
        assert_eq!(layout.char_for_key("KeyZ", false), None);

        assert_eq!(layout.key_for_char('a'), Some(("KeyA", false)));
        assert_eq!(layout.key_for_char('A'), Some(("KeyA", true)));
        assert_eq!(layout.key_for_char('!'), Some(("Key1", true)));
        assert_eq!(layout.key_for_char('z'), None);
    }
}
