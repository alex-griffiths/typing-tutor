# Colemak-DH Typing Tutor

A desktop typing tutor for learning the [Colemak-DH](https://colemakmods.github.io/mod-dh/) keyboard layout, built with Rust using [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) (the Zed editor's UI framework) and [gpui-component](https://github.com/longbridge/gpui-component).

The application combines progressive lesson-based learning (inspired by [Colemak Academy](https://colemak.academy/)) with targeted drill practice for weak keys (inspired by [Keyzen](https://first20hours.github.io/keyzen-colemak/)) and free-form typing for WPM improvement.

## Features

- **Three practice modes:**
  - **Lesson** (F1) -- Progressive key introduction across 16 levels, starting from the home row and expanding outward. Advancement requires 95% accuracy over at least 3 sessions.
  - **Drill** (F2) -- Generates practice text weighted toward your weakest keys, respecting your current lesson level.
  - **Free Typing** (F3) -- Long-form practice with common English words for building speed.

- **Keyboard visualisation** with finger-coloured home row hints, next-key highlighting, and correct/incorrect feedback. Toggle between:
  - Standard ANSI staggered layout
  - Kinesis Advantage 360 Pro split columnar layout (F5 to switch)

- **QWERTY translation** -- If your OS is set to QWERTY, the app translates key presses to Colemak-DH so you can practice without changing your system layout.

- **Spaced repetition** -- SM-2 algorithm tracks per-key difficulty and schedules review of keys you struggle with.

- **Live metrics** -- WPM, accuracy, error count, streak, and progress displayed in real time.

- **Persistent progress** -- SQLite database stores session history, per-key statistics, lesson progress, and spaced repetition state.

## Prerequisites

- **Nightly Rust** -- The project includes a `rust-toolchain.toml` that selects nightly automatically.
- **System libraries** -- GPUI requires fontconfig, Wayland/X11 headers, Vulkan, and other native dependencies. On NixOS (or any system with Nix), these are provided by the included flake.

### NixOS / Nix

The project ships a `flake.nix` with all required system dependencies. If you use [direnv](https://direnv.net/):

```sh
cd typing-tutor
direnv allow   # loads the dev shell automatically
```

Or enter the shell manually:

```sh
nix develop
```

### Non-Nix Linux

Install the equivalent packages for your distribution:

```
fontconfig freetype pkg-config openssl
wayland wayland-protocols libxkbcommon
libX11 libXcursor libXrandr libXi libxcb
vulkan-loader vulkan-headers
libGL alsa-lib sqlite
cmake
```

On Debian/Ubuntu:

```sh
sudo apt install libfontconfig-dev libfreetype-dev pkg-config libssl-dev \
  libwayland-dev wayland-protocols libxkbcommon-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev libxcb1-dev \
  libvulkan-dev vulkan-validationlayers \
  libgl-dev libasound2-dev libsqlite3-dev cmake
```

## Building and Running

```sh
cargo build
cargo run
```

Or with Nix:

```sh
nix develop --command cargo run
```

## Running Tests

```sh
cargo test
```

The test suite includes 90 unit tests and 9 integration tests covering the domain logic, storage layer, and end-to-end user flows.

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| F1 | Switch to Lesson mode |
| F2 | Switch to Drill mode |
| F3 | Switch to Free Typing mode |
| F5 | Toggle physical keyboard layout (Standard / Kinesis 360) |

## Lesson Progression

The lesson system introduces Colemak-DH keys progressively across 16 levels, ordered to build muscle memory from the most common keys outward:

| Level | New Keys | Description |
|-------|----------|-------------|
| 0 | n, e | Most common home row keys |
| 1 | i, o | Complete right home row |
| 2 | t, s | Left home common keys |
| 3 | r, a | Left home remaining |
| 4 | g, m | Inner home keys |
| 5 | *(none)* | Consolidation -- practice all home row keys |
| 6 | l, u | Right top row |
| 7 | f, p | Left top row |
| 8 | w, j | Top row |
| 9 | y, b | Top row |
| 10 | q, ; | Remaining top row |
| 11 | h, k | Right bottom row |
| 12 | c, d | Left bottom row |
| 13 | v, x | Bottom row |
| 14 | z | Final alpha key |
| 15 | space | Full sentence practice |

### How advancement works

To advance from one level to the next, you must:

1. **Complete at least 3 sessions** at the current level
2. **Maintain an average accuracy of 95% or higher** across those sessions

This prevents rushing past keys that haven't been properly internalised. The metrics panel shows your current session count (e.g., "Sessions: 2/3 at 95%+ to advance") so you can track your progress.

When you advance, the new level's keys are added to the practice pool alongside all previously unlocked keys. If you restart the app, your level and session progress are preserved in the database.

### Drill mode integration

Drill mode (F2) respects your current lesson level -- it only generates practice text using keys you've already unlocked. The drill generator weights practice toward your weakest keys based on per-key accuracy and speed statistics, which are also persisted across sessions.

## Data Storage

All progress is persisted in a local SQLite database at `~/.local/share/typing-tutor/data.db`. The database stores:

- **Session history** -- every completed session with WPM, accuracy, and per-keystroke events
- **Lesson progress** -- current level, session count, and accuracy tracking
- **Per-key statistics** -- cumulative accuracy and timing data for each character
- **Spaced repetition state** -- SM-2 data for scheduling review of difficult keys

The storage layer is built behind an abstract `Storage` trait, so the backend can be swapped to PostgreSQL, DynamoDB, or MongoDB without changing application code.

## License

This project is for personal use.
