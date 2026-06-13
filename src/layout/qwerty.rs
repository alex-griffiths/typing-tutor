use super::{KeyMapping, LogicalLayout, LogicalLayoutKind};

/// Standard QWERTY logical layout
pub fn qwerty_layout() -> LogicalLayout {
    LogicalLayout {
        kind: LogicalLayoutKind::Qwerty,
        name: "QWERTY",
        mappings: vec![
            // Number row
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
            // Top row
            KeyMapping { key_id: "KeyQ", base: 'q', shifted: Some('Q') },
            KeyMapping { key_id: "KeyW", base: 'w', shifted: Some('W') },
            KeyMapping { key_id: "KeyE", base: 'e', shifted: Some('E') },
            KeyMapping { key_id: "KeyR", base: 'r', shifted: Some('R') },
            KeyMapping { key_id: "KeyT", base: 't', shifted: Some('T') },
            KeyMapping { key_id: "KeyY", base: 'y', shifted: Some('Y') },
            KeyMapping { key_id: "KeyU", base: 'u', shifted: Some('U') },
            KeyMapping { key_id: "KeyI", base: 'i', shifted: Some('I') },
            KeyMapping { key_id: "KeyO", base: 'o', shifted: Some('O') },
            KeyMapping { key_id: "KeyP", base: 'p', shifted: Some('P') },
            KeyMapping { key_id: "BracketLeft", base: '[', shifted: Some('{') },
            KeyMapping { key_id: "BracketRight", base: ']', shifted: Some('}') },
            KeyMapping { key_id: "Backslash", base: '\\', shifted: Some('|') },
            // Home row
            KeyMapping { key_id: "KeyA", base: 'a', shifted: Some('A') },
            KeyMapping { key_id: "KeyS", base: 's', shifted: Some('S') },
            KeyMapping { key_id: "KeyD", base: 'd', shifted: Some('D') },
            KeyMapping { key_id: "KeyF", base: 'f', shifted: Some('F') },
            KeyMapping { key_id: "KeyG", base: 'g', shifted: Some('G') },
            KeyMapping { key_id: "KeyH", base: 'h', shifted: Some('H') },
            KeyMapping { key_id: "KeyJ", base: 'j', shifted: Some('J') },
            KeyMapping { key_id: "KeyK", base: 'k', shifted: Some('K') },
            KeyMapping { key_id: "KeyL", base: 'l', shifted: Some('L') },
            KeyMapping { key_id: "Semicolon", base: ';', shifted: Some(':') },
            KeyMapping { key_id: "Quote", base: '\'', shifted: Some('"') },
            // Bottom row
            KeyMapping { key_id: "KeyZ", base: 'z', shifted: Some('Z') },
            KeyMapping { key_id: "KeyX", base: 'x', shifted: Some('X') },
            KeyMapping { key_id: "KeyC", base: 'c', shifted: Some('C') },
            KeyMapping { key_id: "KeyV", base: 'v', shifted: Some('V') },
            KeyMapping { key_id: "KeyB", base: 'b', shifted: Some('B') },
            KeyMapping { key_id: "KeyN", base: 'n', shifted: Some('N') },
            KeyMapping { key_id: "KeyM", base: 'm', shifted: Some('M') },
            KeyMapping { key_id: "Comma", base: ',', shifted: Some('<') },
            KeyMapping { key_id: "Period", base: '.', shifted: Some('>') },
            KeyMapping { key_id: "Slash", base: '/', shifted: Some('?') },
            // Space
            KeyMapping { key_id: "Space", base: ' ', shifted: None },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_qwerty_has_all_alpha_keys() {
        let layout = qwerty_layout();
        for ch in 'a'..='z' {
            assert!(
                layout.key_for_char(ch).is_some(),
                "QWERTY layout missing character '{ch}'"
            );
        }
    }

    #[test]
    fn test_qwerty_space() {
        let layout = qwerty_layout();
        assert_eq!(layout.char_for_key("Space", false), Some(' '));
    }

    #[test]
    fn test_qwerty_shifted() {
        let layout = qwerty_layout();
        assert_eq!(layout.char_for_key("Digit1", true), Some('!'));
        assert_eq!(layout.char_for_key("KeyA", true), Some('A'));
    }
}
