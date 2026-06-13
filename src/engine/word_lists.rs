/// Built-in word lists for typing practice

/// Top 200 most common English words
pub const COMMON_WORDS: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i",
    "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
    "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
    "or", "an", "will", "my", "one", "all", "would", "there", "their", "what",
    "so", "up", "out", "if", "about", "who", "get", "which", "go", "me",
    "when", "make", "can", "like", "time", "no", "just", "him", "know", "take",
    "people", "into", "year", "your", "good", "some", "could", "them", "see", "other",
    "than", "then", "now", "look", "only", "come", "its", "over", "think", "also",
    "back", "after", "use", "two", "how", "our", "work", "first", "well", "way",
    "even", "new", "want", "because", "any", "these", "give", "day", "most", "us",
    "great", "between", "need", "large", "under", "never", "each", "right", "hand", "high",
    "place", "such", "here", "through", "long", "part", "own", "still", "should", "point",
    "home", "world", "head", "small", "found", "those", "keep", "every", "does", "set",
    "might", "must", "tell", "while", "try", "life", "many", "same", "being", "help",
    "much", "off", "before", "end", "too", "line", "turn", "move", "house", "went",
    "old", "again", "run", "read", "left", "last", "came", "man", "few", "next",
    "open", "seem", "begin", "live", "walk", "night", "real", "start", "word", "water",
    "call", "close", "side", "been", "let", "thought", "hard", "far", "eye", "face",
    "state", "change", "light", "write", "play", "group", "city", "stand", "kind", "fact",
    "put", "name", "study", "enough", "story", "school", "talk", "show", "air", "three",
];

/// Pangrams and sentences that use all/most letters
pub const PANGRAMS: &[&str] = &[
    "the quick brown fox jumps over the lazy dog",
    "pack my box with five dozen liquor jugs",
    "how vexingly quick daft zebras jump",
    "the five boxing wizards jump quickly",
    "sphinx of black quartz judge my vow",
    "two driven jocks help fax my big quiz",
    "the jay pig fox zebra and my wolves quack",
    "sympathizing would fix quaker objectives",
    "a quick movement of the enemy will jeopardize six gunboats",
    "just keep examining every low bid quoted for zinc etchings",
];

/// Words grouped by the keys they primarily use (for progressive lessons)
/// These use Colemak-DH home row: a r s t g  m n e i o
pub const HOME_ROW_WORDS: &[&str] = &[
    "are", "art", "ate", "ear", "eat", "era", "err", "ire", "its",
    "net", "nit", "nor", "not", "oar", "ore", "ran", "rat", "rent",
    "rest", "ring", "rise", "rite", "rot", "sat", "sea", "set", "sin",
    "sir", "sit", "son", "star", "stern", "stir", "stone", "store",
    "tan", "tar", "tea", "ten", "tie", "tin", "tire", "toe", "ton",
    "tore", "torn", "train", "tree", "trim", "trio",
    "sort", "riot", "mist", "mint", "mine", "mire", "more", "morse",
    "nose", "note", "grain", "grant", "grin", "grit", "grist",
    "inert", "inner", "insert", "inter", "into", "iron",
    "master", "matter", "merit", "moan", "moat", "morning",
    "orient", "ornament", "roam", "roast", "root",
    "series", "sermon", "smart", "smog", "snore", "sonar",
    "stern", "storm", "stream", "string", "strong",
];

/// Words that emphasize top row keys in Colemak-DH: q w f p b  j l u y
pub const TOP_ROW_WORDS: &[&str] = &[
    "fly", "full", "pull", "play", "plan", "plus", "jump", "just",
    "buy", "busy", "busy", "blue", "blur", "bluff", "buff", "bull",
    "flaw", "flat", "flap", "flow", "few", "flu", "fun", "fur",
    "paw", "pay", "put", "pub", "puff", "plum", "plug", "ploy",
    "jaw", "joy", "jab", "jail", "July", "July", "jury", "jelly",
    "web", "wry", "way", "why", "ply", "yup", "yell", "you",
    "awful", "apply", "bay", "bylaw", "foul", "fully", "jolly",
    "qualify", "wolf", "waffle", "puppy", "jiffy", "fluffy",
];

/// Words that emphasize bottom row keys in Colemak-DH: z x c d v  k h
pub const BOTTOM_ROW_WORDS: &[&str] = &[
    "axe", "back", "check", "deck", "hack", "kick", "lick", "mock",
    "neck", "pack", "pick", "rack", "rock", "sack", "sick", "sock",
    "tack", "thick", "tick", "trick", "tuck", "duck", "dock", "dice",
    "dance", "daze", "deck", "ditch", "dive", "dose", "dove", "dozen",
    "each", "exchange", "exact", "exceed", "excite", "have", "haze",
    "had", "has", "head", "hid", "hide", "hive", "hold", "hood",
    "cave", "civic", "cod", "code", "vice", "void", "vex", "vow",
    "zinc", "zone", "zeal", "zero", "zoo",
];

/// Get words filtered by which characters they contain
pub fn words_using_chars(chars: &[char]) -> Vec<&'static str> {
    COMMON_WORDS
        .iter()
        .copied()
        .filter(|word| word.chars().all(|c| chars.contains(&c) || c == ' '))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_common_words_not_empty() {
        assert!(!COMMON_WORDS.is_empty());
        assert!(COMMON_WORDS.len() >= 200);
    }

    #[test]
    fn test_pangrams_contain_all_letters() {
        let first_pangram = PANGRAMS[0]; // "the quick brown fox..."
        for ch in 'a'..='z' {
            assert!(
                first_pangram.contains(ch),
                "Pangram missing letter '{ch}': {first_pangram}"
            );
        }
    }

    #[test]
    fn test_home_row_words_not_empty() {
        assert!(!HOME_ROW_WORDS.is_empty());
    }

    #[test]
    fn test_words_using_chars_filters() {
        let home_chars: Vec<char> = "arstgmneio ".chars().collect();
        let filtered = words_using_chars(&home_chars);
        for word in &filtered {
            for ch in word.chars() {
                assert!(
                    home_chars.contains(&ch),
                    "Word '{word}' contains '{ch}' which is not in the allowed set"
                );
            }
        }
        // Should find at least some words
        assert!(!filtered.is_empty(), "Should find words using home row chars");
    }

    #[test]
    fn test_words_using_chars_empty_set() {
        let empty: Vec<char> = vec![];
        let filtered = words_using_chars(&empty);
        assert!(filtered.is_empty());
    }
}
