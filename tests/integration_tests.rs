//! Integration tests that exercise complete user flows through the
//! domain layer (engine + storage), without requiring a GPUI window.

use typing_tutor::engine::drill_generator::DrillGenerator;
use typing_tutor::engine::key_mapper::KeyMapper;
use typing_tutor::engine::lesson_plan;
use typing_tutor::engine::metrics;
use typing_tutor::engine::spaced_repetition;
use typing_tutor::engine::typing_engine::{KeystrokeResult, TypingEngine};
use typing_tutor::layout::*;
use typing_tutor::storage::models::*;
use typing_tutor::storage::sqlite::{SqliteStore, LOCAL_USER_ID};
use typing_tutor::storage::Storage;

/// Test a complete lesson session flow:
/// 1. Start at level 0
/// 2. Type the target text
/// 3. Calculate metrics
/// 4. Check if level should advance
#[test]
fn test_lesson_session_flow() {
    let level = 0;
    let chars = lesson_plan::chars_at_level(level);
    assert_eq!(chars, vec!['n', 'e']);

    // Generate practice text using only level 0 characters
    let target = "enne nene enne";

    let mut engine = TypingEngine::new(target, SessionMode::Lesson);

    // Type perfectly
    for ch in target.chars() {
        let result = engine.process_key(ch);
        match result {
            KeystrokeResult::Correct | KeystrokeResult::Finished => {}
            other => panic!("Expected correct/finished, got {other:?}"),
        }
    }

    assert!(engine.is_finished());
    let accuracy = metrics::calculate_accuracy(engine.events());
    assert_eq!(accuracy, 1.0);

    // Should not advance yet (need MIN_SESSIONS_AT_LEVEL)
    assert!(!lesson_plan::should_advance(level, 1, accuracy, 0.95));
    // Should advance after enough sessions
    assert!(lesson_plan::should_advance(level, 3, accuracy, 0.95));
}

/// Test typing with QWERTY→Colemak-DH translation.
/// User presses QWERTY keys but we translate to Colemak-DH.
#[test]
fn test_translated_typing_flow() {
    let mapper = KeyMapper::new(LogicalLayoutKind::Qwerty, LogicalLayoutKind::ColemakDh);

    // Target text in Colemak-DH: "nest" (n=n, e=e, s=s, t=t)
    let target = "nest";
    let mut engine = TypingEngine::new(target, SessionMode::Lesson);

    // On QWERTY keyboard:
    // 'n' -> Colemak 'k' (wrong!). Actually let's think about this correctly.
    // The user wants to type 'n' in Colemak-DH.
    // In Colemak-DH, 'n' is on the QWERTY 'j' key.
    // So when OS is QWERTY, user presses 'j', OS sends 'j', we translate to 'n'.

    let qwerty_keys = "nest".chars().map(|target_ch| {
        mapper.os_key_for_target_char(target_ch).unwrap()
    }).collect::<Vec<_>>();

    for qwerty_key in &qwerty_keys {
        let translated = mapper.translate(*qwerty_key);
        let result = engine.process_key(translated);
        assert!(
            matches!(result, KeystrokeResult::Correct | KeystrokeResult::Finished),
            "Expected correct for target char, got {result:?}"
        );
    }

    assert!(engine.is_finished());
    assert_eq!(metrics::calculate_accuracy(engine.events()), 1.0);
}

/// Test that the drill generator produces valid text for each lesson level.
#[test]
fn test_drill_generator_all_levels() {
    for level in 0..=lesson_plan::MAX_LEVEL {
        let generator = DrillGenerator::new(level);
        let drill = generator.generate(40);

        let available = lesson_plan::chars_at_level(level);
        for ch in drill.chars() {
            assert!(
                available.contains(&ch) || ch == ' ',
                "Level {level}: drill contains '{ch}' which is not available. Text: {drill}"
            );
        }
    }
}

/// Test spaced repetition integration:
/// Grade key presses and verify intervals change appropriately.
#[test]
fn test_spaced_repetition_flow() {
    let mut entry = spaced_repetition::new_entry(LOCAL_USER_ID, 'n');

    // Practice correctly several times
    for _ in 0..5 {
        let grade = spaced_repetition::grade_key_press(true, 120, 150.0);
        assert!(grade >= 4);
        entry = spaced_repetition::update_entry(&entry, grade);
    }

    // Interval should have grown significantly
    assert!(
        entry.interval_minutes > 10.0,
        "After 5 correct, interval should be > 10 min, got {}",
        entry.interval_minutes
    );
    assert!(entry.easiness >= 2.5);

    // Now fail
    let grade = spaced_repetition::grade_key_press(false, 500, 150.0);
    assert_eq!(grade, 0);
    let failed = spaced_repetition::update_entry(&entry, grade);

    // Should reset
    assert_eq!(failed.consecutive_correct, 0);
    assert_eq!(failed.interval_minutes, 1.0);
    assert!(failed.easiness < entry.easiness);
}

/// Test full storage round-trip: save session, retrieve, check data integrity.
#[tokio::test]
async fn test_storage_session_roundtrip() {
    let store = SqliteStore::in_memory().await.unwrap();
    let now = chrono::Utc::now();

    // Simulate a typing session
    let mut engine = TypingEngine::new("hello", SessionMode::FreeTyping);
    for ch in "hello".chars() {
        engine.process_key(ch);
    }

    let events = engine.events().to_vec();
    let wpm = metrics::calculate_wpm(&events);
    let accuracy = metrics::calculate_accuracy(&events);

    let session = TypingSession {
        id: "integration-test-1".into(),
        user_id: LOCAL_USER_ID.into(),
        mode: SessionMode::FreeTyping,
        level: None,
        started_at: now,
        ended_at: now + chrono::Duration::seconds(30),
        target_text: "hello".into(),
        typed_text: engine.typed_text(),
        wpm,
        accuracy,
        key_events: events.clone(),
    };

    store.save_session(&session).await.unwrap();

    // Retrieve and verify
    let sessions = store.get_sessions(LOCAL_USER_ID, 10).await.unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].target_text, "hello");
    assert_eq!(sessions[0].typed_text, "hello");
    assert_eq!(sessions[0].accuracy, 1.0);
    assert_eq!(sessions[0].key_events.len(), 5);
}

/// Test lesson progress persistence.
#[tokio::test]
async fn test_lesson_progress_flow() {
    let store = SqliteStore::in_memory().await.unwrap();
    let now = chrono::Utc::now();

    // Save initial progress
    let progress = LessonProgress {
        user_id: LOCAL_USER_ID.into(),
        current_level: 2,
        unlocked_chars: lesson_plan::chars_at_level(2),
        sessions_at_level: 0,
        accuracy_threshold_met: false,
        accuracy_sum: 0.0,
        last_updated: now,
    };
    store.save_lesson_progress(&progress).await.unwrap();

    // Simulate completing sessions at level 2
    for i in 1..=3 {
        let updated = LessonProgress {
            sessions_at_level: i,
            accuracy_threshold_met: i >= 3,
            last_updated: now + chrono::Duration::minutes(i as i64),
            ..progress.clone()
        };
        store.save_lesson_progress(&updated).await.unwrap();
    }

    let retrieved = store.get_lesson_progress(LOCAL_USER_ID).await.unwrap().unwrap();
    assert_eq!(retrieved.sessions_at_level, 3);
    assert!(retrieved.accuracy_threshold_met);

    // Check advancement
    assert!(lesson_plan::should_advance(
        retrieved.current_level,
        retrieved.sessions_at_level,
        0.96,
        0.95,
    ));
}

/// Test that keyboard layouts are consistent:
/// every alpha key and space in the logical layout has a corresponding
/// physical key in both physical layouts.
/// Note: some punctuation/modifier keys may only exist on specific
/// physical layouts (e.g., Backquote is in a layer on split boards).
#[test]
fn test_layout_consistency() {
    let logical = colemak_dh_layout();
    let physical_ansi = standard_ansi_layout();
    let physical_kinesis = kinesis360_layout();

    // Alpha keys (KeyA-KeyZ) and Space must be in all layouts
    let required_keys: Vec<&str> = logical
        .mappings
        .iter()
        .map(|m| m.key_id)
        .filter(|id| id.starts_with("Key") || *id == "Space")
        .collect();

    for key_id in &required_keys {
        assert!(
            physical_ansi.keys.iter().any(|k| k.id == *key_id),
            "Key '{key_id}' in logical layout missing from ANSI physical layout",
        );
        assert!(
            physical_kinesis.keys.iter().any(|k| k.id == *key_id),
            "Key '{key_id}' in logical layout missing from Kinesis physical layout",
        );
    }
}

/// Test that key mapper is bijective for all alpha characters:
/// translating and reverse-translating should be identity.
#[test]
fn test_key_mapper_bijectivity() {
    let mapper = KeyMapper::new(LogicalLayoutKind::Qwerty, LogicalLayoutKind::ColemakDh);

    for ch in 'a'..='z' {
        // Find what QWERTY key produces this Colemak-DH character
        if let Some(qwerty_key) = mapper.os_key_for_target_char(ch) {
            // Translating that QWERTY key should give us back the original char
            let translated = mapper.translate(qwerty_key);
            assert_eq!(
                translated, ch,
                "Roundtrip failed: target '{ch}' -> qwerty '{qwerty_key}' -> translated '{translated}'"
            );
        }
    }
}

/// Test per-key statistics accumulation across multiple sessions.
#[tokio::test]
async fn test_per_key_stats_accumulation() {
    let store = SqliteStore::in_memory().await.unwrap();
    let now = chrono::Utc::now();

    // First batch
    let stats1 = vec![
        KeyStat {
            user_id: LOCAL_USER_ID.into(),
            character: 'a',
            total_presses: 50,
            correct_presses: 45,
            average_time_ms: 160.0,
            last_updated: now,
        },
        KeyStat {
            user_id: LOCAL_USER_ID.into(),
            character: 'n',
            total_presses: 30,
            correct_presses: 28,
            average_time_ms: 140.0,
            last_updated: now,
        },
    ];
    store.update_key_stats(LOCAL_USER_ID, &stats1).await.unwrap();

    // Second batch (should accumulate)
    let stats2 = vec![KeyStat {
        user_id: LOCAL_USER_ID.into(),
        character: 'a',
        total_presses: 20,
        correct_presses: 19,
        average_time_ms: 130.0,
        last_updated: now + chrono::Duration::minutes(5),
    }];
    store.update_key_stats(LOCAL_USER_ID, &stats2).await.unwrap();

    let all_stats = store.get_key_stats(LOCAL_USER_ID).await.unwrap();
    let a_stat = all_stats.iter().find(|s| s.character == 'a').unwrap();

    assert_eq!(a_stat.total_presses, 70); // 50 + 20
    assert_eq!(a_stat.correct_presses, 64); // 45 + 19
}
