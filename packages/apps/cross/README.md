# packages/apps/cross — OpenPrompter desktop client

The cross-platform native teleprompter. One client, one small binary per
platform — macOS, Linux and Windows built from the same crate.

## Clients

| Path             | App                                                                                                        | Status |
| ---------------- | ---------------------------------------------------------------------------------------------------------- | ------ |
| [`rune/`](rune/) | OpenPrompter — native Rust/[Rune](https://github.com/anomalyco/rune) teleprompter (`open-prompter` binary) | active |

## Why a standalone crate

The client is its own Cargo project outside any root workspace: the Rune
framework is pinned by git revision and compiles a full UI stack — CI keeps
that cost isolated to the `ci-cross-rune` workflow. The crate carries its own
`Cargo.lock` and pins every dependency exactly.

## Layout

- `rune/src/script.rs` — pure script statistics and formatting helpers
- `rune/src/state.rs` — document, playback, file and presentation state,
  independent of view construction
- `rune/src/theme.rs` — visual tokens
- `rune/src/view.rs` — the Rune tree; renders state, owns no logic
- `rune/src/main.rs` — window bootstrap; accepts an optional script path
- `rune/tests/` — headless integration tests of the library surface

## Commands

```sh
cd rune
cargo run                     # open the prompter window
cargo run -- path/to/script.txt
cargo test                    # headless — no window required
```

Per-crate conventions live in [`rune/AGENTS.md`](rune/AGENTS.md).
