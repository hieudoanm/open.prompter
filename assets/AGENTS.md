# AGENTS.md — assets

Rules for working in `assets/`.

## Structure

- `branding/svg/*.svg` are canonical sources.
- `branding/png/*.png` are generated outputs — never edit them directly.

## Commands

```bash
./assets/svg-to-png.sh
./assets/sync-assets.sh
```

## Conventions

- The glyph is a monitor with scrolling text lines — a teleprompter at a
  glance — drawn from stroke primitives. Phosphor has no teleprompter glyph;
  if `react-icons/pi` ever ships one, prefer it over the primitive drawing.
- Keep the identity monochrome. Gray is allowed for secondary text only.
- After changing an SVG, regenerate PNGs and run `sync-assets.sh` so the
  landing `public/` assets stay in sync.

## Validation

Regenerated PNGs and synced landing assets are committed alongside SVG changes.
