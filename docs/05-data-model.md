# 05 — Data model

Everything in memory; persistence limited to session preferences.

## Entities

- **Script** — source text plus parsed structure: lines with byte offsets,
  total pixel height at current typography
- **Playback** — state enum (stopped/playing/paused), speed (pixels per
  second), anchor position + anchor timestamp (the derivation inputs)
- **Settings** — font size, margins, theme name, mirror flags, window mode

## Invariants

- Position derives from anchor + elapsed time; pausing stores a new anchor,
  never an accumulated delta
- Mirror flags affect rendering only — script text is never mutated
- Settings persist under `~/.open.prompter`; schema versioned on write
