# packages/apps/cross/rune — OpenPrompter

Native Rust/Rune teleprompter. Package `open-prompter-rune`; binary
`open-prompter`. Standalone crate with its own lockfile, matching sibling
`packages/apps/cross/rune` apps.

## Commands

```sh
cargo run
cargo run -- path/to/script.txt
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
```

## Conventions

- Rune and rune-kit stay pinned to the same reviewed git revision; update both
  together deliberately.
- `src/script.rs` owns pure script statistics and formatting helpers.
- `src/state.rs` owns document, playback, file, window-mode and presentation
  state; keep it independent of view construction.
- `src/input.rs` owns keyboard shortcuts shared by the studio and floating-pill
  windows.
- `src/view.rs` builds the Rune trees; `src/theme.rs` owns visual tokens.
- Keep the 14pt spacer at the top of the view — it clears the macOS traffic
  lights, as in the sibling Rune apps.
- Tests live in `tests/` only — no inline `#[cfg(test)]` modules in `src/`.
- The app is local-only: no accounts, telemetry or network service.

## Validation

`cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, and
`cargo test` must pass.

Debug binaries include Rune's headless tooling. For a playback smoke test,
replay a JSON script containing
`[{"t": 0.2, "type": "key", "name": "p", "cmd": true}]` with
`./target/debug/open-prompter --script SCRIPT.json --tree TREE.json --at 1.2 --size 1200x800 --scale 1`;
the `prompt-text` y position should move upward and the run should print no
performance warnings.

For a floating-pill smoke test, replay a script that taps `floating-pill-mode`
in the `main` window, switches to `window` `floating-pill`, taps
`pill-play-toggle`, then taps `studio-mode`. Capture the `main` tree afterward:
`prompt-text` should have moved upward, proving playback continued while the
studio window was hidden and remained synchronized when it returned.
