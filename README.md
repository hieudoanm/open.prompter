# open.prompter

A native cross-platform **teleprompter** built with [Rune](https://github.com/anomalyco/rune) —
one small binary for macOS, Linux and Windows.

Load a script (plain text or Markdown), hit play, and the text scrolls at a
steady, adjustable pace — with mirror-flip for beam-splitter rigs, font-size
and speed control live during playback, and a frameless always-on-top window
option for camera mounting.

## Features

- **Script loading** — open `.txt`/`.md` files or paste directly; line and
  paragraph structure preserved
- **Playback** — play/pause, adjustable scroll speed, jump-to-position,
  elapsed/remaining time
- **Mirror modes** — horizontal flip for teleprompter glass, vertical flip
  for ceiling-mount setups
- **Presentation control** — font size, margins, colors and themes adjustable
  without stopping the scroll

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | bash
```

Or download a binary from the
[latest release](https://github.com/hieudoanm/open.prompter/releases/latest).

## Develop

```bash
cd packages/apps/cross/rune
cargo build         # dev build
cargo test          # state/script logic tests — no window required
cargo run           # open the prompter window
```

## Documentation

The full product/engineering series lives in [`docs/`](docs/README.md).
