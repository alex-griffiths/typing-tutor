use super::{Finger, PhysicalKey, PhysicalLayout, PhysicalLayoutKind};

/// Standard ANSI staggered keyboard physical layout
///
/// Key positions use a coordinate system where 1.0 = one standard key width.
/// The stagger offsets are:
///   Number row: 0.0
///   Top row:    0.5 (after Tab)
///   Home row:   0.75 (after CapsLock)
///   Bottom row: 1.25 (after Shift)
pub fn standard_ansi_layout() -> PhysicalLayout {
    PhysicalLayout {
        kind: PhysicalLayoutKind::StandardAnsi,
        name: "Standard ANSI",
        split_gap: 0.0,
        keys: vec![
            // === Number row (row 0) ===
            PhysicalKey { id: "Backquote", row: 0, x: 0.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "Digit1", row: 0, x: 1.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "Digit2", row: 0, x: 2.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftRing, is_home: false },
            PhysicalKey { id: "Digit3", row: 0, x: 3.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftMiddle, is_home: false },
            PhysicalKey { id: "Digit4", row: 0, x: 4.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "Digit5", row: 0, x: 5.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "Digit6", row: 0, x: 6.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "Digit7", row: 0, x: 7.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "Digit8", row: 0, x: 8.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightMiddle, is_home: false },
            PhysicalKey { id: "Digit9", row: 0, x: 9.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightRing, is_home: false },
            PhysicalKey { id: "Digit0", row: 0, x: 10.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "Minus", row: 0, x: 11.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "Equal", row: 0, x: 12.0, y: 0.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "Backspace", row: 0, x: 13.0, y: 0.0, width: 2.0, height: 1.0, finger: Finger::RightPinky, is_home: false },

            // === Top row (row 1) - stagger 0.5 after Tab ===
            PhysicalKey { id: "Tab", row: 1, x: 0.0, y: 1.0, width: 1.5, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "KeyQ", row: 1, x: 1.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "KeyW", row: 1, x: 2.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::LeftRing, is_home: false },
            PhysicalKey { id: "KeyE", row: 1, x: 3.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::LeftMiddle, is_home: false },
            PhysicalKey { id: "KeyR", row: 1, x: 4.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "KeyT", row: 1, x: 5.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "KeyY", row: 1, x: 6.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "KeyU", row: 1, x: 7.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "KeyI", row: 1, x: 8.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightMiddle, is_home: false },
            PhysicalKey { id: "KeyO", row: 1, x: 9.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightRing, is_home: false },
            PhysicalKey { id: "KeyP", row: 1, x: 10.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "BracketLeft", row: 1, x: 11.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "BracketRight", row: 1, x: 12.5, y: 1.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "Backslash", row: 1, x: 13.5, y: 1.0, width: 1.5, height: 1.0, finger: Finger::RightPinky, is_home: false },

            // === Home row (row 2) - stagger 0.75 after CapsLock ===
            PhysicalKey { id: "CapsLock", row: 2, x: 0.0, y: 2.0, width: 1.75, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "KeyA", row: 2, x: 1.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::LeftPinky, is_home: true },
            PhysicalKey { id: "KeyS", row: 2, x: 2.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::LeftRing, is_home: true },
            PhysicalKey { id: "KeyD", row: 2, x: 3.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::LeftMiddle, is_home: true },
            PhysicalKey { id: "KeyF", row: 2, x: 4.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: true },
            PhysicalKey { id: "KeyG", row: 2, x: 5.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "KeyH", row: 2, x: 6.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "KeyJ", row: 2, x: 7.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: true },
            PhysicalKey { id: "KeyK", row: 2, x: 8.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightMiddle, is_home: true },
            PhysicalKey { id: "KeyL", row: 2, x: 9.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightRing, is_home: true },
            PhysicalKey { id: "Semicolon", row: 2, x: 10.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: true },
            PhysicalKey { id: "Quote", row: 2, x: 11.75, y: 2.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "Enter", row: 2, x: 12.75, y: 2.0, width: 2.25, height: 1.0, finger: Finger::RightPinky, is_home: false },

            // === Bottom row (row 3) - stagger 1.25 after Shift ===
            PhysicalKey { id: "ShiftLeft", row: 3, x: 0.0, y: 3.0, width: 2.25, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "KeyZ", row: 3, x: 2.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::LeftPinky, is_home: false },
            PhysicalKey { id: "KeyX", row: 3, x: 3.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::LeftRing, is_home: false },
            PhysicalKey { id: "KeyC", row: 3, x: 4.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::LeftMiddle, is_home: false },
            PhysicalKey { id: "KeyV", row: 3, x: 5.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "KeyB", row: 3, x: 6.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::LeftIndex, is_home: false },
            PhysicalKey { id: "KeyN", row: 3, x: 7.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "KeyM", row: 3, x: 8.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::RightIndex, is_home: false },
            PhysicalKey { id: "Comma", row: 3, x: 9.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::RightMiddle, is_home: false },
            PhysicalKey { id: "Period", row: 3, x: 10.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::RightRing, is_home: false },
            PhysicalKey { id: "Slash", row: 3, x: 11.25, y: 3.0, width: 1.0, height: 1.0, finger: Finger::RightPinky, is_home: false },
            PhysicalKey { id: "ShiftRight", row: 3, x: 12.25, y: 3.0, width: 2.75, height: 1.0, finger: Finger::RightPinky, is_home: false },

            // === Space row (row 4) ===
            PhysicalKey { id: "Space", row: 4, x: 3.75, y: 4.0, width: 6.25, height: 1.0, finger: Finger::RightThumb, is_home: false },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_standard_ansi_has_all_alpha_keys() {
        let layout = standard_ansi_layout();
        let alpha_keys = [
            "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG",
            "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN",
            "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU",
            "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ",
        ];
        for key_id in alpha_keys {
            assert!(
                layout.keys.iter().any(|k| k.id == key_id),
                "Standard ANSI layout missing key '{key_id}'"
            );
        }
    }

    #[test]
    fn test_home_row_keys_marked() {
        let layout = standard_ansi_layout();
        let home_keys = ["KeyA", "KeyS", "KeyD", "KeyF", "KeyJ", "KeyK", "KeyL", "Semicolon"];
        for key_id in home_keys {
            let key = layout.keys.iter().find(|k| k.id == key_id).unwrap();
            assert!(key.is_home, "Key '{key_id}' should be marked as home row");
        }
    }

    #[test]
    fn test_non_home_keys_not_marked() {
        let layout = standard_ansi_layout();
        let non_home = ["KeyQ", "KeyZ", "Space", "Digit1"];
        for key_id in non_home {
            let key = layout.keys.iter().find(|k| k.id == key_id).unwrap();
            assert!(!key.is_home, "Key '{key_id}' should NOT be marked as home row");
        }
    }

    #[test]
    fn test_space_key_dimensions() {
        let layout = standard_ansi_layout();
        let space = layout.keys.iter().find(|k| k.id == "Space").unwrap();
        assert!(space.width > 5.0, "Space bar should be wide");
    }
}
