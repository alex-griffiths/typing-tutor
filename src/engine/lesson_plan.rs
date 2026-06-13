/// Progressive lesson plan for learning Colemak-DH.
///
/// Introduces keys one at a time, starting with the home row.
/// Each level adds one new key and requires a minimum accuracy
/// threshold before advancing.
///
/// The level sequence for Colemak-DH:
///   Level 0:  Home row basics - n, e (most common, right hand)
///   Level 1:  + i, o (right hand home)
///   Level 2:  + t, s (left hand home)
///   Level 3:  + r, a (left hand home)
///   Level 4:  + g, m (inner home keys)
///   Level 5:  Home row complete - all 10 home keys
///   Level 6:  + l, u (right hand top)
///   Level 7:  + f, p (left hand top)
///   Level 8:  + w, j (outer/inner top)
///   Level 9:  + y, b (outer top)
///   Level 10: + q, ; (remaining top row)
///   Level 11: + h, k (right hand bottom)
///   Level 12: + c, d (left hand bottom)
///   Level 13: + v, x (left bottom)
///   Level 14: + z (remaining bottom)
///   Level 15: All alpha keys unlocked

/// The sequence of character groups introduced at each level.
pub const LEVEL_CHARS: &[&[char]] = &[
    &['n', 'e'],             // Level 0: most common, easy home row
    &['i', 'o'],             // Level 1: right home, complete right home
    &['t', 's'],             // Level 2: left home common
    &['r', 'a'],             // Level 3: left home remaining
    &['g', 'm'],             // Level 4: inner home keys
    &[],                     // Level 5: consolidation (no new keys)
    &['l', 'u'],             // Level 6: right top
    &['f', 'p'],             // Level 7: left top
    &['w', 'j'],             // Level 8: top
    &['y', 'b'],             // Level 9: top
    &['q', ';'],             // Level 10: remaining top
    &['h', 'k'],             // Level 11: right bottom
    &['c', 'd'],             // Level 12: left bottom
    &['v', 'x'],             // Level 13: bottom
    &['z'],                  // Level 14: final key
    &[' '],                  // Level 15: space (for full sentences)
];

pub const MAX_LEVEL: u32 = (LEVEL_CHARS.len() - 1) as u32;

/// Default accuracy threshold required to advance to next level (95%)
pub const DEFAULT_ACCURACY_THRESHOLD: f64 = 0.95;

/// Minimum number of sessions at a level before advancement is allowed
pub const MIN_SESSIONS_AT_LEVEL: u32 = 3;

/// Get all characters unlocked up to and including the given level.
pub fn chars_at_level(level: u32) -> Vec<char> {
    let mut chars = Vec::new();
    for i in 0..=level.min(MAX_LEVEL) {
        chars.extend_from_slice(LEVEL_CHARS[i as usize]);
    }
    chars
}

/// Get only the new characters introduced at a given level.
pub fn new_chars_at_level(level: u32) -> &'static [char] {
    if level as usize >= LEVEL_CHARS.len() {
        return &[];
    }
    LEVEL_CHARS[level as usize]
}

/// Check if the user should advance to the next level.
pub fn should_advance(
    current_level: u32,
    sessions_at_level: u32,
    accuracy: f64,
    accuracy_threshold: f64,
) -> bool {
    if current_level >= MAX_LEVEL {
        return false;
    }
    sessions_at_level >= MIN_SESSIONS_AT_LEVEL && accuracy >= accuracy_threshold
}

/// Get a description of the current level.
pub fn level_description(level: u32) -> String {
    let chars = chars_at_level(level);
    let new = new_chars_at_level(level);

    if new.is_empty() {
        return format!("Level {level}: Consolidation - practice all unlocked keys");
    }

    let new_str: String = new.iter().map(|c| {
        if *c == ' ' { "space".to_string() } else { c.to_string() }
    }).collect::<Vec<_>>().join(", ");

    let total_str: String = chars.iter().filter(|c| **c != ' ').collect();

    format!(
        "Level {level}: New keys: [{new_str}] | All keys: [{total_str}]"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_level_0_chars() {
        let chars = chars_at_level(0);
        assert_eq!(chars, vec!['n', 'e']);
    }

    #[test]
    fn test_level_4_chars() {
        let chars = chars_at_level(4);
        // Should have all home row keys
        assert!(chars.contains(&'n'));
        assert!(chars.contains(&'e'));
        assert!(chars.contains(&'i'));
        assert!(chars.contains(&'o'));
        assert!(chars.contains(&'t'));
        assert!(chars.contains(&'s'));
        assert!(chars.contains(&'r'));
        assert!(chars.contains(&'a'));
        assert!(chars.contains(&'g'));
        assert!(chars.contains(&'m'));
    }

    #[test]
    fn test_max_level_has_all_alpha() {
        let chars = chars_at_level(MAX_LEVEL);
        for c in 'a'..='z' {
            assert!(
                chars.contains(&c),
                "Max level should contain '{c}'"
            );
        }
    }

    #[test]
    fn test_new_chars_at_level() {
        assert_eq!(new_chars_at_level(0), &['n', 'e']);
        assert!(new_chars_at_level(5).is_empty()); // consolidation level
        assert!(new_chars_at_level(100).is_empty()); // beyond max
    }

    #[test]
    fn test_should_advance_not_enough_sessions() {
        assert!(!should_advance(0, 1, 0.98, 0.95));
        assert!(!should_advance(0, 2, 0.98, 0.95));
    }

    #[test]
    fn test_should_advance_low_accuracy() {
        assert!(!should_advance(0, 5, 0.90, 0.95));
    }

    #[test]
    fn test_should_advance_met_criteria() {
        assert!(should_advance(0, 3, 0.96, 0.95));
        assert!(should_advance(0, 10, 0.99, 0.95));
    }

    #[test]
    fn test_should_advance_at_max_level() {
        assert!(!should_advance(MAX_LEVEL, 100, 1.0, 0.95));
    }

    #[test]
    fn test_level_description() {
        let desc = level_description(0);
        assert!(desc.contains("n, e"), "Level 0 description: {desc}");

        let desc5 = level_description(5);
        assert!(desc5.contains("Consolidation"), "Level 5 description: {desc5}");
    }

    #[test]
    fn test_no_duplicate_chars_across_levels() {
        let mut all_chars: Vec<char> = Vec::new();
        for level_chars in LEVEL_CHARS {
            for c in *level_chars {
                assert!(
                    !all_chars.contains(c),
                    "Character '{c}' appears in multiple levels"
                );
                all_chars.push(*c);
            }
        }
    }
}
