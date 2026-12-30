# OpenPrompter

Native cross-platform teleprompter built with Rust, Rune, and rune-kit.

## Features

- Plain-text/Markdown script editing with open/save support
- Smooth viewport-paced scrolling playback
- Speed, type size and text inset controls
- Horizontal/vertical mirroring for beam-splitter rigs
- High-contrast centered reading guide
- Floating-pill view mode: a capsule floating near the top of the display with
  a compact script preview, playback transport and speed controls
- Light/dark/system application theme
- Keyboard shortcuts: `⌘O` open, `⌘S` save, `⌘N` new, `⌘P` play/pause,
  `⌘R` reset (`Ctrl` equivalents off macOS); `Esc` leaves floating-pill mode

## Run

```sh
cargo run
cargo run -- path/to/script.txt
```

## Validate

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```
