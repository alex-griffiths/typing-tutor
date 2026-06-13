use chrono::{Duration, Utc};

use crate::storage::models::SpacedRepetitionEntry;

/// SM-2 inspired spaced repetition algorithm for individual keys.
///
/// Each key has:
/// - An easiness factor (starts at 2.5, minimum 1.3)
/// - A consecutive correct count
/// - An interval until next review
///
/// After each practice, the key is graded 0-5 based on performance:
///   0 = complete miss (wrong key)
///   1 = wrong key, but corrected quickly
///   2 = correct but very slow
///   3 = correct with some hesitation
///   4 = correct with good speed
///   5 = correct instantly

/// Grade a key press based on correctness and response time.
pub fn grade_key_press(correct: bool, elapsed_ms: u64, baseline_ms: f64) -> u8 {
    if !correct {
        return if elapsed_ms < 500 { 1 } else { 0 };
    }

    let ratio = elapsed_ms as f64 / baseline_ms;
    if ratio > 3.0 {
        2
    } else if ratio > 2.0 {
        3
    } else if ratio > 1.2 {
        4
    } else {
        5
    }
}

/// Update a spaced repetition entry based on a grade (0-5).
///
/// Returns the updated entry. Does not persist it - caller is responsible
/// for saving to storage.
pub fn update_entry(entry: &SpacedRepetitionEntry, grade: u8) -> SpacedRepetitionEntry {
    let mut updated = entry.clone();
    let now = Utc::now();
    updated.last_reviewed = now;

    if grade < 3 {
        // Failed: reset consecutive count, short interval
        updated.consecutive_correct = 0;
        updated.interval_minutes = 1.0; // Review again in 1 minute
    } else {
        // Passed: increase interval based on easiness
        updated.consecutive_correct += 1;

        updated.interval_minutes = match updated.consecutive_correct {
            1 => 1.0,
            2 => 6.0,
            _ => entry.interval_minutes * entry.easiness,
        };
    }

    // Update easiness factor
    let grade_f = grade as f64;
    updated.easiness =
        (entry.easiness + (0.1 - (5.0 - grade_f) * (0.08 + (5.0 - grade_f) * 0.02))).max(1.3);

    // Set next review time
    updated.next_review = now + Duration::milliseconds((updated.interval_minutes * 60_000.0) as i64);

    updated
}

/// Create a new entry for a character that hasn't been seen before.
pub fn new_entry(user_id: &str, character: char) -> SpacedRepetitionEntry {
    let now = Utc::now();
    SpacedRepetitionEntry {
        user_id: user_id.to_string(),
        character,
        easiness: 2.5,
        consecutive_correct: 0,
        interval_minutes: 0.0,
        next_review: now, // Due immediately
        last_reviewed: now,
    }
}

/// Get characters that are due for review, sorted by most overdue first.
pub fn due_for_review(entries: &[SpacedRepetitionEntry]) -> Vec<&SpacedRepetitionEntry> {
    let now = Utc::now();
    let mut due: Vec<_> = entries.iter().filter(|e| e.next_review <= now).collect();
    // Sort most overdue first
    due.sort_by(|a, b| a.next_review.cmp(&b.next_review));
    due
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grade_wrong_key() {
        assert_eq!(grade_key_press(false, 200, 150.0), 1); // quick correction
        assert_eq!(grade_key_press(false, 600, 150.0), 0); // slow miss
    }

    #[test]
    fn test_grade_correct_fast() {
        assert_eq!(grade_key_press(true, 100, 150.0), 5); // faster than baseline
        assert_eq!(grade_key_press(true, 150, 150.0), 5); // at baseline
    }

    #[test]
    fn test_grade_correct_moderate() {
        assert_eq!(grade_key_press(true, 250, 150.0), 4); // 1.67x baseline
    }

    #[test]
    fn test_grade_correct_slow() {
        assert_eq!(grade_key_press(true, 350, 150.0), 3); // 2.33x baseline
    }

    #[test]
    fn test_grade_correct_very_slow() {
        assert_eq!(grade_key_press(true, 500, 150.0), 2); // 3.33x baseline
    }

    #[test]
    fn test_new_entry_defaults() {
        let entry = new_entry("test", 'a');
        assert_eq!(entry.character, 'a');
        assert_eq!(entry.easiness, 2.5);
        assert_eq!(entry.consecutive_correct, 0);
        assert_eq!(entry.interval_minutes, 0.0);
    }

    #[test]
    fn test_update_entry_fail_resets() {
        let entry = SpacedRepetitionEntry {
            user_id: "test".into(),
            character: 'a',
            easiness: 2.5,
            consecutive_correct: 5,
            interval_minutes: 1440.0, // 1 day
            next_review: Utc::now(),
            last_reviewed: Utc::now(),
        };

        let updated = update_entry(&entry, 0);
        assert_eq!(updated.consecutive_correct, 0);
        assert_eq!(updated.interval_minutes, 1.0);
        assert!(updated.easiness < entry.easiness);
    }

    #[test]
    fn test_update_entry_pass_increases_interval() {
        let entry = new_entry("test", 'a');

        // First pass
        let updated = update_entry(&entry, 4);
        assert_eq!(updated.consecutive_correct, 1);
        assert_eq!(updated.interval_minutes, 1.0);

        // Second pass
        let updated2 = update_entry(&updated, 4);
        assert_eq!(updated2.consecutive_correct, 2);
        assert_eq!(updated2.interval_minutes, 6.0);

        // Third pass - should multiply by easiness
        let updated3 = update_entry(&updated2, 4);
        assert_eq!(updated3.consecutive_correct, 3);
        assert!(
            updated3.interval_minutes > 6.0,
            "Interval should grow: {}",
            updated3.interval_minutes
        );
    }

    #[test]
    fn test_easiness_never_below_minimum() {
        let mut entry = new_entry("test", 'a');
        // Repeatedly fail
        for _ in 0..20 {
            entry = update_entry(&entry, 0);
        }
        assert!(entry.easiness >= 1.3, "Easiness should never go below 1.3");
    }

    #[test]
    fn test_due_for_review() {
        let now = Utc::now();
        let past = now - Duration::hours(1);
        let future = now + Duration::hours(1);

        let entries = vec![
            SpacedRepetitionEntry {
                user_id: "test".into(),
                character: 'a',
                easiness: 2.5,
                consecutive_correct: 0,
                interval_minutes: 0.0,
                next_review: past,
                last_reviewed: past,
            },
            SpacedRepetitionEntry {
                user_id: "test".into(),
                character: 'b',
                easiness: 2.5,
                consecutive_correct: 0,
                interval_minutes: 0.0,
                next_review: future,
                last_reviewed: now,
            },
            SpacedRepetitionEntry {
                user_id: "test".into(),
                character: 'c',
                easiness: 2.5,
                consecutive_correct: 0,
                interval_minutes: 0.0,
                next_review: now,
                last_reviewed: past,
            },
        ];

        let due = due_for_review(&entries);
        assert_eq!(due.len(), 2); // 'a' and 'c' are due, 'b' is not
        assert_eq!(due[0].character, 'a'); // 'a' is most overdue
        assert_eq!(due[1].character, 'c');
    }
}
