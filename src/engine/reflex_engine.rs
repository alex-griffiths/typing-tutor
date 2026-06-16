use crate::engine::lesson_plan;
use rand::Rng;

/// Minimum attempts at a level before advancement is considered.
const MIN_LEVEL_ATTEMPTS: u32 = 20;
/// Accuracy threshold for level advancement.
const TARGET_ACCURACY: f64 = 0.85;
/// Average reaction time threshold (ms) for level advancement.
const TARGET_REACTION_MS: f64 = 600.0;
/// Number of attempts before character weighting fully evens out.
const PROGRESSION_RAMP: f64 = 30.0;

/// Pure logic engine for reflex mode. No UI dependencies.
pub struct ReflexEngine {
    current_level: u32,
    level_attempts: u32,
    level_correct: u32,
    level_reaction_times: Vec<u64>,
    total_attempts: u32,
    total_correct: u32,
    all_reaction_times: Vec<u64>,
    streak: u32,
}

impl ReflexEngine {
    pub fn new(starting_level: u32) -> Self {
        Self {
            current_level: starting_level,
            level_attempts: 0,
            level_correct: 0,
            level_reaction_times: Vec::new(),
            total_attempts: 0,
            total_correct: 0,
            all_reaction_times: Vec::new(),
            streak: 0,
        }
    }

    /// Pick a random character using weighted selection.
    /// Old chars are heavily favored at the start of a level;
    /// the distribution evens out as the user progresses.
    pub fn pick_character(&self) -> char {
        let mut rng = rand::thread_rng();
        let all_chars = lesson_plan::chars_at_level(self.current_level);
        let new_chars = lesson_plan::new_chars_at_level(self.current_level);

        if all_chars.is_empty() {
            return 'n';
        }

        // Level 0 or consolidation levels: uniform random
        if new_chars.is_empty() || self.current_level == 0 {
            return all_chars[rng.gen_range(0..all_chars.len())];
        }

        // Progression: 0.0 at start of level → 1.0 when ready to advance
        let progression = (self.level_attempts as f64 / PROGRESSION_RAMP).min(1.0)
            * self.accuracy_factor()
            * self.speed_factor();

        // Old chars get `bias` times the weight of new chars.
        // Starts at 4x, decreasing to 1x (even) as progression → 1.0.
        let bias = 1.0 + (1.0 - progression) * 3.0;

        let weights: Vec<f64> = all_chars
            .iter()
            .map(|ch| if new_chars.contains(ch) { 1.0 } else { bias })
            .collect();

        let total: f64 = weights.iter().sum();
        let mut r = rng.r#gen::<f64>() * total;
        for (i, w) in weights.iter().enumerate() {
            r -= w;
            if r <= 0.0 {
                return all_chars[i];
            }
        }
        *all_chars.last().unwrap()
    }

    /// Record a trial result and silently advance level if thresholds are met.
    pub fn record_attempt(&mut self, correct: bool, reaction_ms: u64) {
        self.total_attempts += 1;
        self.level_attempts += 1;

        if correct {
            self.total_correct += 1;
            self.level_correct += 1;
            self.all_reaction_times.push(reaction_ms);
            self.level_reaction_times.push(reaction_ms);
            self.streak += 1;
        } else {
            self.streak = 0;
        }

        if self.should_advance() {
            self.current_level = (self.current_level + 1).min(lesson_plan::MAX_LEVEL);
            self.level_attempts = 0;
            self.level_correct = 0;
            self.level_reaction_times.clear();
        }
    }

    fn should_advance(&self) -> bool {
        if self.current_level >= lesson_plan::MAX_LEVEL {
            return false;
        }
        if self.level_attempts < MIN_LEVEL_ATTEMPTS {
            return false;
        }
        let accuracy = self.level_correct as f64 / self.level_attempts as f64;
        let avg_reaction = self.avg_level_reaction_ms();
        accuracy >= TARGET_ACCURACY && avg_reaction <= TARGET_REACTION_MS
    }

    fn accuracy_factor(&self) -> f64 {
        if self.level_attempts == 0 {
            return 0.0;
        }
        let accuracy = self.level_correct as f64 / self.level_attempts as f64;
        (accuracy / TARGET_ACCURACY).min(1.0)
    }

    fn speed_factor(&self) -> f64 {
        let avg = self.avg_level_reaction_ms();
        if avg <= 0.0 {
            return 0.0;
        }
        (TARGET_REACTION_MS / avg).min(1.0)
    }

    fn avg_level_reaction_ms(&self) -> f64 {
        if self.level_reaction_times.is_empty() {
            return f64::MAX;
        }
        self.level_reaction_times.iter().sum::<u64>() as f64
            / self.level_reaction_times.len() as f64
    }

    pub fn accuracy(&self) -> f64 {
        if self.total_attempts == 0 {
            return 0.0;
        }
        self.total_correct as f64 / self.total_attempts as f64
    }

    pub fn avg_reaction_ms(&self) -> f64 {
        if self.all_reaction_times.is_empty() {
            return 0.0;
        }
        self.all_reaction_times.iter().sum::<u64>() as f64
            / self.all_reaction_times.len() as f64
    }

    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn total_attempts(&self) -> u32 {
        self.total_attempts
    }

    pub fn current_level(&self) -> u32 {
        self.current_level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pick_character_level_0() {
        let engine = ReflexEngine::new(0);
        let ch = engine.pick_character();
        let valid = lesson_plan::chars_at_level(0);
        assert!(valid.contains(&ch));
    }

    #[test]
    fn test_record_correct_attempt() {
        let mut engine = ReflexEngine::new(0);
        engine.record_attempt(true, 300);
        assert_eq!(engine.total_attempts(), 1);
        assert_eq!(engine.streak(), 1);
        assert!((engine.accuracy() - 1.0).abs() < f64::EPSILON);
        assert!((engine.avg_reaction_ms() - 300.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_record_incorrect_resets_streak() {
        let mut engine = ReflexEngine::new(0);
        engine.record_attempt(true, 300);
        engine.record_attempt(true, 300);
        assert_eq!(engine.streak(), 2);
        engine.record_attempt(false, 300);
        assert_eq!(engine.streak(), 0);
    }

    #[test]
    fn test_no_early_advancement() {
        let mut engine = ReflexEngine::new(0);
        // Even with perfect stats, don't advance before MIN_LEVEL_ATTEMPTS
        for _ in 0..MIN_LEVEL_ATTEMPTS - 1 {
            engine.record_attempt(true, 200);
        }
        assert_eq!(engine.current_level(), 0);
    }

    #[test]
    fn test_advancement_on_threshold() {
        let mut engine = ReflexEngine::new(0);
        for _ in 0..MIN_LEVEL_ATTEMPTS {
            engine.record_attempt(true, 200);
        }
        // Should have advanced after meeting all criteria
        assert_eq!(engine.current_level(), 1);
    }

    #[test]
    fn test_no_advancement_low_accuracy() {
        let mut engine = ReflexEngine::new(0);
        // Mix correct and incorrect to stay below threshold
        for i in 0..MIN_LEVEL_ATTEMPTS {
            engine.record_attempt(i % 2 == 0, 200);
        }
        assert_eq!(engine.current_level(), 0);
    }

    #[test]
    fn test_no_advancement_slow_reaction() {
        let mut engine = ReflexEngine::new(0);
        for _ in 0..MIN_LEVEL_ATTEMPTS {
            engine.record_attempt(true, 1000); // too slow
        }
        assert_eq!(engine.current_level(), 0);
    }
}
