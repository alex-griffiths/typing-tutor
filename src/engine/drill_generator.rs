use rand::Rng;
use rand::seq::SliceRandom;

use super::metrics::PerKeyMetrics;
use super::lesson_plan;
use super::word_lists;
use std::collections::HashMap;

/// Generates drill strings that focus on the user's weakest keys,
/// respecting the current lesson level.
pub struct DrillGenerator {
    /// Current lesson level (controls which characters are available)
    level: u32,
    /// Per-key difficulty scores (higher = needs more practice)
    key_difficulties: HashMap<char, f64>,
}

impl DrillGenerator {
    pub fn new(level: u32) -> Self {
        Self {
            level,
            key_difficulties: HashMap::new(),
        }
    }

    /// Update difficulty scores based on recent performance.
    pub fn update_difficulties(&mut self, per_key: &HashMap<char, PerKeyMetrics>, baseline_ms: f64) {
        let available_chars = lesson_plan::chars_at_level(self.level);
        self.key_difficulties.clear();

        for &ch in &available_chars {
            if ch == ' ' {
                continue;
            }
            let score = if let Some(metrics) = per_key.get(&ch) {
                super::metrics::difficulty_score(metrics, baseline_ms)
            } else {
                1.0 // Unknown keys are maximally difficult
            };
            self.key_difficulties.insert(ch, score);
        }
    }

    /// Set the lesson level.
    pub fn set_level(&mut self, level: u32) {
        self.level = level;
    }

    /// Generate a drill string of approximately `target_len` characters.
    ///
    /// The string consists of words (or character groups) weighted toward
    /// the user's weakest keys. If real words can be formed from the
    /// available characters, those are preferred.
    pub fn generate(&self, target_len: usize) -> String {
        let mut rng = rand::thread_rng();
        let available_chars = lesson_plan::chars_at_level(self.level);

        if available_chars.is_empty() {
            return String::new();
        }

        // Try to use real words first
        let matching_words = word_lists::words_using_chars(&available_chars);

        // Also get level-specific word lists
        let level_words = self.get_level_words();

        // Build weighted character pool for generating character groups
        let weighted_chars = self.build_weighted_pool(&available_chars);

        let mut result = String::new();

        while result.len() < target_len {
            if !result.is_empty() {
                result.push(' ');
            }

            // 60% chance: use a real word, 40% chance: generate a character group
            let use_word = rng.gen_bool(0.6)
                && (!matching_words.is_empty() || !level_words.is_empty());

            if use_word {
                // Prefer level-specific words 40% of the time
                let word = if !level_words.is_empty() && rng.gen_bool(0.4) {
                    level_words.choose(&mut rng).unwrap()
                } else if !matching_words.is_empty() {
                    matching_words.choose(&mut rng).unwrap()
                } else {
                    level_words.choose(&mut rng).unwrap()
                };
                result.push_str(word);
            } else {
                // Generate a 3-6 character group from weighted characters
                let group_len = rng.gen_range(3..=6);
                for _ in 0..group_len {
                    if let Some(&ch) = weighted_chars.choose(&mut rng) {
                        result.push(ch);
                    }
                }
            }
        }

        result
    }

    /// Build a weighted character pool where harder characters appear more often.
    fn build_weighted_pool(&self, available_chars: &[char]) -> Vec<char> {
        let mut pool = Vec::new();

        for &ch in available_chars {
            if ch == ' ' {
                continue;
            }
            let difficulty = self.key_difficulties.get(&ch).copied().unwrap_or(0.5);
            // Each character gets 1-10 copies based on difficulty
            let copies = (1.0 + difficulty * 9.0).round() as usize;
            for _ in 0..copies {
                pool.push(ch);
            }
        }

        if pool.is_empty() {
            // Fallback: at least include all available chars once
            pool.extend(available_chars.iter().filter(|c| **c != ' '));
        }

        pool
    }

    /// Get words appropriate for the current level.
    fn get_level_words(&self) -> Vec<&'static str> {
        let available = lesson_plan::chars_at_level(self.level);

        // Combine all word lists and filter by available characters
        let all_words: Vec<&str> = word_lists::HOME_ROW_WORDS
            .iter()
            .chain(word_lists::TOP_ROW_WORDS.iter())
            .chain(word_lists::BOTTOM_ROW_WORDS.iter())
            .copied()
            .filter(|word| {
                word.chars()
                    .all(|c| available.contains(&c) || c == ' ')
            })
            .collect();

        all_words
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_level_0() {
        let generator = DrillGenerator::new(0);
        let drill = generator.generate(50);
        assert!(!drill.is_empty());

        // Level 0 only has 'n' and 'e'
        let valid_chars: Vec<char> = "ne ".chars().collect();
        for ch in drill.chars() {
            assert!(
                valid_chars.contains(&ch),
                "Level 0 drill should only contain 'n', 'e', or space, got '{ch}' in: {drill}"
            );
        }
    }

    #[test]
    fn test_generate_level_4() {
        let generator = DrillGenerator::new(4);
        let drill = generator.generate(100);
        assert!(!drill.is_empty());

        let available = lesson_plan::chars_at_level(4);
        for ch in drill.chars() {
            assert!(
                available.contains(&ch) || ch == ' ',
                "Drill should only use available chars at level 4, got '{ch}'"
            );
        }
    }

    #[test]
    fn test_generate_respects_target_length() {
        let generator = DrillGenerator::new(MAX_LEVEL);
        let drill = generator.generate(100);
        // Should be at least the target length
        assert!(
            drill.len() >= 100,
            "Drill should be at least 100 chars, got {}",
            drill.len()
        );
    }

    #[test]
    fn test_weighted_pool_favors_difficult_keys() {
        let mut generator = DrillGenerator::new(4);
        let mut per_key = HashMap::new();
        per_key.insert('n', PerKeyMetrics {
            total: 100,
            correct: 100,
            accuracy: 1.0,
            total_time_ms: 15000.0,
            avg_time_ms: 150.0,
        });
        per_key.insert('e', PerKeyMetrics {
            total: 100,
            correct: 50,
            accuracy: 0.5,
            total_time_ms: 30000.0,
            avg_time_ms: 300.0,
        });
        generator.update_difficulties(&per_key, 150.0);

        let available = lesson_plan::chars_at_level(4);
        let pool = generator.build_weighted_pool(&available);

        let n_count = pool.iter().filter(|&&c| c == 'n').count();
        let e_count = pool.iter().filter(|&&c| c == 'e').count();

        assert!(
            e_count > n_count,
            "Difficult key 'e' (count={e_count}) should appear more than easy key 'n' (count={n_count})"
        );
    }

    #[test]
    fn test_empty_level() {
        // Level 5 is consolidation (no new keys), but chars_at_level should
        // still return all previous chars
        let generator = DrillGenerator::new(5);
        let drill = generator.generate(50);
        assert!(!drill.is_empty());
    }

    use super::super::lesson_plan::MAX_LEVEL;

    #[test]
    fn test_generate_full_alphabet() {
        let generator = DrillGenerator::new(MAX_LEVEL);
        let drill = generator.generate(500);

        // With enough text, we should see most letters
        let unique_chars: std::collections::HashSet<char> =
            drill.chars().filter(|c| c.is_alphabetic()).collect();
        assert!(
            unique_chars.len() >= 20,
            "Full-level drill should use many different letters, got {}",
            unique_chars.len()
        );
    }
}
