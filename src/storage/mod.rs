pub mod models;
pub mod sqlite;

use anyhow::Result;
use models::*;

/// Abstract storage trait for persistence
///
/// All methods are async to support both local (SQLite) and remote
/// (Postgres, DynamoDB, etc.) backends.
///
/// The trait uses `UserId` even for local storage (where it can be a
/// hardcoded default) to avoid a painful refactor when adding multi-user
/// or hosted support later.
#[allow(async_fn_in_trait)]
pub trait Storage: Send + Sync {
    /// Save a completed typing session
    async fn save_session(&self, session: &TypingSession) -> Result<()>;

    /// Get all sessions for a user, ordered by timestamp descending
    async fn get_sessions(&self, user_id: &str, limit: u32) -> Result<Vec<TypingSession>>;

    /// Get sessions at a specific lesson level
    async fn get_sessions_at_level(&self, user_id: &str, level: u32) -> Result<Vec<TypingSession>>;

    /// Get aggregated per-key statistics for a user
    async fn get_key_stats(&self, user_id: &str) -> Result<Vec<KeyStat>>;

    /// Update per-key statistics (called after each session)
    async fn update_key_stats(&self, user_id: &str, stats: &[KeyStat]) -> Result<()>;

    /// Get the user's current lesson progress
    async fn get_lesson_progress(&self, user_id: &str) -> Result<Option<LessonProgress>>;

    /// Save lesson progress
    async fn save_lesson_progress(&self, progress: &LessonProgress) -> Result<()>;

    /// Get spaced repetition data for all keys
    async fn get_sr_data(&self, user_id: &str) -> Result<Vec<SpacedRepetitionEntry>>;

    /// Update spaced repetition data for a key
    async fn update_sr_entry(&self, entry: &SpacedRepetitionEntry) -> Result<()>;

    /// Get best accuracy and WPM per lesson level
    async fn get_best_stats_per_level(&self, user_id: &str) -> Result<Vec<LevelBest>>;

    /// Get average accuracy and WPM per lesson level
    async fn get_average_stats_per_level(&self, user_id: &str) -> Result<Vec<LevelAverage>>;

    /// Get user settings
    async fn get_user_settings(&self, user_id: &str) -> Result<UserSettings>;

    /// Save user settings
    async fn save_user_settings(&self, settings: &UserSettings) -> Result<()>;
}
