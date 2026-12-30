# 06 — API specification

No network API. The specification surface is the library crate.

## Library surface

- `script::parse(text) -> Script` — line structure and measurements
- `script::position_at(script, elapsed, speed) -> Pixels` — pure derivation
- `state::Playback` — the state machine: `play`, `pause`, `seek`, `set_speed`
- `theme::Theme` — color/typography presets; mirror transform descriptor

## Rules

- All public functions in `script`/`state` are pure or trivially mutable
  state transitions — no I/O, no clock access (time is passed in)
- Clock access lives only in the view/main shell, injected as `now` values
