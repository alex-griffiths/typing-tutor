use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Whether the user is focusing on accuracy or speed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalFocus {
    Accuracy,
    Speed,
}

impl Default for GoalFocus {
    fn default() -> Self {
        GoalFocus::Accuracy
    }
}

/// Per-user settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub user_id: String,
    pub lesson_focus: GoalFocus,
    pub drill_focus: GoalFocus,
    pub free_typing_focus: GoalFocus,
    /// When true, errors don't block cursor advancement
    pub flow_mode: bool,
}

/// A completed typing session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypingSession {
    pub id: String,
    pub user_id: String,
    pub mode: SessionMode,
    pub level: Option<u32>,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub target_text: String,
    pub typed_text: String,
    pub wpm: f64,
    pub accuracy: f64,
    /// Per-keystroke events within this session
    pub key_events: Vec<KeyEvent>,
}

/// What mode the session was in
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionMode {
    Lesson,
    Drill,
    FreeTyping,
}

/// A single keystroke event within a session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyEvent {
    /// The character that was expected
    pub expected: char,
    /// The character that was typed
    pub typed: char,
    /// Whether this was correct
    pub correct: bool,
    /// Time since the previous keystroke (milliseconds)
    pub elapsed_ms: u64,
    /// Timestamp of this event
    pub timestamp: DateTime<Utc>,
}

/// Aggregated statistics for a single key
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyStat {
    pub user_id: String,
    pub character: char,
    pub total_presses: u64,
    pub correct_presses: u64,
    pub average_time_ms: f64,
    pub last_updated: DateTime<Utc>,
}

impl KeyStat {
    pub fn accuracy(&self) -> f64 {
        if self.total_presses == 0 {
            0.0
        } else {
            self.correct_presses as f64 / self.total_presses as f64
        }
    }
}

/// User's progress through the lesson plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonProgress {
    pub user_id: String,
    /// Current lesson level (index into the lesson sequence)
    pub current_level: u32,
    /// Characters unlocked so far
    pub unlocked_chars: Vec<char>,
    /// Number of sessions completed at the current level
    pub sessions_at_level: u32,
    /// Accuracy threshold met for advancement
    pub accuracy_threshold_met: bool,
    /// Sum of accuracy values across sessions at this level (for computing average)
    pub accuracy_sum: f64,
    pub last_updated: DateTime<Utc>,
}

/// Best performance stats for a lesson level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelBest {
    pub level: u32,
    pub best_accuracy: f64,
    pub best_wpm: f64,
}

/// Average performance stats for a lesson level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelAverage {
    pub level: u32,
    pub avg_accuracy: f64,
    pub avg_wpm: f64,
}

/// Spaced repetition data for a single key (SM-2 variant)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpacedRepetitionEntry {
    pub user_id: String,
    pub character: char,
    /// Easiness factor (starts at 2.5)
    pub easiness: f64,
    /// Number of consecutive correct responses
    pub consecutive_correct: u32,
    /// Current interval in minutes
    pub interval_minutes: f64,
    /// When this key is next due for review
    pub next_review: DateTime<Utc>,
    pub last_reviewed: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_stat_accuracy() {
        let stat = KeyStat {
            user_id: "test".into(),
            character: 'a',
            total_presses: 100,
            correct_presses: 95,
            average_time_ms: 150.0,
            last_updated: Utc::now(),
        };
        assert!((stat.accuracy() - 0.95).abs() < f64::EPSILON);
    }

    #[test]
    fn test_key_stat_accuracy_zero_presses() {
        let stat = KeyStat {
            user_id: "test".into(),
            character: 'a',
            total_presses: 0,
            correct_presses: 0,
            average_time_ms: 0.0,
            last_updated: Utc::now(),
        };
        assert!((stat.accuracy() - 0.0).abs() < f64::EPSILON);
    }
}
