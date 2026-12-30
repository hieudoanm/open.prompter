# open.prompter

**A native cross-platform teleprompter** — load a plain-text or Markdown
script, press play, and the text scrolls at a steady, adjustable pace. One
small binary for macOS, Linux and Windows, built with Rune.

## Features

- **Drift-free scrolling** — scroll position is derived from wall-clock time,
  never accumulated per frame; dropped frames cannot slow or jitter the scroll
- **Mirror modes** — horizontal flip for beam-splitter glass, vertical flip
  for ceiling mounts; the script file is never modified
- **Keyboard-first control** — space to play/pause, arrows for speed and seek
- **Readable type** — large light-on-black text; font size, margins and
  high-contrast themes adjustable mid-scroll
- **No accounts, no cloud** — scripts are local files; zero network calls

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | bash
```

Binaries for macOS (Apple Silicon, Intel), Linux (x86_64) and Windows
(x64, ARM64) are attached to the
[latest release](https://github.com/hieudoanm/open.prompter/releases/latest),
each with a sha256 checksum.

## Source

https://github.com/hieudoanm/open.prompter — MIT licensed.
