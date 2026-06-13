use super::{Finger, PhysicalKey, PhysicalLayout, PhysicalLayoutKind};

/// Kinesis Advantage 360 Pro physical layout
///
/// This is a split columnar (ortholinear) keyboard with:
/// - No row stagger (columns are vertically aligned)
/// - Column stagger (columns offset vertically based on finger length)
/// - Split into left and right halves with a gap
/// - Thumb clusters on each half
///
/// Each half has 6 columns. The column stagger (vertical offsets) for each
/// column index within a half:
///   Col 0 (outer pinky): +0.5
///   Col 1 (pinky):       +0.25
///   Col 2 (ring):        0.0
///   Col 3 (middle):      -0.25 (highest)
///   Col 4 (index):       0.0
///   Col 5 (inner):       +0.25
///
/// Note: stagger values are added to y. Lower y = higher on screen.
pub fn kinesis360_layout() -> PhysicalLayout {
    // Stagger offsets per column (col 0 = outermost, col 5 = innermost)
    // These approximate the Kinesis 360's columnar stagger
    let col_stagger: [f32; 6] = [0.5, 0.25, 0.0, -0.25, 0.0, 0.25];

    let mut keys = Vec::new();

    // Helper to add a row of keys for one half
    let add_row = |keys: &mut Vec<PhysicalKey>,
                   row: u8,
                   base_y: f32,
                   x_offset: f32,
                   stagger: &[f32; 6],
                   key_defs: &[(&'static str, Finger, bool)]| {
        for (col, (id, finger, is_home)) in key_defs.iter().enumerate() {
            keys.push(PhysicalKey {
                id,
                row,
                x: x_offset + col as f32,
                y: base_y + stagger[col],
                width: 1.0,
                height: 1.0,
                finger: *finger,
                is_home: *is_home,
            });
        }
    };

    // === LEFT HALF (columns 0-5) ===

    // Number row
    add_row(&mut keys, 0, 0.0, 0.0, &col_stagger, &[
        ("Equal",  Finger::LeftPinky,  false),
        ("Digit1", Finger::LeftPinky,  false),
        ("Digit2", Finger::LeftRing,   false),
        ("Digit3", Finger::LeftMiddle, false),
        ("Digit4", Finger::LeftIndex,  false),
        ("Digit5", Finger::LeftIndex,  false),
    ]);

    // Top row
    add_row(&mut keys, 1, 1.0, 0.0, &col_stagger, &[
        ("Tab",  Finger::LeftPinky,  false),
        ("KeyQ", Finger::LeftPinky,  false),
        ("KeyW", Finger::LeftRing,   false),
        ("KeyE", Finger::LeftMiddle, false),
        ("KeyR", Finger::LeftIndex,  false),
        ("KeyT", Finger::LeftIndex,  false),
    ]);

    // Home row
    add_row(&mut keys, 2, 2.0, 0.0, &col_stagger, &[
        ("CapsLock", Finger::LeftPinky,  false),
        ("KeyA",     Finger::LeftPinky,  true),
        ("KeyS",     Finger::LeftRing,   true),
        ("KeyD",     Finger::LeftMiddle, true),
        ("KeyF",     Finger::LeftIndex,  true),
        ("KeyG",     Finger::LeftIndex,  false),
    ]);

    // Bottom row
    add_row(&mut keys, 3, 3.0, 0.0, &col_stagger, &[
        ("ShiftLeft", Finger::LeftPinky,  false),
        ("KeyZ",      Finger::LeftPinky,  false),
        ("KeyX",      Finger::LeftRing,   false),
        ("KeyC",      Finger::LeftMiddle, false),
        ("KeyV",      Finger::LeftIndex,  false),
        ("KeyB",      Finger::LeftIndex,  false),
    ]);

    // Left thumb cluster
    keys.push(PhysicalKey {
        id: "Space",
        row: 4,
        x: 3.5,
        y: 4.5,
        width: 1.0,
        height: 1.5,
        finger: Finger::LeftThumb,
        is_home: false,
    });
    keys.push(PhysicalKey {
        id: "Backspace",
        row: 4,
        x: 4.5,
        y: 4.5,
        width: 1.0,
        height: 1.5,
        finger: Finger::LeftThumb,
        is_home: false,
    });

    // === RIGHT HALF ===
    let right_offset = 8.0;
    // Mirror: inner to pinky
    let right_stagger: [f32; 6] = [0.25, 0.0, -0.25, 0.0, 0.25, 0.5];

    // Number row
    add_row(&mut keys, 0, 0.0, right_offset, &right_stagger, &[
        ("Digit6", Finger::RightIndex,  false),
        ("Digit7", Finger::RightIndex,  false),
        ("Digit8", Finger::RightMiddle, false),
        ("Digit9", Finger::RightRing,   false),
        ("Digit0", Finger::RightPinky,  false),
        ("Minus",  Finger::RightPinky,  false),
    ]);

    // Top row
    add_row(&mut keys, 1, 1.0, right_offset, &right_stagger, &[
        ("KeyY",         Finger::RightIndex,  false),
        ("KeyU",         Finger::RightIndex,  false),
        ("KeyI",         Finger::RightMiddle, false),
        ("KeyO",         Finger::RightRing,   false),
        ("KeyP",         Finger::RightPinky,  false),
        ("BracketLeft",  Finger::RightPinky,  false),
    ]);

    // Home row
    add_row(&mut keys, 2, 2.0, right_offset, &right_stagger, &[
        ("KeyH",      Finger::RightIndex,  false),
        ("KeyJ",      Finger::RightIndex,  true),
        ("KeyK",      Finger::RightMiddle, true),
        ("KeyL",      Finger::RightRing,   true),
        ("Semicolon", Finger::RightPinky,  true),
        ("Quote",     Finger::RightPinky,  false),
    ]);

    // Bottom row
    add_row(&mut keys, 3, 3.0, right_offset, &right_stagger, &[
        ("KeyN",       Finger::RightIndex,  false),
        ("KeyM",       Finger::RightIndex,  false),
        ("Comma",      Finger::RightMiddle, false),
        ("Period",     Finger::RightRing,   false),
        ("Slash",      Finger::RightPinky,  false),
        ("ShiftRight", Finger::RightPinky,  false),
    ]);

    // Right thumb cluster
    keys.push(PhysicalKey {
        id: "Enter",
        row: 4,
        x: right_offset + 1.0,
        y: 4.5,
        width: 1.0,
        height: 1.5,
        finger: Finger::RightThumb,
        is_home: false,
    });
    keys.push(PhysicalKey {
        id: "Backslash",
        row: 4,
        x: right_offset + 2.0,
        y: 4.5,
        width: 1.0,
        height: 1.5,
        finger: Finger::RightThumb,
        is_home: false,
    });

    PhysicalLayout {
        kind: PhysicalLayoutKind::Kinesis360Pro,
        name: "Kinesis Advantage 360 Pro",
        keys,
        split_gap: 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kinesis360_has_all_alpha_keys() {
        let layout = kinesis360_layout();
        let alpha_keys = [
            "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG",
            "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN",
            "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU",
            "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ",
        ];
        for key_id in alpha_keys {
            assert!(
                layout.keys.iter().any(|k| k.id == key_id),
                "Kinesis 360 layout missing key '{key_id}'"
            );
        }
    }

    #[test]
    fn test_kinesis360_is_split() {
        let layout = kinesis360_layout();
        assert!(layout.split_gap > 0.0);

        let left_a = layout.keys.iter().find(|k| k.id == "KeyA").unwrap();
        let right_j = layout.keys.iter().find(|k| k.id == "KeyJ").unwrap();
        assert!(left_a.x < right_j.x);
    }

    #[test]
    fn test_kinesis360_columnar_stagger() {
        let layout = kinesis360_layout();
        // Middle finger column (col 3) should have lowest y (highest on screen)
        // KeyD = left middle, KeyS = left ring, KeyF = left index
        let d_key = layout.keys.iter().find(|k| k.id == "KeyD").unwrap();
        let s_key = layout.keys.iter().find(|k| k.id == "KeyS").unwrap();
        let f_key = layout.keys.iter().find(|k| k.id == "KeyF").unwrap();

        assert!(
            d_key.y < s_key.y,
            "Middle finger (y={}) should be higher than ring (y={})", d_key.y, s_key.y
        );
        assert!(
            d_key.y < f_key.y,
            "Middle finger (y={}) should be higher than index (y={})", d_key.y, f_key.y
        );
    }

    #[test]
    fn test_kinesis360_home_row_keys() {
        let layout = kinesis360_layout();
        let home_keys = ["KeyA", "KeyS", "KeyD", "KeyF", "KeyJ", "KeyK", "KeyL", "Semicolon"];
        for key_id in home_keys {
            let key = layout.keys.iter().find(|k| k.id == key_id).unwrap();
            assert!(key.is_home, "Key '{key_id}' should be home row on Kinesis 360");
        }
    }

    #[test]
    fn test_kinesis360_all_main_keys_uniform_size() {
        let layout = kinesis360_layout();
        for key in &layout.keys {
            if key.row < 4 {
                assert_eq!(
                    key.width, 1.0,
                    "Key '{}' should be standard width on columnar board", key.id
                );
            }
        }
    }

    #[test]
    fn test_kinesis360_has_thumb_clusters() {
        let layout = kinesis360_layout();
        let thumb_keys: Vec<_> = layout.keys.iter()
            .filter(|k| matches!(k.finger, Finger::LeftThumb | Finger::RightThumb))
            .collect();
        assert!(thumb_keys.len() >= 4, "Should have thumb cluster keys on both halves");
    }

    #[test]
    fn test_kinesis360_right_half_mirrors_stagger() {
        let layout = kinesis360_layout();
        // Right middle finger (KeyK) should be highest in its row too
        let k_key = layout.keys.iter().find(|k| k.id == "KeyK").unwrap();
        let j_key = layout.keys.iter().find(|k| k.id == "KeyJ").unwrap();
        let l_key = layout.keys.iter().find(|k| k.id == "KeyL").unwrap();

        assert!(
            k_key.y < j_key.y,
            "Right middle (y={}) should be higher than right index (y={})", k_key.y, j_key.y
        );
        assert!(
            k_key.y < l_key.y,
            "Right middle (y={}) should be higher than right ring (y={})", k_key.y, l_key.y
        );
    }
}
