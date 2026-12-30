# 11 — Deployment

## Binaries

- `ci-cross-rune.yaml` builds the five-target matrix (macOS arm/x64, Linux
  x64, Windows x64/arm64) and stages `open-prompter-<triple>` artifacts with
  sha256 checksums
- `ci-release.yaml` recreates the rolling `latest` release with those assets;
  dispatch via `scripts/release.sh`
- Install paths: `scripts/install.sh` for release binaries,
  `scripts/install-local.sh` for local builds

## Landing

- GitHub Pages via `ci-landing.yaml` on master pushes (when the landing
  package lands)

## Secrets

`GITHUB_TOKEN` suffices; no signing keys exist yet — binaries are unsigned.
