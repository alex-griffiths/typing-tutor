use std::collections::HashSet;

use chrono::Utc;

use crate::storage::models::{KeyEvent, SessionMode};

/// The core typing engine state machine.
///
/// Tracks the target text, user input, and generates KeyEvents for each
/// keystroke. This is a pure Rust struct with no UI dependencies.
pub struct TypingEngine {
    /// The text the user should type
    target: Vec<char>,
    /// Current position in the target text
    cursor: usize,
    /// Recorded key events
    events: Vec<KeyEvent>,
    /// Timestamp of the last keystroke (for elapsed_ms calculation)
    last_keystroke_ms: Option<i64>,
    /// What mode this engine is operating in
    mode: SessionMode,
    /// Whether the session is complete
    finished: bool,
    /// Flow mode: errors advance cursor instead of blocking
    flow_mode: bool,
    /// Positions that had errors in flow mode (for detecting corrections)
    flow_error_positions: HashSet<usize>,
}

/// Result of processing a keystroke
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeystrokeResult {
    /// Correct key pressed, moved to next character
    Correct,
    /// Wrong key pressed
    Incorrect,
    /// Session is complete (all characters typed)
    Finished,
    /// Session was already finished
    AlreadyFinished,
    /// Keystroke was silently ignored (e.g. leading space)
    Ignored,
    /// Flow mode: wrong key pressed but cursor advanced
    IncorrectAdvanced,
    /// Flow mode: previously errored position now typed correctly
    Corrected,
}

impl TypingEngine {
    /// Create a new typing engine with the given target text.
    pub fn new(target: &str, mode: SessionMode) -> Self {
        Self {
            target: target.chars().collect(),
            cursor: 0,
            events: Vec::new(),
            last_keystroke_ms: None,
            mode,
            finished: false,
            flow_mode: false,
            flow_error_positions: HashSet::new(),
        }
    }

    /// Enable or disable flow mode.
    pub fn set_flow_mode(&mut self, enabled: bool) {
        self.flow_mode = enabled;
    }

    /// Whether flow mode is enabled.
    pub fn flow_mode(&self) -> bool {
        self.flow_mode
    }

    /// Process a keystroke. Returns the result of the keystroke.
    ///
    /// The `typed_char` should already be translated through the KeyMapper
    /// if QWERTY→Colemak-DH translation is active.
    pub fn process_key(&mut self, typed_char: char) -> KeystrokeResult {
        if self.finished {
            return KeystrokeResult::AlreadyFinished;
        }

        if self.cursor >= self.target.len() {
            self.finished = true;
            return KeystrokeResult::Finished;
        }

        let expected = self.target[self.cursor];

        // Ignore leading spaces: when a session starts (or restarts), the user
        // often has a lingering space press from the previous round.  Don't
        // penalise that — just swallow the keystroke silently.
        if self.cursor == 0 && typed_char == ' ' && expected != ' ' {
            return KeystrokeResult::Ignored;
        }

        let correct = typed_char == expected;
        let now = Utc::now();
        let now_ms = now.timestamp_millis();

        let elapsed_ms = if let Some(last) = self.last_keystroke_ms {
            (now_ms - last).max(0) as u64
        } else {
            0
        };
        self.last_keystroke_ms = Some(now_ms);

        self.events.push(KeyEvent {
            expected,
            typed: typed_char,
            correct,
            elapsed_ms,
            timestamp: now,
        });

        if correct {
            let was_corrected = self.flow_mode && self.flow_error_positions.contains(&self.cursor);
            self.cursor += 1;
            if self.cursor >= self.target.len() {
                self.finished = true;
                return KeystrokeResult::Finished;
            }
            if was_corrected {
                KeystrokeResult::Corrected
            } else {
                KeystrokeResult::Correct
            }
        } else if self.flow_mode {
            self.flow_error_positions.insert(self.cursor);
            self.cursor += 1;
            if self.cursor >= self.target.len() {
                self.finished = true;
            }
            KeystrokeResult::IncorrectAdvanced
        } else {
            KeystrokeResult::Incorrect
        }
    }

    /// Get the current position in the target text.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Get the target text.
    pub fn target(&self) -> &[char] {
        &self.target
    }

    /// Get the target text as a string.
    pub fn target_str(&self) -> String {
        self.target.iter().collect()
    }

    /// Get the expected character at the current cursor position.
    pub fn expected_char(&self) -> Option<char> {
        self.target.get(self.cursor).copied()
    }

    /// Get the full target text.
    pub fn target_text(&self) -> String {
        self.target.iter().collect()
    }

    /// Get the typed text so far (correct characters only).
    pub fn typed_text(&self) -> String {
        self.events
            .iter()
            .filter(|e| e.correct)
            .map(|e| e.typed)
            .collect()
    }

    /// Get all events recorded so far.
    pub fn events(&self) -> &[KeyEvent] {
        &self.events
    }

    /// Whether the session is finished.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Get the session mode.
    pub fn mode(&self) -> SessionMode {
        self.mode
    }

    /// Get progress as a fraction (0.0 to 1.0).
    pub fn progress(&self) -> f64 {
        if self.target.is_empty() {
            return 1.0;
        }
        self.cursor as f64 / self.target.len() as f64
    }

    /// Get the number of errors so far.
    pub fn error_count(&self) -> usize {
        self.events.iter().filter(|e| !e.correct).count()
    }

    /// Move cursor back one position (flow mode only).
    /// Returns true if the cursor was moved.
    pub fn process_backspace(&mut self) -> bool {
        if self.flow_mode && self.cursor > 0 {
            self.cursor -= 1;
            self.finished = false;
            true
        } else {
            false
        }
    }

    /// Reset the engine with new target text.
    pub fn reset(&mut self, target: &str) {
        self.target = target.chars().collect();
        self.cursor = 0;
        self.events.clear();
        self.last_keystroke_ms = None;
        self.finished = false;
        self.flow_error_positions.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_correct_typing() {
        let mut engine = TypingEngine::new("hello", SessionMode::FreeTyping);
        assert_eq!(engine.cursor(), 0);
        assert_eq!(engine.expected_char(), Some('h'));

        assert_eq!(engine.process_key('h'), KeystrokeResult::Correct);
        assert_eq!(engine.cursor(), 1);
        assert_eq!(engine.expected_char(), Some('e'));

        assert_eq!(engine.process_key('e'), KeystrokeResult::Correct);
        assert_eq!(engine.process_key('l'), KeystrokeResult::Correct);
        assert_eq!(engine.process_key('l'), KeystrokeResult::Correct);
        assert_eq!(engine.process_key('o'), KeystrokeResult::Finished);

        assert!(engine.is_finished());
        assert_eq!(engine.error_count(), 0);
        assert_eq!(engine.progress(), 1.0);
    }

    #[test]
    fn test_incorrect_key() {
        let mut engine = TypingEngine::new("ab", SessionMode::Lesson);

        assert_eq!(engine.process_key('x'), KeystrokeResult::Incorrect);
        assert_eq!(engine.cursor(), 0); // Doesn't advance
        assert_eq!(engine.error_count(), 1);

        // Correct key works after error
        assert_eq!(engine.process_key('a'), KeystrokeResult::Correct);
        assert_eq!(engine.cursor(), 1);
    }

    #[test]
    fn test_already_finished() {
        let mut engine = TypingEngine::new("a", SessionMode::Drill);
        assert_eq!(engine.process_key('a'), KeystrokeResult::Finished);
        assert_eq!(engine.process_key('b'), KeystrokeResult::AlreadyFinished);
    }

    #[test]
    fn test_progress() {
        let mut engine = TypingEngine::new("abcd", SessionMode::FreeTyping);
        assert_eq!(engine.progress(), 0.0);

        engine.process_key('a');
        assert!((engine.progress() - 0.25).abs() < f64::EPSILON);

        engine.process_key('b');
        assert!((engine.progress() - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_empty_target() {
        let mut engine = TypingEngine::new("", SessionMode::FreeTyping);
        assert_eq!(engine.progress(), 1.0);
        assert_eq!(engine.expected_char(), None);
        assert_eq!(engine.process_key('a'), KeystrokeResult::Finished);
    }

    #[test]
    fn test_events_recorded() {
        let mut engine = TypingEngine::new("ab", SessionMode::Lesson);
        engine.process_key('a'); // correct
        engine.process_key('x'); // incorrect
        engine.process_key('b'); // correct

        let events = engine.events();
        assert_eq!(events.len(), 3);
        assert!(events[0].correct);
        assert_eq!(events[0].expected, 'a');
        assert!(!events[1].correct);
        assert_eq!(events[1].expected, 'b');
        assert_eq!(events[1].typed, 'x');
        assert!(events[2].correct);
    }

    #[test]
    fn test_typed_text() {
        let mut engine = TypingEngine::new("abc", SessionMode::FreeTyping);
        engine.process_key('a');
        engine.process_key('x'); // error, not included
        engine.process_key('b');

        assert_eq!(engine.typed_text(), "ab");
    }

    #[test]
    fn test_reset() {
        let mut engine = TypingEngine::new("abc", SessionMode::FreeTyping);
        engine.process_key('a');
        engine.process_key('b');

        engine.reset("xyz");
        assert_eq!(engine.cursor(), 0);
        assert_eq!(engine.expected_char(), Some('x'));
        assert_eq!(engine.events().len(), 0);
        assert!(!engine.is_finished());
    }

    #[test]
    fn test_spaces_in_target() {
        let mut engine = TypingEngine::new("a b", SessionMode::FreeTyping);
        assert_eq!(engine.process_key('a'), KeystrokeResult::Correct);
        assert_eq!(engine.process_key(' '), KeystrokeResult::Correct);
        assert_eq!(engine.process_key('b'), KeystrokeResult::Finished);
    }

    #[test]
    fn test_leading_space_ignored() {
        let mut engine = TypingEngine::new("abc", SessionMode::Lesson);
        // Space at cursor 0 when expected != ' ' should be silently ignored
        assert_eq!(engine.process_key(' '), KeystrokeResult::Ignored);
        assert_eq!(engine.cursor(), 0); // cursor didn't move
        assert_eq!(engine.events().len(), 0); // no event recorded
        assert_eq!(engine.error_count(), 0);

        // Normal typing still works after
        assert_eq!(engine.process_key('a'), KeystrokeResult::Correct);
        assert_eq!(engine.cursor(), 1);
    }

    #[test]
    fn test_leading_space_not_ignored_when_expected() {
        let mut engine = TypingEngine::new(" ab", SessionMode::Lesson);
        // Space at cursor 0 when expected == ' ' should count normally
        assert_eq!(engine.process_key(' '), KeystrokeResult::Correct);
        assert_eq!(engine.cursor(), 1);
        assert_eq!(engine.events().len(), 1);
    }

    #[test]
    fn test_error_count_with_multiple_errors() {
        let mut engine = TypingEngine::new("abc", SessionMode::Drill);
        engine.process_key('x'); // error
        engine.process_key('y'); // error
        engine.process_key('a'); // correct
        engine.process_key('b'); // correct
        engine.process_key('z'); // error
        engine.process_key('c'); // correct

        assert_eq!(engine.error_count(), 3);
        assert!(engine.is_finished());
    }

    #[test]
    fn test_flow_mode_advances_on_error() {
        let mut engine = TypingEngine::new("abc", SessionMode::Lesson);
        engine.set_flow_mode(true);

        assert_eq!(engine.process_key('x'), KeystrokeResult::IncorrectAdvanced);
        assert_eq!(engine.cursor(), 1); // cursor advanced despite error
        assert_eq!(engine.error_count(), 1);

        assert_eq!(engine.process_key('b'), KeystrokeResult::Correct);
        assert_eq!(engine.cursor(), 2);
    }

    #[test]
    fn test_flow_mode_backspace() {
        let mut engine = TypingEngine::new("abc", SessionMode::Lesson);
        engine.set_flow_mode(true);

        // Type wrong char at position 0
        assert_eq!(engine.process_key('x'), KeystrokeResult::IncorrectAdvanced);
        assert_eq!(engine.cursor(), 1);

        // Backspace to position 0
        assert!(engine.process_backspace());
        assert_eq!(engine.cursor(), 0);

        // Retype correctly — should be Corrected
        assert_eq!(engine.process_key('a'), KeystrokeResult::Corrected);
        assert_eq!(engine.cursor(), 1);
    }

    #[test]
    fn test_flow_mode_backspace_at_start() {
        let mut engine = TypingEngine::new("abc", SessionMode::Lesson);
        engine.set_flow_mode(true);

        // Can't backspace at position 0
        assert!(!engine.process_backspace());
        assert_eq!(engine.cursor(), 0);
    }

    #[test]
    fn test_flow_mode_finish_on_error() {
        let mut engine = TypingEngine::new("ab", SessionMode::Lesson);
        engine.set_flow_mode(true);

        assert_eq!(engine.process_key('a'), KeystrokeResult::Correct);
        assert_eq!(engine.process_key('x'), KeystrokeResult::IncorrectAdvanced);
        assert!(engine.is_finished());
    }

    #[test]
    fn test_flow_mode_no_off_by_one() {
        let mut engine = TypingEngine::new("hello", SessionMode::Lesson);
        engine.set_flow_mode(true);

        // Type h correctly
        assert_eq!(engine.process_key('h'), KeystrokeResult::Correct);
        // Type wrong char at position 1 (expected 'e')
        assert_eq!(engine.process_key('x'), KeystrokeResult::IncorrectAdvanced);
        // Cursor is at 2, expected 'l'
        assert_eq!(engine.expected_char(), Some('l'));
        assert_eq!(engine.process_key('l'), KeystrokeResult::Correct);
        assert_eq!(engine.expected_char(), Some('l')); // second l
        assert_eq!(engine.process_key('l'), KeystrokeResult::Correct);
        assert_eq!(engine.expected_char(), Some('o'));
        assert_eq!(engine.process_key('o'), KeystrokeResult::Finished);
        assert!(engine.is_finished());
        assert_eq!(engine.error_count(), 1);
    }

    #[test]
    fn test_backspace_disabled_without_flow_mode() {
        let mut engine = TypingEngine::new("abc", SessionMode::Lesson);
        engine.process_key('a');
        assert!(!engine.process_backspace());
        assert_eq!(engine.cursor(), 1);
    }
}
