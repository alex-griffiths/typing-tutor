use super::{KeyMapping, LogicalLayout, LogicalLayoutKind};

/// Colemak-DH logical layout (ANSI variant)
///
/// Colemak-DH modifies Colemak by moving D and H to more comfortable positions:
/// - D moves to the position of QWERTY's G
/// - H moves to the position of QWERTY's M
///
/// Home row (left to right): A R S T D  H N E I O
/// Note: On the standard ANSI staggered keyboard, the bottom row is
///       Z X C V B  K M , . /
///       (V stays, B moves to QWERTY-D position is wrong - let me restate)
///
/// Colemak-DH ANSI:
///   Top:    Q W F P B  J L U Y ;
///   Home:   A R S T G  M N E I O
///   Bottom: Z X C D V  K H , . /
pub fn colemak_dh_layout() -> LogicalLayout {
    LogicalLayout {
        kind: LogicalLayoutKind::ColemakDh,
        name: "Colemak-DH",
        mappings: vec![
            // Number row (same as QWERTY)
            KeyMapping { key_id: "Backquote", base: '`', shifted: Some('~') },
            KeyMapping { key_id: "Digit1", base: '1', shifted: Some('!') },
            KeyMapping { key_id: "Digit2", base: '2', shifted: Some('@') },
            KeyMapping { key_id: "Digit3", base: '3', shifted: Some('#') },
            KeyMapping { key_id: "Digit4", base: '4', shifted: Some('$') },
            KeyMapping { key_id: "Digit5", base: '5', shifted: Some('%') },
            KeyMapping { key_id: "Digit6", base: '6', shifted: Some('^') },
            KeyMapping { key_id: "Digit7", base: '7', shifted: Some('&') },
            KeyMapping { key_id: "Digit8", base: '8', shifted: Some('*') },
            KeyMapping { key_id: "Digit9", base: '9', shifted: Some('(') },
            KeyMapping { key_id: "Digit0", base: '0', shifted: Some(')') },
            KeyMapping { key_id: "Minus", base: '-', shifted: Some('_') },
            KeyMapping { key_id: "Equal", base: '=', shifted: Some('+') },
            // Top row: Q W F P B J L U Y ;
            KeyMapping { key_id: "KeyQ", base: 'q', shifted: Some('Q') },
            KeyMapping { key_id: "KeyW", base: 'w', shifted: Some('W') },
            KeyMapping { key_id: "KeyE", base: 'f', shifted: Some('F') },
            KeyMapping { key_id: "KeyR", base: 'p', shifted: Some('P') },
            KeyMapping { key_id: "KeyT", base: 'b', shifted: Some('B') },
            KeyMapping { key_id: "KeyY", base: 'j', shifted: Some('J') },
            KeyMapping { key_id: "KeyU", base: 'l', shifted: Some('L') },
            KeyMapping { key_id: "KeyI", base: 'u', shifted: Some('U') },
            KeyMapping { key_id: "KeyO", base: 'y', shifted: Some('Y') },
            KeyMapping { key_id: "KeyP", base: ';', shifted: Some(':') },
            KeyMapping { key_id: "BracketLeft", base: '[', shifted: Some('{') },
            KeyMapping { key_id: "BracketRight", base: ']', shifted: Some('}') },
            KeyMapping { key_id: "Backslash", base: '\\', shifted: Some('|') },
            // Home row: A R S T G M N E I O '
            KeyMapping { key_id: "KeyA", base: 'a', shifted: Some('A') },
            KeyMapping { key_id: "KeyS", base: 'r', shifted: Some('R') },
            KeyMapping { key_id: "KeyD", base: 's', shifted: Some('S') },
            KeyMapping { key_id: "KeyF", base: 't', shifted: Some('T') },
            KeyMapping { key_id: "KeyG", base: 'g', shifted: Some('G') },
            KeyMapping { key_id: "KeyH", base: 'm', shifted: Some('M') },
            KeyMapping { key_id: "KeyJ", base: 'n', shifted: Some('N') },
            KeyMapping { key_id: "KeyK", base: 'e', shifted: Some('E') },
            KeyMapping { key_id: "KeyL", base: 'i', shifted: Some('I') },
            KeyMapping { key_id: "Semicolon", base: 'o', shifted: Some('O') },
            KeyMapping { key_id: "Quote", base: '\'', shifted: Some('"') },
            // Bottom row: Z X C D V K H , . /
            KeyMapping { key_id: "KeyZ", base: 'z', shifted: Some('Z') },
            KeyMapping { key_id: "KeyX", base: 'x', shifted: Some('X') },
            KeyMapping { key_id: "KeyC", base: 'c', shifted: Some('C') },
            KeyMapping { key_id: "KeyV", base: 'd', shifted: Some('D') },
            KeyMapping { key_id: "KeyB", base: 'v', shifted: Some('V') },
            KeyMapping { key_id: "KeyN", base: 'k', shifted: Some('K') },
            KeyMapping { key_id: "KeyM", base: 'h', shifted: Some('H') },
            KeyMapping { key_id: "Comma", base: ',', shifted: Some('<') },
            KeyMapping { key_id: "Period", base: '.', shifted: Some('>') },
            KeyMapping { key_id: "Slash", base: '/', shifted: Some('?') },
            // Space
            KeyMapping { key_id: "Space", base: ' ', shifted: None },
        ],
    }
}

/// Colemak-DH matrix/ortholinear variant (for Kinesis 360 Pro and similar)
///
/// The matrix variant differs from ANSI in the bottom row:
///   Bottom: X C D   V Z  ; H , . /
/// Wait - actually Colemak-DH for matrix is the same key assignments but
/// on an ortholinear board the DH mod places D and H differently.
///
/// For matrix keyboards, Colemak-DH is:
///   Top:    Q W F P B  J L U Y ;
///   Home:   A R S T G  M N E I O
///   Bottom: Z X C D V  K H , . /
///
/// This is actually the same mapping as the ANSI variant for the characters.
/// The physical key positions differ (no stagger), which is handled by the
/// physical layout, not the logical layout.
pub fn colemak_dh_matrix_layout() -> LogicalLayout {
    // The logical mapping is the same - the physical layout handles the
    // difference between staggered and matrix
    let mut layout = colemak_dh_layout();
    layout.name = "Colemak-DH (Matrix)";
    layout
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_colemak_dh_has_all_alpha_keys() {
        let layout = colemak_dh_layout();
        for ch in 'a'..='z' {
            assert!(
                layout.key_for_char(ch).is_some(),
                "Colemak-DH layout missing character '{ch}'"
            );
        }
    }

    #[test]
    fn test_colemak_dh_home_row() {
        let layout = colemak_dh_layout();
        // Home row: A R S T G  M N E I O
        assert_eq!(layout.char_for_key("KeyA", false), Some('a'));
        assert_eq!(layout.char_for_key("KeyS", false), Some('r'));
        assert_eq!(layout.char_for_key("KeyD", false), Some('s'));
        assert_eq!(layout.char_for_key("KeyF", false), Some('t'));
        assert_eq!(layout.char_for_key("KeyG", false), Some('g'));
        assert_eq!(layout.char_for_key("KeyH", false), Some('m'));
        assert_eq!(layout.char_for_key("KeyJ", false), Some('n'));
        assert_eq!(layout.char_for_key("KeyK", false), Some('e'));
        assert_eq!(layout.char_for_key("KeyL", false), Some('i'));
        assert_eq!(layout.char_for_key("Semicolon", false), Some('o'));
    }

    #[test]
    fn test_colemak_dh_top_row() {
        let layout = colemak_dh_layout();
        // Top: Q W F P B J L U Y ;
        assert_eq!(layout.char_for_key("KeyQ", false), Some('q'));
        assert_eq!(layout.char_for_key("KeyW", false), Some('w'));
        assert_eq!(layout.char_for_key("KeyE", false), Some('f'));
        assert_eq!(layout.char_for_key("KeyR", false), Some('p'));
        assert_eq!(layout.char_for_key("KeyT", false), Some('b'));
        assert_eq!(layout.char_for_key("KeyY", false), Some('j'));
        assert_eq!(layout.char_for_key("KeyU", false), Some('l'));
        assert_eq!(layout.char_for_key("KeyI", false), Some('u'));
        assert_eq!(layout.char_for_key("KeyO", false), Some('y'));
        assert_eq!(layout.char_for_key("KeyP", false), Some(';'));
    }

    #[test]
    fn test_colemak_dh_bottom_row() {
        let layout = colemak_dh_layout();
        // Bottom: Z X C D V K H , . /
        assert_eq!(layout.char_for_key("KeyZ", false), Some('z'));
        assert_eq!(layout.char_for_key("KeyX", false), Some('x'));
        assert_eq!(layout.char_for_key("KeyC", false), Some('c'));
        assert_eq!(layout.char_for_key("KeyV", false), Some('d'));
        assert_eq!(layout.char_for_key("KeyB", false), Some('v'));
        assert_eq!(layout.char_for_key("KeyN", false), Some('k'));
        assert_eq!(layout.char_for_key("KeyM", false), Some('h'));
    }

    #[test]
    fn test_colemak_dh_number_row_unchanged() {
        let qwerty = super::super::qwerty_layout();
        let colemak = colemak_dh_layout();

        for digit in ["Digit1", "Digit2", "Digit3", "Digit4", "Digit5",
                       "Digit6", "Digit7", "Digit8", "Digit9", "Digit0"] {
            assert_eq!(
                qwerty.char_for_key(digit, false),
                colemak.char_for_key(digit, false),
                "Number row should be identical for {digit}"
            );
        }
    }
}
