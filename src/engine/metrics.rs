use std::collections::HashMap;

use crate::storage::models::KeyEvent;

/// Calculate words per minute from a sequence of key events.
///
/// WPM is calculated as: (characters_typed / 5) / minutes_elapsed
/// where 5 characters = 1 "word" (standard typing test convention).
pub fn calculate_wpm(events: &[KeyEvent]) -> f64 {
    if events.len() < 2 {
        return 0.0;
    }

    let first = events.first().unwrap();
    let last = events.last().unwrap();
    let duration = last.timestamp - first.timestamp;
    let minutes = duration.num_milliseconds() as f64 / 60_000.0;

    if minutes <= 0.0 {
        return 0.0;
    }

    let char_count = events.len() as f64;
    (char_count / 5.0) / minutes
}

/// Calculate accuracy as a fraction (0.0 to 1.0).
pub fn calculate_accuracy(events: &[KeyEvent]) -> f64 {
    if events.is_empty() {
        return 0.0;
    }

    let correct = events.iter().filter(|e| e.correct).count();
    correct as f64 / events.len() as f64
}

/// Calculate per-key accuracy from a set of events.
/// Returns a map from character to (correct_count, total_count, avg_time_ms).
pub fn per_key_stats(events: &[KeyEvent]) -> HashMap<char, PerKeyMetrics> {
    let mut stats: HashMap<char, PerKeyMetrics> = HashMap::new();

    for event in events {
        let entry = stats.entry(event.expected).or_default();
        entry.total += 1;
        if event.correct {
            entry.correct += 1;
        }
        entry.total_time_ms += event.elapsed_ms as f64;
    }

    // Calculate averages
    for stat in stats.values_mut() {
        if stat.total > 0 {
            stat.avg_time_ms = stat.total_time_ms / stat.total as f64;
            stat.accuracy = stat.correct as f64 / stat.total as f64;
        }
    }

    stats
}

/// Aggregated metrics for a single key
#[derive(Debug, Clone, Default)]
pub struct PerKeyMetrics {
    pub total: u32,
    pub correct: u32,
    pub accuracy: f64,
    pub total_time_ms: f64,
    pub avg_time_ms: f64,
}

/// Calculate a "difficulty score" for a character based on accuracy and speed.
/// Higher score = more difficult. Used by drill generator to weight practice.
///
/// Score = (1 - accuracy) * 0.7 + normalized_time * 0.3
/// where normalized_time uses the provided baseline as the "expected" speed.
pub fn difficulty_score(metrics: &PerKeyMetrics, baseline_time_ms: f64) -> f64 {
    if metrics.total == 0 {
        return 1.0; // Unknown keys are treated as difficult
    }

    let accuracy_factor = (1.0 - metrics.accuracy) * 0.7;
    let speed_factor = if baseline_time_ms > 0.0 {
        ((metrics.avg_time_ms / baseline_time_ms) - 1.0).max(0.0).min(1.0) * 0.3
    } else {
        0.0
    };

    (accuracy_factor + speed_factor).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn make_event(expected: char, typed: char, elapsed_ms: u64, offset_ms: i64) -> KeyEvent {
        let base = Utc::now();
        KeyEvent {
            expected,
            typed,
            correct: expected == typed,
            elapsed_ms,
            timestamp: base + chrono::Duration::milliseconds(offset_ms),
        }
    }

    #[test]
    fn test_wpm_basic() {
        // 60 characters in 1 minute = 12 WPM (60/5 = 12 words)
        let events: Vec<KeyEvent> = (0..60)
            .map(|i| make_event('a', 'a', 1000, i * 1000))
            .collect();
        let wpm = calculate_wpm(&events);
        // 60 chars over ~59 seconds (first to last) ≈ 12.2 WPM
        assert!(wpm > 11.0 && wpm < 13.0, "WPM should be ~12, got {wpm}");
    }

    #[test]
    fn test_wpm_empty() {
        assert_eq!(calculate_wpm(&[]), 0.0);
    }

    #[test]
    fn test_wpm_single_event() {
        let events = vec![make_event('a', 'a', 0, 0)];
        assert_eq!(calculate_wpm(&events), 0.0);
    }

    #[test]
    fn test_accuracy_perfect() {
        let events = vec![
            make_event('a', 'a', 100, 0),
            make_event('b', 'b', 100, 100),
            make_event('c', 'c', 100, 200),
        ];
        assert_eq!(calculate_accuracy(&events), 1.0);
    }

    #[test]
    fn test_accuracy_with_errors() {
        let events = vec![
            make_event('a', 'a', 100, 0),
            make_event('b', 'x', 100, 100), // error
            make_event('c', 'c', 100, 200),
            make_event('d', 'y', 100, 300), // error
        ];
        assert_eq!(calculate_accuracy(&events), 0.5);
    }

    #[test]
    fn test_accuracy_empty() {
        assert_eq!(calculate_accuracy(&[]), 0.0);
    }

    #[test]
    fn test_per_key_stats() {
        let events = vec![
            make_event('a', 'a', 100, 0),
            make_event('a', 'a', 150, 100),
            make_event('a', 'x', 200, 250), // error on 'a'
            make_event('b', 'b', 120, 450),
        ];
        let stats = per_key_stats(&events);

        let a_stats = stats.get(&'a').unwrap();
        assert_eq!(a_stats.total, 3);
        assert_eq!(a_stats.correct, 2);
        assert!((a_stats.accuracy - 2.0 / 3.0).abs() < 0.01);
        assert!((a_stats.avg_time_ms - 150.0).abs() < 0.01);

        let b_stats = stats.get(&'b').unwrap();
        assert_eq!(b_stats.total, 1);
        assert_eq!(b_stats.correct, 1);
        assert_eq!(b_stats.accuracy, 1.0);
    }

    #[test]
    fn test_difficulty_score_unknown_key() {
        let metrics = PerKeyMetrics::default();
        assert_eq!(difficulty_score(&metrics, 150.0), 1.0);
    }

    #[test]
    fn test_difficulty_score_perfect() {
        let metrics = PerKeyMetrics {
            total: 100,
            correct: 100,
            accuracy: 1.0,
            total_time_ms: 15000.0,
            avg_time_ms: 150.0,
        };
        assert_eq!(difficulty_score(&metrics, 150.0), 0.0);
    }

    #[test]
    fn test_difficulty_score_poor_accuracy() {
        let metrics = PerKeyMetrics {
            total: 100,
            correct: 50,
            accuracy: 0.5,
            total_time_ms: 15000.0,
            avg_time_ms: 150.0,
        };
        let score = difficulty_score(&metrics, 150.0);
        // (1 - 0.5) * 0.7 = 0.35
        assert!((score - 0.35).abs() < 0.01, "Score should be ~0.35, got {score}");
    }

    #[test]
    fn test_difficulty_score_slow_typing() {
        let metrics = PerKeyMetrics {
            total: 100,
            correct: 100,
            accuracy: 1.0,
            total_time_ms: 30000.0,
            avg_time_ms: 300.0,
        };
        let score = difficulty_score(&metrics, 150.0);
        // accuracy_factor = 0.0, speed_factor = ((300/150) - 1) * 0.3 = 0.3
        assert!((score - 0.3).abs() < 0.01, "Score should be ~0.3, got {score}");
    }
}
