# 01 — Requirements

## Functional

- Load `.txt` and `.md` scripts from disk; preserve paragraph structure
- Play/pause scrolling at adjustable speed (lines or pixels per second)
- Jump to an arbitrary position in the script; elapsed/remaining display
- Horizontal mirror flip for beam-splitter glass; vertical flip for
  ceiling mounts
- Font size, margins and theme adjustable without stopping playback

## Non-functional

- Constant-rate scroll: position is a pure function of elapsed wall-clock
  time — frame drops must not slow the scroll
- Startup to scrolling in under two seconds on any supported platform
- Single binary per platform, no runtime dependencies

## Constraints

- All logic must be testable headless — no window required for tests
