use gpui::*;

use crate::engine::drill_generator::DrillGenerator;
use crate::engine::key_mapper::KeyMapper;
use crate::engine::lesson_plan;
use crate::engine::metrics;
use crate::engine::typing_engine::{KeystrokeResult, TypingEngine};
use crate::layout::*;
use crate::storage::models::SessionMode;
use crate::ui::keyboard_view::KeyboardView;
use crate::ui::metrics_panel::MetricsPanel;
use crate::ui::theme::Theme;
use crate::ui::typing_area::TypingArea;

/// The active mode in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Lesson,
    Drill,
    FreeTyping,
}

/// Root application state
pub struct AppShell {
    mode: AppMode,
    physical_layout_kind: PhysicalLayoutKind,
    os_is_qwerty: bool,

    key_mapper: KeyMapper,
    typing_engine: TypingEngine,
    drill_generator: DrillGenerator,

    keyboard_view: Entity<KeyboardView>,
    typing_area: Entity<TypingArea>,
    metrics_panel: Entity<MetricsPanel>,

    /// Consecutive correct keystrokes
    streak: usize,
    /// Current lesson level
    current_level: u32,
}

impl AppShell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let physical_layout_kind = PhysicalLayoutKind::StandardAnsi;
        let os_is_qwerty = true;

        let key_mapper = KeyMapper::new(
            if os_is_qwerty { LogicalLayoutKind::Qwerty } else { LogicalLayoutKind::ColemakDh },
            LogicalLayoutKind::ColemakDh,
        );

        let physical_layout = standard_ansi_layout();
        let logical_layout = colemak_dh_layout();

        // Start at lesson level 0
        let current_level = 0;
        let initial_text = Self::generate_lesson_text(current_level);

        let typing_engine = TypingEngine::new(&initial_text, SessionMode::Lesson);

        let keyboard_view = cx.new(|_cx| {
            let mut kv = KeyboardView::new(physical_layout, logical_layout);
            // Highlight the first expected key
            if let Some(ch) = initial_text.chars().next() {
                kv.highlight_for_char(ch);
            }
            kv
        });

        let typing_area = cx.new(|_cx| TypingArea::new(&initial_text));

        let metrics_panel = cx.new(|_cx| {
            let mut mp = MetricsPanel::new();
            mp.set_level(current_level, &lesson_plan::level_description(current_level));
            mp
        });

        Self {
            mode: AppMode::Lesson,
            physical_layout_kind,
            os_is_qwerty,
            key_mapper,
            typing_engine,
            drill_generator: DrillGenerator::new(current_level),
            keyboard_view,
            typing_area,
            metrics_panel,
            streak: 0,
            current_level,
        }
    }

    fn generate_lesson_text(level: u32) -> String {
        let chars = lesson_plan::chars_at_level(level);
        let words = crate::engine::word_lists::words_using_chars(&chars);

        if words.is_empty() {
            // Fallback: just repeat the available characters
            let mut text = String::new();
            let mut i = 0;
            while text.len() < 40 {
                text.push(chars[i % chars.len()]);
                i += 1;
                if i % 5 == 0 {
                    text.push(' ');
                }
            }
            text
        } else {
            use rand::seq::SliceRandom;
            let mut rng = rand::thread_rng();
            let mut text = String::new();
            while text.len() < 60 {
                if !text.is_empty() {
                    text.push(' ');
                }
                text.push_str(words.choose(&mut rng).unwrap());
            }
            text
        }
    }

    fn handle_keystroke(&mut self, typed_char: char, cx: &mut Context<Self>) {
        // Translate if needed
        let translated = self.key_mapper.translate(typed_char);

        let result = self.typing_engine.process_key(translated);

        match result {
            KeystrokeResult::Correct | KeystrokeResult::Finished => {
                self.streak += 1;

                self.typing_area.update(cx, |area, cx| {
                    area.mark_correct();
                    cx.notify();
                });

                // Find the physical key for highlighting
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
            KeystrokeResult::AlreadyFinished => {}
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
        // Generate next text based on mode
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
        };

        self.typing_engine.reset(&next_text);
        self.streak = 0;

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

        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            cx.notify();
        });
    }

    fn switch_mode(&mut self, mode: AppMode, cx: &mut Context<Self>) {
        self.mode = mode;

        let session_mode = match mode {
            AppMode::Lesson => SessionMode::Lesson,
            AppMode::Drill => SessionMode::Drill,
            AppMode::FreeTyping => SessionMode::FreeTyping,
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
        };

        self.typing_engine = TypingEngine::new(&text, session_mode);
        self.streak = 0;

        self.typing_area.update(cx, |area, cx| {
            area.reset(&text);
            cx.notify();
        });

        self.keyboard_view.update(cx, |kv, cx| {
            kv.clear_feedback();
            if let Some(ch) = text.chars().next() {
                kv.highlight_for_char(ch);
            }
            cx.notify();
        });

        self.metrics_panel.update(cx, |mp, cx| {
            mp.update(0.0, 0.0, 0, 0.0, 0);
            if mode == AppMode::Lesson {
                mp.set_level(self.current_level, &lesson_plan::level_description(self.current_level));
            }
            cx.notify();
        });

        cx.notify();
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
        let is_active = self.mode == mode;
        let bg = if is_active { Theme::blue() } else { Theme::surface0() };
        let text_color = if is_active { Theme::crust() } else { Theme::text() };

        div()
            .px_3()
            .py_1()
            .rounded(px(4.0))
            .bg(bg)
            .text_color(text_color)
            .text_sm()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, {
                let mode = mode;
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
        let bg = if is_active { Theme::mauve() } else { Theme::surface0() };
        let text_color = if is_active { Theme::crust() } else { Theme::text() };

        div()
            .px_3()
            .py_1()
            .rounded(px(4.0))
            .bg(bg)
            .text_color(text_color)
            .text_sm()
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, {
                let kind = kind;
                cx.listener(move |this, _event, _window, cx| {
                    this.switch_physical_layout(kind, cx);
                })
            })
            .child(label)
    }
}

impl Render for AppShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let translation_label = if self.os_is_qwerty {
            "QWERTY input (translating)"
        } else {
            "Colemak-DH input (native)"
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(Theme::base())
            .text_color(Theme::text())
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                // Handle mode switching with function keys
                match &event.keystroke.key {
                    key if key == "f1" => { this.switch_mode(AppMode::Lesson, cx); return; }
                    key if key == "f2" => { this.switch_mode(AppMode::Drill, cx); return; }
                    key if key == "f3" => { this.switch_mode(AppMode::FreeTyping, cx); return; }
                    key if key == "f5" => {
                        let next = match this.physical_layout_kind {
                            PhysicalLayoutKind::StandardAnsi => PhysicalLayoutKind::Kinesis360Pro,
                            PhysicalLayoutKind::Kinesis360Pro => PhysicalLayoutKind::StandardAnsi,
                        };
                        this.switch_physical_layout(next, cx);
                        return;
                    }
                    _ => {}
                }

                // Handle typing input
                if let Some(key_char) = &event.keystroke.key_char {
                    if let Some(ch) = key_char.chars().next() {
                        if !event.keystroke.modifiers.platform
                            && !event.keystroke.modifiers.control
                            && !event.keystroke.modifiers.alt
                        {
                            this.handle_keystroke(ch, cx);
                        }
                    }
                }
            }))
            // Header
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .bg(Theme::mantle())
                    .border_b_1()
                    .border_color(Theme::surface0())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(Theme::blue())
                                    .child("Colemak-DH Typing Tutor")
                            )
                            .child(div().text_color(Theme::surface1()).child("|"))
                            // Mode buttons
                            .child(self.render_mode_button("Lesson (F1)", AppMode::Lesson, cx))
                            .child(self.render_mode_button("Drill (F2)", AppMode::Drill, cx))
                            .child(self.render_mode_button("Free Type (F3)", AppMode::FreeTyping, cx))
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(self.render_layout_button("Standard", PhysicalLayoutKind::StandardAnsi, cx))
                            .child(self.render_layout_button("Kinesis 360", PhysicalLayoutKind::Kinesis360Pro, cx))
                            .child(div().text_color(Theme::surface1()).child("|"))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(Theme::overlay0())
                                    .child(translation_label)
                            )
                    )
            )
            // Metrics
            .child(
                div()
                    .px_4()
                    .pt_3()
                    .child(self.metrics_panel.clone())
            )
            // Typing area
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px_8()
                    .gap_4()
                    .child(self.typing_area.clone())
            )
            // Keyboard
            .child(
                div()
                    .pb_4()
                    .child(self.keyboard_view.clone())
            )
    }
}
