# 12 — Operations

## Routine

- Rolling release: master is the release line; `latest` tag recreated per
  dispatch
- Rune upgrades: bump the pinned revision deliberately, read the upstream
  changelog, expect view-layer breakage

## Failure modes

- Scroll jitter or drift is a correctness bug, not polish — the derivation
  invariant (docs/04) must hold; regression-test before any render-loop change
- Unsigned binaries trigger OS warnings on first run; document the
  right-click-open / SmartScreen steps in release notes

## User data

Settings live under `~/.open.prompter`; schema changes require migration that
never discards user preferences.
