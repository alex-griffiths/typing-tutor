use gpui::*;

use rand::Rng;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::engine::drill_generator::DrillGenerator;
use crate::engine::key_mapper::KeyMapper;
use crate::engine::lesson_plan;
use crate::engine::metrics;
use crate::engine::reflex_engine::ReflexEngine;
use crate::engine::typing_engine::{KeystrokeResult, TypingEngine};
use crate::layout::*;
use crate::storage::models::*;
use crate::storage::sqlite::{SqliteStore, LOCAL_USER_ID};
use crate::storage::Storage;
use crate::ui::keyboard_view::KeyboardView;
use crate::ui::level_summary::LevelSummary;
use crate::ui::metrics_panel::MetricsPanel;
use crate::ui::reflex_view::{ReflexState, ReflexView};
use crate::ui::session_results::SessionResults;
use crate::ui::settings_view::SettingsView;
use crate::ui::theme::Theme;
use crate::ui::typing_area::TypingArea;

/// The active mode in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Lesson,
    Drill,
    FreeTyping,
    Reflex,
    Settings,
}

/// Root application state
pub struct AppShell {
    focus_handle: FocusHandle,
    mode: AppMode,
    /// The practice mode before entering settings (to return to)
    previous_mode: AppMode,
    physical_layout_kind: PhysicalLayoutKind,
    os_is_qwerty: bool,

    key_mapper: KeyMapper,
    typing_engine: TypingEngine,
    drill_generator: DrillGenerator,

    keyboard_view: Entity<KeyboardView>,
    typing_area: Entity<TypingArea>,
    metrics_panel: Entity<MetricsPanel>,
    settings_view: Entity<SettingsView>,

    /// Consecutive correct keystrokes
    streak: usize,
    /// Current lesson level
    current_level: u32,
    /// Number of completed sessions at the current level
    sessions_at_level: u32,
    /// Running accuracy sum across sessions at this level
    level_accuracy_sum: f64,

    /// Average accuracy/WPM per level (for level selector display)
    level_averages: HashMap<u32, (f64, f64)>,
    /// Best accuracy/WPM per level (for metrics panel "best" display)
    level_bests: HashMap<u32, (f64, f64)>,

    /// Session results overlay (shown after completing a lesson session)
    session_results: Option<Entity<SessionResults>>,
    /// Level summary overlay (shown on level advancement)
    level_summary: Option<Entity<LevelSummary>>,

    /// User settings (goal focus per mode)
    user_settings: UserSettings,

    /// Reflex mode
    reflex_engine: ReflexEngine,
    reflex_view: Entity<ReflexView>,
    reflex_timer: Option<Task<()>>,
    reflex_shown_at: Option<Instant>,

    /// Persistent storage
    store: SqliteStore,
    /// Tokio runtime for async storage calls
    rt: tokio::runtime::Runtime,
    /// Timestamp when the current session started
    session_started_at: chrono::DateTime<chrono::Utc>,
}

impl AppShell {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        store: SqliteStore,
        rt: tokio::runtime::Runtime,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let physical_layout_kind = PhysicalLayoutKind::StandardAnsi;
        let os_is_qwerty = true;

        let key_mapper = KeyMapper::new(
            if os_is_qwerty { LogicalLayoutKind::Qwerty } else { LogicalLayoutKind::ColemakDh },
            LogicalLayoutKind::ColemakDh,
        );

        let physical_layout = standard_ansi_layout();
        let logical_layout = colemak_dh_layout();

        // Load persisted data
        let progress = rt.block_on(store.get_lesson_progress(LOCAL_USER_ID))
            .ok()
            .flatten();
        let level_bests: HashMap<u32, (f64, f64)> = rt
            .block_on(store.get_best_stats_per_level(LOCAL_USER_ID))
            .unwrap_or_default()
            .into_iter()
            .map(|lb| (lb.level, (lb.best_accuracy, lb.best_wpm)))
            .collect();
        let level_averages: HashMap<u32, (f64, f64)> = rt
            .block_on(store.get_average_stats_per_level(LOCAL_USER_ID))
            .unwrap_or_default()
            .into_iter()
            .map(|la| (la.level, (la.avg_accuracy, la.avg_wpm)))
            .collect();
        let user_settings = rt.block_on(store.get_user_settings(LOCAL_USER_ID))
            .unwrap_or(UserSettings {
                user_id: LOCAL_USER_ID.into(),
                lesson_focus: GoalFocus::Accuracy,
                drill_focus: GoalFocus::Accuracy,
                free_typing_focus: GoalFocus::Speed,
                flow_mode: false,
            });

        let (current_level, sessions_at_level, level_accuracy_sum) = match progress {
            Some(p) => (p.current_level, p.sessions_at_level, p.accuracy_sum),
            None => (0, 0, 0.0),
        };

        let initial_text = Self::generate_lesson_text(current_level);
        let mut typing_engine = TypingEngine::new(&initial_text, SessionMode::Lesson);
        typing_engine.set_flow_mode(user_settings.flow_mode);

        let keyboard_view = cx.new(|_cx| {
            let mut kv = KeyboardView::new(physical_layout, logical_layout);
            if let Some(ch) = initial_text.chars().next() {
                kv.highlight_for_char(ch);
            }
            kv
        });

        let flow_mode = user_settings.flow_mode;
        let typing_area = cx.new(|_cx| {
            let mut ta = TypingArea::new(&initial_text);
            ta.set_flow_mode(flow_mode);
            ta
        });

        let goal_focus = user_settings.lesson_focus;
        let best_for_level = level_bests.get(&current_level).copied();
        let metrics_panel = cx.new(|_cx| {
            let mut mp = MetricsPanel::new();
            mp.set_level(current_level, &lesson_plan::level_description(current_level));
            mp.set_sessions_at_level(sessions_at_level);
            mp.set_goal_focus(goal_focus);
            if let Some((acc, wpm)) = best_for_level {
                mp.set_best_stats(Some(acc), Some(wpm));
            }
            mp
        });

        let settings_view = cx.new(|_cx| {
            SettingsView::new(
                user_settings.lesson_focus,
                user_settings.drill_focus,
                user_settings.free_typing_focus,
                user_settings.flow_mode,
            )
        });

        Self {
            focus_handle,
            mode: AppMode::Lesson,
            previous_mode: AppMode::Lesson,
            physical_layout_kind,
            os_is_qwerty,
            key_mapper,
            typing_engine,
            drill_generator: DrillGenerator::new(current_level),
            keyboard_view,
            typing_area,
            metrics_panel,
            settings_view,
            streak: 0,
            current_level,
            sessions_at_level,
            level_accuracy_sum,
            level_averages,
            level_bests,
            session_results: None,
            level_summary: None,
            user_settings,
            reflex_engine: ReflexEngine::new(current_level),
            reflex_view: cx.new(|_cx| ReflexView::new()),
            reflex_timer: None,
            reflex_shown_at: None,
            store,
            rt,
            session_started_at: chrono::Utc::now(),
        }
    }

    fn goal_focus_for_mode(&self, mode: AppMode) -> GoalFocus {
        match mode {
            AppMode::Lesson => self.user_settings.lesson_focus,
            AppMode::Drill => self.user_settings.drill_focus,
            AppMode::FreeTyping => self.user_settings.free_typing_focus,
            AppMode::Reflex | AppMode::Settings => GoalFocus::Accuracy,
        }
    }

    const LESSON_WORD_COUNT: usize = 50;

    fn generate_lesson_text(level: u32) -> String {
        let chars = lesson_plan::chars_at_level(level);
        let words = crate::engine::word_lists::words_using_chars(&chars);

        if words.is_empty() {
            // No real words available at this level — generate bigram groups
            let mut text = String::new();
            let mut i = 0;
            let target_groups = Self::LESSON_WORD_COUNT;
            let mut groups = 0;
            while groups < target_groups {
                for _ in 0..5 {
                    text.push(chars[i % chars.len()]);
                    i += 1;
                }
                groups += 1;
                if groups < target_groups {
                    text.push(' ');
                }
            }
            text
        } else {
            use rand::seq::SliceRandom;
            let mut rng = rand::thread_rng();
            let mut text = String::new();
            let mut word_count = 0;
            while word_count < Self::LESSON_WORD_COUNT {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(words.choose(&mut rng).unwrap());
                word_count += 1;
            }
            text
        }
    }

    fn handle_keystroke(&mut self, typed_char: char, cx: &mut Context<Self>) {
        // Dismiss session results on any key press
        if self.session_results.is_some() {
            self.session_results = None;
            cx.notify();
            return;
        }

        // Dismiss level summary on any key press
        if self.level_summary.is_some() {
            self.level_summary = None;
            cx.notify();
            return;
        }

        let translated = self.key_mapper.translate(typed_char);
        let result = self.typing_engine.process_key(translated);

        match result {
            KeystrokeResult::Correct | KeystrokeResult::Corrected | KeystrokeResult::Finished => {
                self.streak += 1;

                let is_corrected = result == KeystrokeResult::Corrected;
                self.typing_area.update(cx, |area, cx| {
                    if is_corrected {
                        area.mark_corrected();
                    } else {
                        area.mark_correct();
                    }
                    cx.notify();
                });

                let correct_key = {
                    let layout = colemak_dh_layout();
                    layout.key_for_char(translated).map(|(id, _)| id)
                };
                let next_char = self.typing_engine.expected_char();

                self.keyboard_view.update(cx, |kv, cx| {
                    if let Some(key_id) = correct_key {
                        kv.set_correct_keys(vec![key_id]);
                    }
                    if let Some(ch) = next_char {
                        kv.highlight_for_char(ch);
                    }
                    cx.notify();
                });

                if result == KeystrokeResult::Finished {
                    self.on_session_complete(cx);
                }
            }
            KeystrokeResult::IncorrectAdvanced => {
                // Flow mode: cursor advances on error
                self.streak = 0;

                self.typing_area.update(cx, |area, cx| {
                    area.mark_flow_incorrect();
                    cx.notify();
                });

                let incorrect_key = {
                    let layout = colemak_dh_layout();
                    layout.key_for_char(translated).map(|(id, _)| id)
                };
                let next_char = self.typing_engine.expected_char();

                self.keyboard_view.update(cx, |kv, cx| {
                    if let Some(key_id) = incorrect_key {
                        kv.set_incorrect_keys(vec![key_id]);
                    }
                    if let Some(ch) = next_char {
                        kv.highlight_for_char(ch);
                    }
                    cx.notify();
                });

                if self.typing_engine.is_finished() {
                    self.on_session_complete(cx);
                }
            }
            KeystrokeResult::Incorrect => {
                self.streak = 0;

                self.typing_area.update(cx, |area, cx| {
                    area.mark_incorrect(translated);
                    cx.notify();
                });

                let incorrect_key = {
                    let layout = colemak_dh_layout();
                    layout.key_for_char(translated).map(|(id, _)| id)
                };
                if let Some(key_id) = incorrect_key {
                    self.keyboard_view.update(cx, |kv, cx| {
                        kv.set_incorrect_keys(vec![key_id]);
                        cx.notify();
                    });
                }
            }
            KeystrokeResult::AlreadyFinished | KeystrokeResult::Ignored => return,
        }

        // Update metrics
        let events = self.typing_engine.events();
        let wpm = metrics::calculate_wpm(events);
        let accuracy = metrics::calculate_accuracy(events);
        let errors = self.typing_engine.error_count();
        let progress = self.typing_engine.progress();

        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(wpm, accuracy, errors, progress, self.streak);
            cx.notify();
        });

        cx.notify();
    }

    fn on_session_complete(&mut self, cx: &mut Context<Self>) {
        let now = chrono::Utc::now();
        let events = self.typing_engine.events();
        let accuracy = metrics::calculate_accuracy(events);
        let wpm = metrics::calculate_wpm(events);

        let current_level_for_session = if self.mode == AppMode::Lesson {
            Some(self.current_level)
        } else {
            None
        };

        // Save the completed session
        let session = TypingSession {
            id: uuid::Uuid::new_v4().to_string(),
            user_id: LOCAL_USER_ID.into(),
            mode: match self.mode {
                AppMode::Lesson => SessionMode::Lesson,
                AppMode::Drill => SessionMode::Drill,
                _ => SessionMode::FreeTyping,
            },
            level: current_level_for_session,
            started_at: self.session_started_at,
            ended_at: now,
            target_text: self.typing_engine.target_text(),
            typed_text: self.typing_engine.typed_text(),
            wpm,
            accuracy,
            key_events: events.to_vec(),
        };
        let _ = self.rt.block_on(self.store.save_session(&session));

        // Save per-key stats
        let per_key = metrics::per_key_stats(events);
        let key_stats: Vec<KeyStat> = per_key
            .iter()
            .map(|(ch, m)| KeyStat {
                user_id: LOCAL_USER_ID.into(),
                character: *ch,
                total_presses: m.total as u64,
                correct_presses: m.correct as u64,
                average_time_ms: m.avg_time_ms,
                last_updated: now,
            })
            .collect();
        let _ = self.rt.block_on(self.store.update_key_stats(LOCAL_USER_ID, &key_stats));

        // Update best and average stats for this level
        if self.mode == AppMode::Lesson {
            let entry = self.level_bests.entry(self.current_level).or_insert((0.0, 0.0));
            if accuracy > entry.0 { entry.0 = accuracy; }
            if wpm > entry.1 { entry.1 = wpm; }

            // Reload averages from DB (simplest way to keep them accurate)
            if let Ok(avgs) = self.rt.block_on(self.store.get_average_stats_per_level(LOCAL_USER_ID)) {
                self.level_averages = avgs.into_iter().map(|la| (la.level, (la.avg_accuracy, la.avg_wpm))).collect();
            }
        }

        // Check for level advancement in Lesson mode
        let mut advanced = false;
        if self.mode == AppMode::Lesson {
            self.sessions_at_level += 1;
            self.level_accuracy_sum += accuracy;

            let avg_accuracy = self.level_accuracy_sum / self.sessions_at_level as f64;

            if lesson_plan::should_advance(
                self.current_level,
                self.sessions_at_level,
                avg_accuracy,
                lesson_plan::DEFAULT_ACCURACY_THRESHOLD,
            ) {
                let completed_level = self.current_level;
                self.current_level = (self.current_level + 1).min(lesson_plan::MAX_LEVEL);
                self.sessions_at_level = 0;
                self.level_accuracy_sum = 0.0;
                self.drill_generator.set_level(self.current_level);
                advanced = true;

                // Show level summary
                let level_sessions = self.rt.block_on(
                    self.store.get_sessions_at_level(LOCAL_USER_ID, completed_level)
                ).unwrap_or_default();

                let desc = lesson_plan::level_description(completed_level);
                self.level_summary = Some(cx.new(|_cx| {
                    LevelSummary::new(
                        completed_level,
                        self.current_level,
                        desc,
                        level_sessions,
                    )
                }));
            }

            // Persist lesson progress
            let progress = LessonProgress {
                user_id: LOCAL_USER_ID.into(),
                current_level: self.current_level,
                unlocked_chars: lesson_plan::chars_at_level(self.current_level),
                sessions_at_level: self.sessions_at_level,
                accuracy_threshold_met: !advanced && (self.level_accuracy_sum / self.sessions_at_level.max(1) as f64) >= lesson_plan::DEFAULT_ACCURACY_THRESHOLD,
                accuracy_sum: self.level_accuracy_sum,
                last_updated: now,
            };
            let _ = self.rt.block_on(self.store.save_lesson_progress(&progress));

            // Show session results (unless level summary is already showing)
            if !advanced {
                let word_count = self.typing_engine.target_text().split_whitespace().count();
                let duration_secs = (now - self.session_started_at).num_milliseconds() as f64 / 1000.0;
                let best = self.level_bests.get(&self.current_level).copied();
                let desc = lesson_plan::level_description(self.current_level);
                let session_events = self.typing_engine.events().to_vec();
                self.session_results = Some(cx.new(|_cx| {
                    SessionResults::new(
                        wpm,
                        accuracy,
                        self.typing_engine.error_count(),
                        word_count,
                        duration_secs,
                        self.current_level,
                        desc,
                        best.map(|(a, _)| a),
                        best.map(|(_, w)| w),
                        &session_events,
                    )
                }));
            }
        }

        // Prepare next session text
        let next_text = match self.mode {
            AppMode::Lesson => Self::generate_lesson_text(self.current_level),
            AppMode::Drill => {
                let per_key = metrics::per_key_stats(self.typing_engine.events());
                self.drill_generator.update_difficulties(&per_key, 150.0);
                self.drill_generator.generate(60)
            }
            AppMode::FreeTyping => {
                use rand::seq::SliceRandom;
                let mut rng = rand::thread_rng();
                let words = crate::engine::word_lists::COMMON_WORDS;
                let mut text = String::new();
                while text.len() < 100 {
                    if !text.is_empty() { text.push(' '); }
                    text.push_str(words.choose(&mut rng).unwrap());
                }
                text
            }
            AppMode::Settings | AppMode::Reflex => return,
        };

        self.typing_engine.reset(&next_text);
        self.streak = 0;
        self.session_started_at = now;

        self.typing_area.update(cx, |area, cx| {
            area.reset(&next_text);
            cx.notify();
        });

        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            if let Some(ch) = next_text.chars().next() {
                kv.highlight_for_char(ch);
            }
            cx.notify();
        });

        let current_level = self.current_level;
        let sessions_at_level = self.sessions_at_level;
        let best_for_level = self.level_bests.get(&current_level).copied();
        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            mp.set_level(current_level, &lesson_plan::level_description(current_level));
            mp.set_sessions_at_level(sessions_at_level);
            if let Some((acc, wpm)) = best_for_level {
                mp.set_best_stats(Some(acc), Some(wpm));
            } else {
                mp.set_best_stats(None, None);
            }
            cx.notify();
        });

        cx.notify();
    }

    /// Quick restart: save partial session stats, generate new text, no results overlay.
    fn quick_restart(&mut self, cx: &mut Context<Self>) {
        let events = self.typing_engine.events();

        // Only save if we've typed at least a few characters
        if events.len() >= 5 {
            let now = chrono::Utc::now();
            let accuracy = metrics::calculate_accuracy(events);
            let wpm = metrics::calculate_wpm(events);

            let current_level_for_session = if self.mode == AppMode::Lesson {
                Some(self.current_level)
            } else {
                None
            };

            let session = TypingSession {
                id: uuid::Uuid::new_v4().to_string(),
                user_id: LOCAL_USER_ID.into(),
                mode: match self.mode {
                    AppMode::Lesson => SessionMode::Lesson,
                    AppMode::Drill => SessionMode::Drill,
                    _ => SessionMode::FreeTyping,
                },
                level: current_level_for_session,
                started_at: self.session_started_at,
                ended_at: now,
                target_text: self.typing_engine.target_text(),
                typed_text: self.typing_engine.typed_text(),
                wpm,
                accuracy,
                key_events: events.to_vec(),
            };
            let _ = self.rt.block_on(self.store.save_session(&session));

            // Update per-key stats
            let per_key = metrics::per_key_stats(events);
            let key_stats: Vec<KeyStat> = per_key
                .iter()
                .map(|(ch, m)| KeyStat {
                    user_id: LOCAL_USER_ID.into(),
                    character: *ch,
                    total_presses: m.total as u64,
                    correct_presses: m.correct as u64,
                    average_time_ms: m.avg_time_ms,
                    last_updated: now,
                })
                .collect();
            let _ = self.rt.block_on(self.store.update_key_stats(LOCAL_USER_ID, &key_stats));

            // Update level stats
            if self.mode == AppMode::Lesson {
                let entry = self.level_bests.entry(self.current_level).or_insert((0.0, 0.0));
                if accuracy > entry.0 { entry.0 = accuracy; }
                if wpm > entry.1 { entry.1 = wpm; }

                if let Ok(avgs) = self.rt.block_on(self.store.get_average_stats_per_level(LOCAL_USER_ID)) {
                    self.level_averages = avgs.into_iter().map(|la| (la.level, (la.avg_accuracy, la.avg_wpm))).collect();
                }
            }
        }

        // Generate new text and reset
        let next_text = match self.mode {
            AppMode::Lesson => Self::generate_lesson_text(self.current_level),
            AppMode::Drill => {
                let per_key = metrics::per_key_stats(self.typing_engine.events());
                self.drill_generator.update_difficulties(&per_key, 150.0);
                self.drill_generator.generate(60)
            }
            AppMode::FreeTyping => {
                use rand::seq::SliceRandom;
                let mut rng = rand::thread_rng();
                let words = crate::engine::word_lists::COMMON_WORDS;
                let mut text = String::new();
                while text.len() < 100 {
                    if !text.is_empty() { text.push(' '); }
                    text.push_str(words.choose(&mut rng).unwrap());
                }
                text
            }
            AppMode::Settings | AppMode::Reflex => return,
        };

        self.typing_engine.reset(&next_text);
        self.streak = 0;
        self.session_started_at = chrono::Utc::now();
        self.session_results = None;

        self.typing_area.update(cx, |area, cx| {
            area.reset(&next_text);
            cx.notify();
        });

        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            if let Some(ch) = next_text.chars().next() {
                kv.highlight_for_char(ch);
            }
            cx.notify();
        });

        let current_level = self.current_level;
        let best_for_level = self.level_bests.get(&current_level).copied();
        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            mp.set_level(current_level, &lesson_plan::level_description(current_level));
            if let Some((acc, wpm)) = best_for_level {
                mp.set_best_stats(Some(acc), Some(wpm));
            } else {
                mp.set_best_stats(None, None);
            }
            cx.notify();
        });

        cx.notify();
    }

    // ── Reflex mode ──────────────────────────────────────────────

    fn start_reflex_round(&mut self, cx: &mut Context<Self>) {
        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            kv.set_highlighted_keys(vec![]);
            cx.notify();
        });

        self.reflex_view.update(cx, |view, cx| {
            view.state = ReflexState::Countdown;
            cx.notify();
        });

        let delay_ms = rand::thread_rng().gen_range(1000u64..=2000);
        let ch = self.reflex_engine.pick_character();

        self.reflex_timer = Some(cx.spawn(async move |this, cx| {
            smol::Timer::after(Duration::from_millis(delay_ms)).await;
            let _ = this.update(cx, |this, cx| {
                this.reveal_reflex_char(ch, cx);
            });
        }));
    }

    fn reveal_reflex_char(&mut self, ch: char, cx: &mut Context<Self>) {
        if self.mode != AppMode::Reflex {
            return;
        }
        self.reflex_shown_at = Some(Instant::now());
        self.reflex_view.update(cx, |view, cx| {
            view.state = ReflexState::Showing(ch);
            cx.notify();
        });
        // Don't highlight keyboard — user must find the key themselves
        cx.notify();
    }

    fn handle_reflex_key(&mut self, typed_char: char, cx: &mut Context<Self>) {
        // In Idle state, any key starts the first round
        let is_idle = self.reflex_view.read(cx).state.is_idle();
        if is_idle {
            self.start_reflex_round(cx);
            return;
        }

        // Only process during Showing state
        let expected = self.reflex_view.read(cx).state.showing_char();
        let Some(expected) = expected else { return };
        let Some(shown_at) = self.reflex_shown_at.take() else { return };

        let reaction_ms = shown_at.elapsed().as_millis() as u64;
        let translated = self.key_mapper.translate(typed_char);
        let correct = translated == expected;

        // Update engine stats (may silently advance level)
        self.reflex_engine.record_attempt(correct, reaction_ms);

        // Update view
        self.reflex_view.update(cx, |view, cx| {
            view.state = ReflexState::Feedback {
                correct,
                expected,
                reaction_ms,
            };
            view.total_attempts = self.reflex_engine.total_attempts();
            view.accuracy = self.reflex_engine.accuracy();
            view.avg_reaction_ms = self.reflex_engine.avg_reaction_ms();
            view.streak = self.reflex_engine.streak();
            cx.notify();
        });

        // Update keyboard feedback
        let layout = colemak_dh_layout();
        if correct {
            if let Some((id, _)) = layout.key_for_char(expected) {
                self.keyboard_view.update(cx, |kv, cx| {
                    kv.set_correct_keys(vec![id]);
                    kv.highlight_for_char(expected);
                    cx.notify();
                });
            }
        } else {
            let correct_key = layout.key_for_char(expected).map(|(id, _)| id);
            let wrong_key = layout.key_for_char(translated).map(|(id, _)| id);
            self.keyboard_view.update(cx, |kv, cx| {
                if let Some(id) = wrong_key {
                    kv.set_incorrect_keys(vec![id]);
                }
                if let Some(id) = correct_key {
                    kv.set_correct_keys(vec![id]);
                    kv.highlight_for_char(expected);
                }
                cx.notify();
            });
        }

        // Start timer for next round
        self.reflex_timer = Some(cx.spawn(async move |this, cx| {
            smol::Timer::after(Duration::from_millis(600)).await;
            let _ = this.update(cx, |this, cx| {
                this.start_reflex_round(cx);
            });
        }));

        cx.notify();
    }

    // ── Mode switching ─────────────────────────────────────────

    fn switch_mode(&mut self, mode: AppMode, cx: &mut Context<Self>) {
        if mode == AppMode::Settings {
            self.previous_mode = self.mode;
            self.mode = AppMode::Settings;
            cx.notify();
            return;
        }

        // Cancel any pending reflex timer when leaving reflex mode
        self.reflex_timer = None;

        self.mode = mode;
        self.level_summary = None;
        self.session_results = None;

        if mode == AppMode::Reflex {
            // Reset reflex view to idle
            self.reflex_view.update(cx, |view, cx| {
                view.state = ReflexState::Idle;
                view.total_attempts = self.reflex_engine.total_attempts();
                view.accuracy = self.reflex_engine.accuracy();
                view.avg_reaction_ms = self.reflex_engine.avg_reaction_ms();
                view.streak = self.reflex_engine.streak();
                cx.notify();
            });
            self.keyboard_view.update(cx, |kv, cx| {
                kv.clear_feedback();
                kv.set_highlighted_keys(vec![]);
                cx.notify();
            });
            cx.notify();
            return;
        }

        let session_mode = match mode {
            AppMode::Lesson => SessionMode::Lesson,
            AppMode::Drill => SessionMode::Drill,
            _ => SessionMode::FreeTyping,
        };

        let text = match mode {
            AppMode::Lesson => Self::generate_lesson_text(self.current_level),
            AppMode::Drill => {
                self.drill_generator.set_level(self.current_level);
                self.drill_generator.generate(60)
            }
            AppMode::FreeTyping => {
                use rand::seq::SliceRandom;
                let mut rng = rand::thread_rng();
                let words = crate::engine::word_lists::COMMON_WORDS;
                let mut text = String::new();
                while text.len() < 100 {
                    if !text.is_empty() { text.push(' '); }
                    text.push_str(words.choose(&mut rng).unwrap());
                }
                text
            }
            AppMode::Settings | AppMode::Reflex => return,
        };

        let mut engine = TypingEngine::new(&text, session_mode);
        engine.set_flow_mode(self.user_settings.flow_mode);
        self.typing_engine = engine;
        self.streak = 0;
        self.session_started_at = chrono::Utc::now();

        let flow_mode = self.user_settings.flow_mode;
        self.typing_area.update(cx, |area, cx| {
            area.reset(&text);
            area.set_flow_mode(flow_mode);
            cx.notify();
        });

        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            if let Some(ch) = text.chars().next() {
                kv.highlight_for_char(ch);
            }
            cx.notify();
        });

        let goal_focus = self.goal_focus_for_mode(mode);
        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            mp.set_goal_focus(goal_focus);
            if mode == AppMode::Lesson {
                mp.set_level(self.current_level, &lesson_plan::level_description(self.current_level));
                mp.set_sessions_at_level(self.sessions_at_level);
            }
            cx.notify();
        });

        cx.notify();
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        // Read settings from the view and persist
        self.settings_view.update(cx, |view, _cx| {
            if view.changed {
                self.user_settings.lesson_focus = view.lesson_focus;
                self.user_settings.drill_focus = view.drill_focus;
                self.user_settings.free_typing_focus = view.free_typing_focus;
                self.user_settings.flow_mode = view.flow_mode;
                let _ = self.rt.block_on(self.store.save_user_settings(&self.user_settings));
                view.changed = false;
            }
        });

        // Apply flow mode to engine and typing area
        let flow_mode = self.user_settings.flow_mode;
        self.typing_engine.set_flow_mode(flow_mode);
        self.typing_area.update(cx, |area, cx| {
            area.set_flow_mode(flow_mode);
            cx.notify();
        });

        // Update metrics panel with new goal focus
        let previous = self.previous_mode;
        let goal_focus = self.goal_focus_for_mode(previous);
        self.metrics_panel.update(cx, |mp, cx| {
            mp.set_goal_focus(goal_focus);
            cx.notify();
        });

        self.mode = previous;
        cx.notify();
    }

    fn switch_level(&mut self, level: u32, cx: &mut Context<Self>) {
        self.current_level = level;
        self.sessions_at_level = 0;
        self.level_accuracy_sum = 0.0;
        self.drill_generator.set_level(level);

        let text = Self::generate_lesson_text(level);
        let mut engine = TypingEngine::new(&text, SessionMode::Lesson);
        engine.set_flow_mode(self.user_settings.flow_mode);
        self.typing_engine = engine;
        self.streak = 0;
        self.session_started_at = chrono::Utc::now();

        let flow_mode = self.user_settings.flow_mode;
        self.typing_area.update(cx, |area, cx| {
            area.reset(&text);
            area.set_flow_mode(flow_mode);
            cx.notify();
        });

        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            if let Some(ch) = text.chars().next() {
                kv.highlight_for_char(ch);
            }
            cx.notify();
        });

        let best_for_level = self.level_bests.get(&level).copied();
        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            mp.set_level(level, &lesson_plan::level_description(level));
            mp.set_sessions_at_level(0);
            if let Some((acc, wpm)) = best_for_level {
                mp.set_best_stats(Some(acc), Some(wpm));
            } else {
                mp.set_best_stats(None, None);
            }
            cx.notify();
        });

        // Persist the level change
        let now = chrono::Utc::now();
        let progress = LessonProgress {
            user_id: LOCAL_USER_ID.into(),
            current_level: level,
            unlocked_chars: lesson_plan::chars_at_level(level),
            sessions_at_level: 0,
            accuracy_threshold_met: false,
            accuracy_sum: 0.0,
            last_updated: now,
        };
        let _ = self.rt.block_on(self.store.save_lesson_progress(&progress));

        cx.notify();
    }

    fn mode_description(&self) -> &'static str {
        match self.mode {
            AppMode::Lesson => "Guided lessons that introduce Colemak-DH keys progressively. \
                Complete sessions with 95%+ accuracy to advance to the next level.",
            AppMode::Drill => "Targeted drills that focus on your weakest keys. \
                The more you struggle with a key, the more it appears.",
            AppMode::FreeTyping => "Open practice with common English words. \
                Type at your own pace with no level restrictions.",
            AppMode::Reflex => "React to randomly appearing characters and find the correct key. \
                New characters are introduced as your accuracy and speed improve.",
            AppMode::Settings => "",
        }
    }

    fn render_level_selector(&self, cx: &mut Context<Self>) -> Div {
        let mut container = div()
            .flex()
            .flex_wrap()
            .gap_1()
            .px_4()
            .py_2();

        for level in 0..=lesson_plan::MAX_LEVEL {
            let is_current = self.current_level == level;
            let avg = self.level_averages.get(&level);
            let has_stats = avg.is_some();
            let new_chars = lesson_plan::new_chars_at_level(level);

            let label = if new_chars.is_empty() {
                format!("{level}")
            } else {
                let chars: String = new_chars.iter().collect();
                format!("{level}: {chars}")
            };

            let mut btn = div()
                .id(SharedString::from(format!("level-{level}")))
                .flex()
                .flex_col()
                .items_center()
                .min_w(px(60.0))
                .px_2()
                .py_1()
                .rounded(px(2.0))
                .border_1()
                .cursor_pointer();

            if is_current {
                btn = btn
                    .bg(Theme::glow_cyan())
                    .border_color(Theme::amber())
                    .child(div().text_xs().text_color(Theme::amber()).child(label));
            } else if has_stats {
                btn = btn
                    .bg(Theme::surface0())
                    .border_color(Theme::surface1())
                    .hover(|s| s.border_color(Theme::amber_dim()))
                    .child(div().text_xs().text_color(Theme::text()).child(label));
            } else {
                // Incomplete: visually dimmed
                btn = btn
                    .bg(Theme::crust())
                    .border_color(Theme::surface0())
                    .hover(|s| s.border_color(Theme::amber_dim()))
                    .child(div().text_xs().text_color(Theme::overlay0()).child(label));
            }

            // Always show stats row (averages)
            if let Some(&(acc, wpm)) = avg {
                let acc_color = if acc >= 0.95 { Theme::green() } else { Theme::subtext0() };
                btn = btn.child(
                    div()
                        .flex()
                        .gap_2()
                        .child(div().text_xs().text_color(acc_color).child(format!("{:.0}%", acc * 100.0)))
                        .child(div().text_xs().text_color(Theme::subtext0()).child(format!("{:.0}wpm", wpm)))
                );
            } else {
                btn = btn.child(
                    div()
                        .text_xs()
                        .text_color(Theme::overlay0())
                        .child("—")
                );
            }

            btn = btn.on_mouse_down(MouseButton::Left, {
                cx.listener(move |this, _event, _window, cx| {
                    if this.mode == AppMode::Lesson {
                        this.switch_level(level, cx);
                    }
                })
            });

            container = container.child(btn);
        }

        container
    }

    fn switch_physical_layout(&mut self, kind: PhysicalLayoutKind, cx: &mut Context<Self>) {
        self.physical_layout_kind = kind;
        let physical_layout = match kind {
            PhysicalLayoutKind::StandardAnsi => standard_ansi_layout(),
            PhysicalLayoutKind::Kinesis360Pro => kinesis360_layout(),
        };
        let logical_layout = colemak_dh_layout();

        self.keyboard_view = cx.new(|_cx| {
            let mut kv = KeyboardView::new(physical_layout, logical_layout);
            if let Some(ch) = self.typing_engine.expected_char() {
                kv.highlight_for_char(ch);
            }
            kv
        });

        cx.notify();
    }

    fn render_mode_button(
        &self,
        label: &'static str,
        mode: AppMode,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_active = self.mode == mode || (self.mode == AppMode::Settings && self.previous_mode == mode);
        let (bg, border, text_color) = if is_active {
            (Theme::glow_cyan(), Theme::cyan(), Theme::cyan())
        } else {
            (Theme::surface0(), Theme::surface1(), Theme::subtext0())
        };

        let mut btn = div()
            .px_3()
            .py_1()
            .rounded(px(2.0))
            .border_1()
            .bg(bg)
            .border_color(border)
            .text_color(text_color)
            .text_sm()
            .cursor_pointer();

        if !is_active {
            btn = btn.hover(|s| s.border_color(Theme::cyan_dim()).text_color(Theme::text()));
        }

        btn.on_mouse_down(MouseButton::Left, {
            cx.listener(move |this, _event, _window, cx| {
                this.switch_mode(mode, cx);
            })
        })
        .child(label)
    }

    fn render_layout_button(
        &self,
        label: &'static str,
        kind: PhysicalLayoutKind,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_active = self.physical_layout_kind == kind;
        let (bg, border, text_color) = if is_active {
            (Theme::glow_cyan(), Theme::amber(), Theme::amber())
        } else {
            (Theme::surface0(), Theme::surface1(), Theme::subtext0())
        };

        let mut btn = div()
            .px_3()
            .py_1()
            .rounded(px(2.0))
            .border_1()
            .bg(bg)
            .border_color(border)
            .text_color(text_color)
            .text_sm()
            .cursor_pointer();

        if !is_active {
            btn = btn.hover(|s| s.border_color(Theme::amber_dim()).text_color(Theme::text()));
        }

        btn.on_mouse_down(MouseButton::Left, {
            cx.listener(move |this, _event, _window, cx| {
                this.switch_physical_layout(kind, cx);
            })
        })
        .child(label)
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let translation_label = if self.os_is_qwerty {
            "QWERTY (translating)"
        } else {
            "Colemak-DH (native)"
        };

        let title_bar = div()
            .id("title-bar")
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .h(px(34.0))
            .px_3()
            .bg(Theme::crust())
            .border_b_1()
            .border_color(Theme::cyan_dim())
            .on_mouse_down(MouseButton::Left, cx.listener(|_this, _event, window, _cx| {
                window.start_window_move();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::cyan_dim())
                            .child("\u{25C6}") // ◆
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(Theme::cyan())
                            .child("COLEMAK-DH TYPING TUTOR")
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::overlay0())
                            .child("// TACTICAL TRAINING SYSTEM")
                    )
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_0()
                    .child(
                        div()
                            .id("btn-minimize")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(34.0))
                            .h(px(34.0))
                            .text_lg()
                            .text_color(Theme::subtext0())
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::surface1()).text_color(Theme::cyan()))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(|_, window, _cx| {
                                window.minimize_window();
                            })
                            .child("\u{2500}") // ─
                    )
                    .child(
                        div()
                            .id("btn-maximize")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(34.0))
                            .h(px(34.0))
                            .text_lg()
                            .text_color(Theme::subtext0())
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::surface1()).text_color(Theme::cyan()))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(|_, window, _cx| {
                                window.zoom_window();
                            })
                            .child("\u{25A1}") // □
                    )
                    .child(
                        div()
                            .id("btn-close")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(34.0))
                            .h(px(34.0))
                            .text_lg()
                            .text_color(Theme::subtext0())
                            .cursor_pointer()
                            .hover(|s| s.bg(Theme::red()).text_color(gpui::rgb(0xffffff)))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(|_, window, _cx| {
                                window.remove_window();
                            })
                            .child("\u{2715}") // ✕
                    )
            );

        let is_settings = self.mode == AppMode::Settings;
        let toolbar = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px_4()
            .py_2()
            .bg(Theme::mantle())
            .border_b_1()
            .border_color(Theme::surface0())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::cyan_dim())
                            .child("MODE")
                    )
                    .child(self.render_mode_button("LESSON [F1]", AppMode::Lesson, cx))
                    .child(self.render_mode_button("DRILL [F2]", AppMode::Drill, cx))
                    .child(self.render_mode_button("FREE TYPE [F3]", AppMode::FreeTyping, cx))
                    .child(self.render_mode_button("REFLEX [F6]", AppMode::Reflex, cx))
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::amber_dim())
                            .child("LAYOUT")
                    )
                    .child(self.render_layout_button("STANDARD", PhysicalLayoutKind::StandardAnsi, cx))
                    .child(self.render_layout_button("KINESIS 360", PhysicalLayoutKind::Kinesis360Pro, cx))
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::overlay0())
                            .px_2()
                            .child(translation_label)
                    )
                    .child({
                        let (bg, border, tc) = if is_settings {
                            (Theme::glow_cyan(), Theme::amber(), Theme::amber())
                        } else {
                            (Theme::surface0(), Theme::surface1(), Theme::subtext0())
                        };
                        let mut btn = div()
                            .px_3()
                            .py_1()
                            .rounded(px(2.0))
                            .border_1()
                            .bg(bg)
                            .border_color(border)
                            .text_color(tc)
                            .text_sm()
                            .cursor_pointer();
                        if !is_settings {
                            btn = btn.hover(|s| s.border_color(Theme::amber_dim()).text_color(Theme::text()));
                        }
                        btn.on_mouse_down(MouseButton::Left, cx.listener(|this, _event, _window, cx| {
                                if this.mode == AppMode::Settings {
                                    this.close_settings(cx);
                                } else {
                                    this.switch_mode(AppMode::Settings, cx);
                                }
                            }))
                            .child("CONFIG [F4]")
                    })
            );

        let mut main = div()
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(Theme::base())
            .text_color(Theme::text())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                match &event.keystroke.key {
                    key if key == "f1" => { this.switch_mode(AppMode::Lesson, cx); return; }
                    key if key == "f2" => { this.switch_mode(AppMode::Drill, cx); return; }
                    key if key == "f3" => { this.switch_mode(AppMode::FreeTyping, cx); return; }
                    key if key == "f4" => {
                        if this.mode == AppMode::Settings {
                            this.close_settings(cx);
                        } else {
                            this.switch_mode(AppMode::Settings, cx);
                        }
                        return;
                    }
                    key if key == "f5" => {
                        let next = match this.physical_layout_kind {
                            PhysicalLayoutKind::StandardAnsi => PhysicalLayoutKind::Kinesis360Pro,
                            PhysicalLayoutKind::Kinesis360Pro => PhysicalLayoutKind::StandardAnsi,
                        };
                        this.switch_physical_layout(next, cx);
                        return;
                    }
                    key if key == "f6" => { this.switch_mode(AppMode::Reflex, cx); return; }
                    key if key == "backspace" => {
                        if this.mode != AppMode::Settings && this.typing_engine.flow_mode() {
                            if this.typing_engine.process_backspace() {
                                this.typing_area.update(cx, |area, cx| {
                                    area.backspace();
                                    cx.notify();
                                });
                                if let Some(ch) = this.typing_engine.expected_char() {
                                    this.keyboard_view.update(cx, |kv, cx| {
                                        kv.clear_feedback();
                                        kv.highlight_for_char(ch);
                                        cx.notify();
                                    });
                                }
                                cx.notify();
                            }
                        }
                        return;
                    }
                    key if key == "escape" && this.mode == AppMode::Settings => {
                        this.close_settings(cx);
                        return;
                    }
                    key if key == "enter" && event.keystroke.modifiers.control => {
                        if this.mode != AppMode::Settings {
                            this.quick_restart(cx);
                        }
                        return;
                    }
                    _ => {}
                }

                // Handle typing input
                if this.mode != AppMode::Settings {
                    if let Some(key_char) = &event.keystroke.key_char {
                        if let Some(ch) = key_char.chars().next() {
                            if !event.keystroke.modifiers.platform
                                && !event.keystroke.modifiers.control
                                && !event.keystroke.modifiers.alt
                            {
                                if this.mode == AppMode::Reflex {
                                    this.handle_reflex_key(ch, cx);
                                } else {
                                    this.handle_keystroke(ch, cx);
                                }
                            }
                        }
                    }
                }
            }))
            // Title bar and toolbar
            .child(title_bar)
            .child(toolbar);

        if self.mode == AppMode::Settings {
            // Settings view
            main = main.child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.settings_view.clone())
            );
        } else if self.mode == AppMode::Reflex {
            // Mode description
            main = main.child(
                div()
                    .px_4()
                    .pt_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(Theme::overlay0())
                            .px_1()
                            .child(self.mode_description())
                    )
            );

            // Reflex view (centered)
            main = main.child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px_8()
                    .child(self.reflex_view.clone())
            );

            // Keyboard
            main = main.child(
                div()
                    .pb_4()
                    .child(self.keyboard_view.clone())
            );

            // Version number (bottom-left)
            main = main.child(
                div()
                    .absolute()
                    .bottom(px(8.0))
                    .left(px(12.0))
                    .text_xs()
                    .text_color(Theme::overlay0())
                    .child(concat!("v", env!("CARGO_PKG_VERSION"))),
            );
        } else {
            // Metrics + mode description + level selector
            let mut top_section = div()
                .px_4()
                .pt_3()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.metrics_panel.clone())
                .child(
                    div()
                        .text_xs()
                        .text_color(Theme::overlay0())
                        .px_1()
                        .child(self.mode_description())
                );

            if self.mode == AppMode::Lesson {
                top_section = top_section.child(self.render_level_selector(cx));
            }

            main = main.child(top_section);

            // Content area: typing area + optional level summary overlay
            let mut content = div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .px_8()
                .gap_4();

            content = content.child(self.typing_area.clone());

            main = main.child(content);

            // Keyboard
            main = main.child(
                div()
                    .pb_4()
                    .child(self.keyboard_view.clone())
            );

            // Version number (bottom-left)
            main = main.child(
                div()
                    .absolute()
                    .bottom(px(8.0))
                    .left(px(12.0))
                    .text_xs()
                    .text_color(Theme::overlay0())
                    .child(concat!("v", env!("CARGO_PKG_VERSION"))),
            );

            // Floating modals (level summary or session results)
            let modal_content: Option<AnyElement> = if let Some(ref summary) = self.level_summary {
                Some(summary.clone().into_any_element())
            } else if let Some(ref results) = self.session_results {
                Some(results.clone().into_any_element())
            } else {
                None
            };

            if let Some(content) = modal_content {
                main = main.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(gpui::black())
                        .opacity(0.6),
                );
                main = main.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(content),
                );
            }
        }

        main
    }
}
