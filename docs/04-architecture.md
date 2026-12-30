# 04 — Architecture

Single standalone Rust crate `packages/apps/cross/rune` with its own
Cargo.lock — no root Rust workspace.

## Module map

- `script.rs` — script model: parsing, line structure, position math
- `state.rs` — playback state machine: stopped/playing/paused, speed,
  position as a function of elapsed time
- `theme.rs` — colors, typography, mirror transform flags
- `view.rs` — Rune rendering of state; no logic
- `main.rs` — window bootstrap

## Core invariant

Scroll position is **derived**: `position = f(elapsed_wallclock, speed)`.
Nothing accumulates per frame. The render loop is a pure reader of state —
this is what makes frame drops harmless and the whole engine headless-testable.

## Dependency direction

`script`/`state`/`theme` are pure libraries; `view` depends on all three;
`main` depends only on `view`. Nothing in the library layer imports Rune.
