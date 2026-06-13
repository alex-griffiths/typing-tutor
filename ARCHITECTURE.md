# Architecture

## Overview

The application follows a **Layered Entity Architecture** with three distinct layers. The design prioritises testability by keeping the domain layer free of UI framework dependencies, and flexibility by abstracting storage behind a trait.

```
┌──────────────────────────────────────────────────────────┐
│  UI Layer (src/ui/)                                      │
│  GPUI entities that implement Render.                    │
│  Handles input events, delegates to domain layer,        │
│  observes domain entities for re-rendering.              │
├──────────────────────────────────────────────────────────┤
│  Domain Layer (src/engine/, src/layout/)                 │
│  Pure Rust structs and functions. No GPUI dependency.    │
│  Contains all business logic: typing, metrics,           │
│  spaced repetition, lesson planning, key mapping.        │
├──────────────────────────────────────────────────────────┤
│  Data Layer (src/storage/)                               │
│  Async Storage trait with SQLite implementation.         │
│  Persists sessions, key stats, lesson progress,          │
│  and spaced repetition state.                            │
└──────────────────────────────────────────────────────────┘
```

## Why Not MVVM

MVVM works well in frameworks with two-way data binding (WPF, SwiftUI, Vue). GPUI uses an entity-based reactive model: state lives in `Entity<T>` wrappers, changes propagate via `cx.notify()`, and renders rebuild the element tree each frame. Forcing MVVM onto GPUI would mean fighting the framework's grain.

The domain entities (`TypingEngine`, `KeyMapper`, etc.) effectively serve the ViewModel role -- they hold state and expose methods that the UI calls -- but without the two-way binding ceremony.

## Module Structure

```
src/
  main.rs                     App entry point, window creation
  lib.rs                      Public module exports (for tests)

  ui/                         UI Layer
    app.rs                    AppShell -- root view, mode switching, keystroke dispatch
    keyboard_view.rs          Visual keyboard with finger coloring and highlights
    typing_area.rs            Target text display with per-character feedback
    metrics_panel.rs          Live WPM, accuracy, streak, progress
    theme.rs                  Catppuccin Mocha colour palette and sizing constants

  engine/                     Domain Layer
    typing_engine.rs          Core state machine: target text, cursor, keystroke processing
    key_mapper.rs             QWERTY <-> Colemak-DH bidirectional translation
    metrics.rs                WPM calculation, accuracy, per-key stats, difficulty scoring
    spaced_repetition.rs      SM-2 algorithm for per-key review scheduling
    lesson_plan.rs            16-level progressive key introduction sequence
    drill_generator.rs        Difficulty-weighted practice text generation
    word_lists.rs             Built-in English words, pangrams, row-specific word sets

  layout/                     Layout Data
    mod.rs                    Core types: PhysicalKey, PhysicalLayout, LogicalLayout, Finger
    qwerty.rs                 QWERTY logical layout (key-to-character mappings)
    colemak_dh.rs             Colemak-DH logical layout (ANSI and matrix variants)
    staggered.rs              Standard ANSI physical layout with row stagger offsets
    kinesis360.rs             Kinesis Advantage 360 Pro physical layout with column stagger

  storage/                    Data Layer
    mod.rs                    Storage trait definition
    models.rs                 Data types: TypingSession, KeyEvent, KeyStat, LessonProgress, etc.
    sqlite.rs                 SQLite implementation of the Storage trait

tests/
  integration_tests.rs        End-to-end flows through domain + storage layers
```

## Design Decisions

### Pure domain logic

The most important architectural choice. `TypingEngine`, `KeyMapper`, `SpacedRepetition`, `LessonPlan`, `DrillGenerator`, and all metric functions are plain Rust structs with no dependency on GPUI. This means:

- **80%+ of the logic is testable** without a window or render context
- Unit tests run in milliseconds with no setup
- The domain layer could be reused in a different UI framework (egui, terminal, web via WASM)

The UI layer wraps these structs in `Entity<T>` and calls `cx.notify()` after mutations.

### Physical vs logical layout separation

Keyboard layouts are split into two orthogonal concerns:

- **Physical layout** -- Where keys are positioned on the board. Defines x/y coordinates, key sizes, finger assignments, and row stagger (for ANSI) or column stagger (for Kinesis). Data only, no rendering logic.
- **Logical layout** -- What character each physical key produces. Maps key IDs like `"KeyA"` to characters like `'a'` (QWERTY) or `'a'` (Colemak-DH, same key in this case).

This separation means:
- Adding a new physical board (e.g., Corne, Moonlander) requires only a new data file
- Adding a new character layout (e.g., Dvorak) requires only a new logical mapping
- The keyboard renderer works with any combination of physical + logical layout

Key IDs use web-standard `KeyboardEvent.code` names (`"KeyA"`, `"Digit1"`, `"Space"`) as the stable identifier that links physical and logical layouts.

### Key translation via physical key identity

When the OS is set to QWERTY but the user is learning Colemak-DH, the `KeyMapper` translates by finding the physical key behind each character:

1. User presses a physical key
2. OS (QWERTY) produces a character, e.g. `'s'`
3. `KeyMapper` looks up: which physical key produces `'s'` in QWERTY? -> `"KeyS"`
4. What does `"KeyS"` produce in Colemak-DH? -> `'r'`
5. The app sees `'r'` as the typed character

This approach works because the physical key IDs are stable across layouts. The reverse lookup (`os_key_for_target_char`) enables hint display: "To type 'r', press the 's' key."

### Spaced repetition (SM-2 variant)

Each key has its own SM-2 entry tracking easiness factor, interval, and consecutive correct count. Grading is based on both correctness and response time relative to a baseline:

| Grade | Meaning |
|-------|---------|
| 5 | Correct, at or faster than baseline |
| 4 | Correct, slightly slow (1.2-2x baseline) |
| 3 | Correct, hesitant (2-3x baseline) |
| 2 | Correct, very slow (>3x baseline) |
| 1 | Incorrect, quick correction |
| 0 | Incorrect, slow |

Grades < 3 reset the consecutive count and set a 1-minute review interval. Grades >= 3 grow the interval by the easiness factor.

### Lesson progression

The 16 levels introduce characters in an order optimised for Colemak-DH:

1. Start with the most common home row letters (`n`, `e`) to build early confidence
2. Expand across the right home row, then left home row
3. Add top row keys, then bottom row
4. Level 5 is a consolidation level (no new keys) after the home row is complete
5. Level 15 adds space for full sentence practice

Advancement requires **95% accuracy** sustained over **at least 3 sessions** at the current level. This prevents rushing past keys that haven't been internalised.

### Storage trait for backend flexibility

The `Storage` trait uses async methods even for SQLite (via `sqlx` with a `tokio` runtime) to avoid a painful refactor when migrating to a hosted backend:

- **PostgreSQL**: Near-free migration since `sqlx` supports Postgres with the same query syntax
- **DynamoDB/MongoDB**: Requires a new trait implementation, but application code is unchanged because it only depends on the trait, never on `SqliteStore` directly

The data model avoids complex joins. Sessions embed their key events as a JSON blob rather than normalising into a separate table. This maps naturally to document stores.

A `user_id` field exists on all stored entities even in local-only mode (defaulting to `"local"`). This avoids a schema migration when multi-user or cloud sync is added later.

### GPUI entity observation for reactivity

The UI uses GPUI's entity observation model:

1. User types a key -> `KeyDownEvent` fires on `AppShell`
2. `AppShell` calls `typing_engine.process_key()`
3. `AppShell` updates child entities (`keyboard_view`, `typing_area`, `metrics_panel`) via `entity.update(cx, |view, cx| { ... cx.notify(); })`
4. `cx.notify()` marks entities dirty -> GPUI re-renders only the changed views

There is no manual "refresh" or "setState" pattern. Calling `cx.notify()` after a mutation is the only required step.

### Colour theme

The UI uses a [Catppuccin Mocha](https://github.com/catppuccin/catppuccin) inspired palette, centralised in `theme.rs`. Finger assignments use distinct colours:

| Finger | Colour |
|--------|--------|
| Pinky | Red |
| Ring | Peach |
| Middle | Green |
| Index | Blue |
| Thumb | Mauve |

### Nightly Rust requirement

GPUI (from the Zed editor) uses unstable Rust features (`cold_path` and others). The `rust-toolchain.toml` pins to nightly. This is a framework constraint, not an application choice.

### Nix flake for system dependencies

GPUI links against native libraries (fontconfig, Wayland, Vulkan, etc.). On NixOS these are not available system-wide without explicit configuration. The `flake.nix` provides a reproducible dev shell with all required libraries and sets `LD_LIBRARY_PATH` for runtime linking. A `.envrc` file integrates with direnv for automatic shell activation.
