# AGENTS.md — open.prompter

OpenPrompter is a native cross-platform teleprompter built with Rune. The
application crate is standalone (`packages/apps/cross/rune`) with its own
Cargo.lock — there is no root Rust workspace.

## Commands

```bash
cd packages/apps/cross/rune
cargo build --locked
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
cargo run            # launches the window — needs a display
```

## Conventions

- `script.rs` owns script parsing and scroll position math; `state.rs` owns
  playback state machines. Both must stay exercisable from `tests/` without
  opening a window — UI code in `view.rs`/`main.rs` only renders state.
- Rune is pinned by git revision; do not float it.
- Rust dependency versions are pinned exactly (`=x.y.z`).
- Scroll position is a pure function of elapsed time and speed — never advance
  it per-frame by increments; wall-clock drift is a bug.
- Mirror flip is a rendering transform only — never mutate the script text.
- User state belongs under `~/.open.prompter`.

## Validation

- `cargo test` green in `packages/apps/cross/rune` (CI runs fmt + clippy
  `-D warnings` + tests, then the five-target release matrix)
- `pnpm install` + lint-staged/prettier for non-Rust files
