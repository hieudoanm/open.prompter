# 09 — Testing strategy

## Headless-first

- `tests/script.rs` — parsing and position-math coverage: empty scripts,
  unicode, very long lines, speed edge cases (zero, negative, huge)
- `tests/state.rs` — the playback state machine: transitions, anchors,
  seek-while-playing, pause/resume drift absence

## Invariants under test

- Pause/resume never accumulates drift: position before pause equals position
  at resume
- Monotonicity: while playing, position is non-decreasing in elapsed time

## Gates

`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` — all in CI
before the build matrix runs.
