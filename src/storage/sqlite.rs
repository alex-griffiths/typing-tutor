use anyhow::Result;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::Row;

use super::models::*;
use super::Storage;

/// Default user ID for local single-user mode
pub const LOCAL_USER_ID: &str = "local";

/// SQLite-backed storage implementation.
pub struct SqliteStore {
    pool: SqlitePool,
}

impl SqliteStore {
    /// Create a new SQLite store, initializing the database schema.
    pub async fn new(database_url: &str) -> Result<Self> {
        let options = database_url
            .parse::<SqliteConnectOptions>()?
            .create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;

        let store = Self { pool };
        store.initialize_schema().await?;
        store.run_migrations().await?;
        Ok(store)
    }

    /// Create an in-memory store (useful for testing).
    pub async fn in_memory() -> Result<Self> {
        Self::new("sqlite::memory:").await
    }

    async fn initialize_schema(&self) -> Result<()> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                mode TEXT NOT NULL,
                level INTEGER,
                started_at TEXT NOT NULL,
                ended_at TEXT NOT NULL,
                target_text TEXT NOT NULL,
                typed_text TEXT NOT NULL,
                wpm REAL NOT NULL,
                accuracy REAL NOT NULL,
                key_events_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
            CREATE INDEX IF NOT EXISTS idx_sessions_started_at ON sessions(started_at);
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS key_stats (
                user_id TEXT NOT NULL,
                character TEXT NOT NULL,
                total_presses INTEGER NOT NULL DEFAULT 0,
                correct_presses INTEGER NOT NULL DEFAULT 0,
                average_time_ms REAL NOT NULL DEFAULT 0,
                last_updated TEXT NOT NULL,
                PRIMARY KEY (user_id, character)
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS lesson_progress (
                user_id TEXT PRIMARY KEY,
                current_level INTEGER NOT NULL DEFAULT 0,
                unlocked_chars TEXT NOT NULL DEFAULT '[]',
                sessions_at_level INTEGER NOT NULL DEFAULT 0,
                accuracy_threshold_met INTEGER NOT NULL DEFAULT 0,
                accuracy_sum REAL NOT NULL DEFAULT 0.0,
                last_updated TEXT NOT NULL
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS spaced_repetition (
                user_id TEXT NOT NULL,
                character TEXT NOT NULL,
                easiness REAL NOT NULL DEFAULT 2.5,
                consecutive_correct INTEGER NOT NULL DEFAULT 0,
                interval_minutes REAL NOT NULL DEFAULT 0,
                next_review TEXT NOT NULL,
                last_reviewed TEXT NOT NULL,
                PRIMARY KEY (user_id, character)
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS user_settings (
                user_id TEXT PRIMARY KEY,
                lesson_focus TEXT NOT NULL DEFAULT 'accuracy',
                drill_focus TEXT NOT NULL DEFAULT 'accuracy',
                free_typing_focus TEXT NOT NULL DEFAULT 'speed',
                flow_mode INTEGER NOT NULL DEFAULT 0
            );
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// Run schema migrations for existing databases.
    async fn run_migrations(&self) -> Result<()> {
        // Add level column to sessions if not present (migration for pre-existing databases)
        let _ = sqlx::query("ALTER TABLE sessions ADD COLUMN level INTEGER")
            .execute(&self.pool)
            .await;
        // Add flow_mode column to user_settings if not present
        let _ = sqlx::query("ALTER TABLE user_settings ADD COLUMN flow_mode INTEGER NOT NULL DEFAULT 0")
            .execute(&self.pool)
            .await;
        Ok(())
    }
}

fn parse_mode(s: &str) -> SessionMode {
    match s {
        "lesson" => SessionMode::Lesson,
        "drill" => SessionMode::Drill,
        _ => SessionMode::FreeTyping,
    }
}

fn mode_str(mode: SessionMode) -> &'static str {
    match mode {
        SessionMode::Lesson => "lesson",
        SessionMode::Drill => "drill",
        SessionMode::FreeTyping => "free_typing",
    }
}

fn parse_focus(s: &str) -> GoalFocus {
    match s {
        "speed" => GoalFocus::Speed,
        _ => GoalFocus::Accuracy,
    }
}

fn focus_str(focus: GoalFocus) -> &'static str {
    match focus {
        GoalFocus::Accuracy => "accuracy",
        GoalFocus::Speed => "speed",
    }
}

fn row_to_session(row: &sqlx::sqlite::SqliteRow) -> Result<TypingSession> {
    let mode_s: String = row.get("mode");
    let started_at_str: String = row.get("started_at");
    let ended_at_str: String = row.get("ended_at");
    let key_events_json: String = row.get("key_events_json");
    let level: Option<i32> = row.try_get("level").ok();

    Ok(TypingSession {
        id: row.get("id"),
        user_id: row.get("user_id"),
        mode: parse_mode(&mode_s),
        level: level.map(|l| l as u32),
        started_at: chrono::DateTime::parse_from_rfc3339(&started_at_str)?.with_timezone(&chrono::Utc),
        ended_at: chrono::DateTime::parse_from_rfc3339(&ended_at_str)?.with_timezone(&chrono::Utc),
        target_text: row.get("target_text"),
        typed_text: row.get("typed_text"),
        wpm: row.get("wpm"),
        accuracy: row.get("accuracy"),
        key_events: serde_json::from_str(&key_events_json)?,
    })
}

impl Storage for SqliteStore {
    async fn save_session(&self, session: &TypingSession) -> Result<()> {
        let key_events_json = serde_json::to_string(&session.key_events)?;

        sqlx::query(
            r#"
            INSERT INTO sessions (id, user_id, mode, level, started_at, ended_at,
                                  target_text, typed_text, wpm, accuracy, key_events_json)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&session.id)
        .bind(&session.user_id)
        .bind(mode_str(session.mode))
        .bind(session.level.map(|l| l as i32))
        .bind(session.started_at.to_rfc3339())
        .bind(session.ended_at.to_rfc3339())
        .bind(&session.target_text)
        .bind(&session.typed_text)
        .bind(session.wpm)
        .bind(session.accuracy)
        .bind(&key_events_json)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_sessions(&self, user_id: &str, limit: u32) -> Result<Vec<TypingSession>> {
        let rows = sqlx::query(
            r#"
            SELECT id, user_id, mode, level, started_at, ended_at,
                   target_text, typed_text, wpm, accuracy, key_events_json
            FROM sessions
            WHERE user_id = ?
            ORDER BY started_at DESC
            LIMIT ?
            "#,
        )
        .bind(user_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        rows.iter().map(row_to_session).collect()
    }

    async fn get_sessions_at_level(&self, user_id: &str, level: u32) -> Result<Vec<TypingSession>> {
        let rows = sqlx::query(
            r#"
            SELECT id, user_id, mode, level, started_at, ended_at,
                   target_text, typed_text, wpm, accuracy, key_events_json
            FROM sessions
            WHERE user_id = ? AND level = ? AND mode = 'lesson'
            ORDER BY started_at ASC
            "#,
        )
        .bind(user_id)
        .bind(level as i32)
        .fetch_all(&self.pool)
        .await?;

        rows.iter().map(row_to_session).collect()
    }

    async fn get_key_stats(&self, user_id: &str) -> Result<Vec<KeyStat>> {
        let rows = sqlx::query(
            "SELECT * FROM key_stats WHERE user_id = ?",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let mut stats = Vec::new();
        for row in rows {
            let ch_str: String = row.get("character");
            let last_updated_str: String = row.get("last_updated");

            stats.push(KeyStat {
                user_id: row.get("user_id"),
                character: ch_str.chars().next().unwrap_or('?'),
                total_presses: row.get::<i64, _>("total_presses") as u64,
                correct_presses: row.get::<i64, _>("correct_presses") as u64,
                average_time_ms: row.get("average_time_ms"),
                last_updated: chrono::DateTime::parse_from_rfc3339(&last_updated_str)?
                    .with_timezone(&chrono::Utc),
            });
        }

        Ok(stats)
    }

    async fn update_key_stats(&self, user_id: &str, stats: &[KeyStat]) -> Result<()> {
        for stat in stats {
            sqlx::query(
                r#"
                INSERT INTO key_stats (user_id, character, total_presses, correct_presses,
                                       average_time_ms, last_updated)
                VALUES (?, ?, ?, ?, ?, ?)
                ON CONFLICT(user_id, character) DO UPDATE SET
                    total_presses = total_presses + excluded.total_presses,
                    correct_presses = correct_presses + excluded.correct_presses,
                    average_time_ms = excluded.average_time_ms,
                    last_updated = excluded.last_updated
                "#,
            )
            .bind(user_id)
            .bind(stat.character.to_string())
            .bind(stat.total_presses as i64)
            .bind(stat.correct_presses as i64)
            .bind(stat.average_time_ms)
            .bind(stat.last_updated.to_rfc3339())
            .execute(&self.pool)
            .await?;
        }

        Ok(())
    }

    async fn get_lesson_progress(&self, user_id: &str) -> Result<Option<LessonProgress>> {
        let row = sqlx::query(
            "SELECT * FROM lesson_progress WHERE user_id = ?",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let unlocked_json: String = row.get("unlocked_chars");
                let last_updated_str: String = row.get("last_updated");
                let threshold_met: i32 = row.get("accuracy_threshold_met");

                Ok(Some(LessonProgress {
                    user_id: row.get("user_id"),
                    current_level: row.get::<i32, _>("current_level") as u32,
                    unlocked_chars: serde_json::from_str(&unlocked_json)?,
                    sessions_at_level: row.get::<i32, _>("sessions_at_level") as u32,
                    accuracy_threshold_met: threshold_met != 0,
                    accuracy_sum: row.get("accuracy_sum"),
                    last_updated: chrono::DateTime::parse_from_rfc3339(&last_updated_str)?
                        .with_timezone(&chrono::Utc),
                }))
            }
            None => Ok(None),
        }
    }

    async fn save_lesson_progress(&self, progress: &LessonProgress) -> Result<()> {
        let unlocked_json = serde_json::to_string(&progress.unlocked_chars)?;

        sqlx::query(
            r#"
            INSERT INTO lesson_progress (user_id, current_level, unlocked_chars,
                                          sessions_at_level, accuracy_threshold_met,
                                          accuracy_sum, last_updated)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(user_id) DO UPDATE SET
                current_level = excluded.current_level,
                unlocked_chars = excluded.unlocked_chars,
                sessions_at_level = excluded.sessions_at_level,
                accuracy_threshold_met = excluded.accuracy_threshold_met,
                accuracy_sum = excluded.accuracy_sum,
                last_updated = excluded.last_updated
            "#,
        )
        .bind(&progress.user_id)
        .bind(progress.current_level as i32)
        .bind(&unlocked_json)
        .bind(progress.sessions_at_level as i32)
        .bind(progress.accuracy_threshold_met as i32)
        .bind(progress.accuracy_sum)
        .bind(progress.last_updated.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_sr_data(&self, user_id: &str) -> Result<Vec<SpacedRepetitionEntry>> {
        let rows = sqlx::query(
            "SELECT * FROM spaced_repetition WHERE user_id = ?",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        let mut entries = Vec::new();
        for row in rows {
            let ch_str: String = row.get("character");
            let next_review_str: String = row.get("next_review");
            let last_reviewed_str: String = row.get("last_reviewed");

            entries.push(SpacedRepetitionEntry {
                user_id: row.get("user_id"),
                character: ch_str.chars().next().unwrap_or('?'),
                easiness: row.get("easiness"),
                consecutive_correct: row.get::<i32, _>("consecutive_correct") as u32,
                interval_minutes: row.get("interval_minutes"),
                next_review: chrono::DateTime::parse_from_rfc3339(&next_review_str)?
                    .with_timezone(&chrono::Utc),
                last_reviewed: chrono::DateTime::parse_from_rfc3339(&last_reviewed_str)?
                    .with_timezone(&chrono::Utc),
            });
        }

        Ok(entries)
    }

    async fn update_sr_entry(&self, entry: &SpacedRepetitionEntry) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO spaced_repetition (user_id, character, easiness, consecutive_correct,
                                            interval_minutes, next_review, last_reviewed)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(user_id, character) DO UPDATE SET
                easiness = excluded.easiness,
                consecutive_correct = excluded.consecutive_correct,
                interval_minutes = excluded.interval_minutes,
                next_review = excluded.next_review,
                last_reviewed = excluded.last_reviewed
            "#,
        )
        .bind(&entry.user_id)
        .bind(entry.character.to_string())
        .bind(entry.easiness)
        .bind(entry.consecutive_correct as i32)
        .bind(entry.interval_minutes)
        .bind(entry.next_review.to_rfc3339())
        .bind(entry.last_reviewed.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn get_user_settings(&self, user_id: &str) -> Result<UserSettings> {
        let row = sqlx::query(
            "SELECT * FROM user_settings WHERE user_id = ?",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some(row) => {
                let lesson: String = row.get("lesson_focus");
                let drill: String = row.get("drill_focus");
                let free: String = row.get("free_typing_focus");
                let flow_mode: i32 = row.try_get("flow_mode").unwrap_or(0);

                Ok(UserSettings {
                    user_id: row.get("user_id"),
                    lesson_focus: parse_focus(&lesson),
                    drill_focus: parse_focus(&drill),
                    free_typing_focus: parse_focus(&free),
                    flow_mode: flow_mode != 0,
                })
            }
            None => Ok(UserSettings {
                user_id: user_id.into(),
                lesson_focus: GoalFocus::Accuracy,
                drill_focus: GoalFocus::Accuracy,
                free_typing_focus: GoalFocus::Speed,
                flow_mode: false,
            }),
        }
    }

    async fn get_best_stats_per_level(&self, user_id: &str) -> Result<Vec<LevelBest>> {
        let rows = sqlx::query(
            r#"
            SELECT level, MAX(accuracy) as best_accuracy, MAX(wpm) as best_wpm
            FROM sessions
            WHERE user_id = ? AND mode = 'lesson' AND level IS NOT NULL
            GROUP BY level
            ORDER BY level
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|row| LevelBest {
                level: row.get::<i32, _>("level") as u32,
                best_accuracy: row.get("best_accuracy"),
                best_wpm: row.get("best_wpm"),
            })
            .collect())
    }

    async fn get_average_stats_per_level(&self, user_id: &str) -> Result<Vec<LevelAverage>> {
        let rows = sqlx::query(
            r#"
            SELECT level, AVG(accuracy) as avg_accuracy, AVG(wpm) as avg_wpm
            FROM sessions
            WHERE user_id = ? AND mode = 'lesson' AND level IS NOT NULL
            GROUP BY level
            ORDER BY level
            "#,
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|row| LevelAverage {
                level: row.get::<i32, _>("level") as u32,
                avg_accuracy: row.get("avg_accuracy"),
                avg_wpm: row.get("avg_wpm"),
            })
            .collect())
    }

    async fn save_user_settings(&self, settings: &UserSettings) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO user_settings (user_id, lesson_focus, drill_focus, free_typing_focus, flow_mode)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(user_id) DO UPDATE SET
                lesson_focus = excluded.lesson_focus,
                drill_focus = excluded.drill_focus,
                free_typing_focus = excluded.free_typing_focus,
                flow_mode = excluded.flow_mode
            "#,
        )
        .bind(&settings.user_id)
        .bind(focus_str(settings.lesson_focus))
        .bind(focus_str(settings.drill_focus))
        .bind(focus_str(settings.free_typing_focus))
        .bind(settings.flow_mode as i32)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    async fn test_store() -> SqliteStore {
        SqliteStore::in_memory().await.expect("Failed to create in-memory store")
    }

    #[tokio::test]
    async fn test_save_and_get_session() {
        let store = test_store().await;
        let now = Utc::now();

        let session = TypingSession {
            id: "test-1".into(),
            user_id: LOCAL_USER_ID.into(),
            mode: SessionMode::Lesson,
            level: Some(0),
            started_at: now,
            ended_at: now + chrono::Duration::seconds(60),
            target_text: "hello".into(),
            typed_text: "hello".into(),
            wpm: 60.0,
            accuracy: 1.0,
            key_events: vec![
                KeyEvent {
                    expected: 'h',
                    typed: 'h',
                    correct: true,
                    elapsed_ms: 0,
                    timestamp: now,
                },
            ],
        };

        store.save_session(&session).await.unwrap();

        let sessions = store.get_sessions(LOCAL_USER_ID, 10).await.unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, "test-1");
        assert_eq!(sessions[0].wpm, 60.0);
        assert_eq!(sessions[0].level, Some(0));
        assert_eq!(sessions[0].key_events.len(), 1);
    }

    #[tokio::test]
    async fn test_key_stats_upsert() {
        let store = test_store().await;
        let now = Utc::now();

        let stats = vec![KeyStat {
            user_id: LOCAL_USER_ID.into(),
            character: 'a',
            total_presses: 10,
            correct_presses: 9,
            average_time_ms: 150.0,
            last_updated: now,
        }];

        store.update_key_stats(LOCAL_USER_ID, &stats).await.unwrap();

        let retrieved = store.get_key_stats(LOCAL_USER_ID).await.unwrap();
        assert_eq!(retrieved.len(), 1);
        assert_eq!(retrieved[0].character, 'a');
        assert_eq!(retrieved[0].total_presses, 10);

        // Upsert should accumulate
        store.update_key_stats(LOCAL_USER_ID, &stats).await.unwrap();
        let retrieved2 = store.get_key_stats(LOCAL_USER_ID).await.unwrap();
        assert_eq!(retrieved2[0].total_presses, 20);
    }

    #[tokio::test]
    async fn test_lesson_progress() {
        let store = test_store().await;
        let now = Utc::now();

        // Initially no progress
        let progress = store.get_lesson_progress(LOCAL_USER_ID).await.unwrap();
        assert!(progress.is_none());

        // Save progress
        let progress = LessonProgress {
            user_id: LOCAL_USER_ID.into(),
            current_level: 3,
            unlocked_chars: vec!['n', 'e', 'i', 'o', 't', 's'],
            sessions_at_level: 2,
            accuracy_threshold_met: false,
            accuracy_sum: 1.92,
            last_updated: now,
        };
        store.save_lesson_progress(&progress).await.unwrap();

        let retrieved = store.get_lesson_progress(LOCAL_USER_ID).await.unwrap().unwrap();
        assert_eq!(retrieved.current_level, 3);
        assert_eq!(retrieved.unlocked_chars, vec!['n', 'e', 'i', 'o', 't', 's']);
        assert!(!retrieved.accuracy_threshold_met);

        // Update progress
        let updated = LessonProgress {
            current_level: 4,
            sessions_at_level: 0,
            accuracy_threshold_met: true,
            ..progress
        };
        store.save_lesson_progress(&updated).await.unwrap();

        let retrieved2 = store.get_lesson_progress(LOCAL_USER_ID).await.unwrap().unwrap();
        assert_eq!(retrieved2.current_level, 4);
        assert!(retrieved2.accuracy_threshold_met);
    }

    #[tokio::test]
    async fn test_spaced_repetition_entries() {
        let store = test_store().await;
        let now = Utc::now();

        let entry = SpacedRepetitionEntry {
            user_id: LOCAL_USER_ID.into(),
            character: 'n',
            easiness: 2.5,
            consecutive_correct: 3,
            interval_minutes: 1440.0,
            next_review: now + chrono::Duration::hours(24),
            last_reviewed: now,
        };

        store.update_sr_entry(&entry).await.unwrap();

        let entries = store.get_sr_data(LOCAL_USER_ID).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].character, 'n');
        assert_eq!(entries[0].easiness, 2.5);
        assert_eq!(entries[0].consecutive_correct, 3);

        // Update the entry
        let updated = SpacedRepetitionEntry {
            consecutive_correct: 4,
            interval_minutes: 3600.0,
            ..entry
        };
        store.update_sr_entry(&updated).await.unwrap();

        let entries2 = store.get_sr_data(LOCAL_USER_ID).await.unwrap();
        assert_eq!(entries2.len(), 1);
        assert_eq!(entries2[0].consecutive_correct, 4);
    }

    #[tokio::test]
    async fn test_multiple_sessions_ordered() {
        let store = test_store().await;
        let now = Utc::now();

        for i in 0..5 {
            let session = TypingSession {
                id: format!("session-{i}"),
                user_id: LOCAL_USER_ID.into(),
                mode: SessionMode::FreeTyping,
                level: None,
                started_at: now + chrono::Duration::minutes(i),
                ended_at: now + chrono::Duration::minutes(i + 1),
                target_text: "test".into(),
                typed_text: "test".into(),
                wpm: 50.0 + i as f64,
                accuracy: 0.95,
                key_events: vec![],
            };
            store.save_session(&session).await.unwrap();
        }

        // Get latest 3
        let sessions = store.get_sessions(LOCAL_USER_ID, 3).await.unwrap();
        assert_eq!(sessions.len(), 3);
        // Should be ordered by started_at DESC
        assert_eq!(sessions[0].id, "session-4");
        assert_eq!(sessions[1].id, "session-3");
        assert_eq!(sessions[2].id, "session-2");
    }

    #[tokio::test]
    async fn test_user_settings() {
        let store = test_store().await;

        // Default settings
        let settings = store.get_user_settings(LOCAL_USER_ID).await.unwrap();
        assert_eq!(settings.lesson_focus, GoalFocus::Accuracy);
        assert_eq!(settings.free_typing_focus, GoalFocus::Speed);
        assert!(!settings.flow_mode);

        // Save custom settings
        let custom = UserSettings {
            user_id: LOCAL_USER_ID.into(),
            lesson_focus: GoalFocus::Speed,
            drill_focus: GoalFocus::Accuracy,
            free_typing_focus: GoalFocus::Accuracy,
            flow_mode: true,
        };
        store.save_user_settings(&custom).await.unwrap();

        let retrieved = store.get_user_settings(LOCAL_USER_ID).await.unwrap();
        assert_eq!(retrieved.lesson_focus, GoalFocus::Speed);
        assert_eq!(retrieved.free_typing_focus, GoalFocus::Accuracy);
        assert!(retrieved.flow_mode);
    }

    #[tokio::test]
    async fn test_sessions_at_level() {
        let store = test_store().await;
        let now = Utc::now();

        for i in 0..3 {
            let session = TypingSession {
                id: format!("lesson-{i}"),
                user_id: LOCAL_USER_ID.into(),
                mode: SessionMode::Lesson,
                level: Some(2),
                started_at: now + chrono::Duration::minutes(i),
                ended_at: now + chrono::Duration::minutes(i + 1),
                target_text: "test".into(),
                typed_text: "test".into(),
                wpm: 40.0,
                accuracy: 0.96,
                key_events: vec![],
            };
            store.save_session(&session).await.unwrap();
        }

        // Also add a session at a different level
        let other = TypingSession {
            id: "lesson-other".into(),
            user_id: LOCAL_USER_ID.into(),
            mode: SessionMode::Lesson,
            level: Some(3),
            started_at: now + chrono::Duration::minutes(5),
            ended_at: now + chrono::Duration::minutes(6),
            target_text: "test".into(),
            typed_text: "test".into(),
            wpm: 45.0,
            accuracy: 0.98,
            key_events: vec![],
        };
        store.save_session(&other).await.unwrap();

        let level2 = store.get_sessions_at_level(LOCAL_USER_ID, 2).await.unwrap();
        assert_eq!(level2.len(), 3);
        // Should be ordered by started_at ASC
        assert_eq!(level2[0].id, "lesson-0");
        assert_eq!(level2[2].id, "lesson-2");
    }
}
