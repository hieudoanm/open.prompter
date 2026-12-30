# 08 — Tech stack

## Application

- Rust, edition 2021, pinned exact dependency versions
- Rune native UI (pinned by git revision) + rune-kit
- `rfd` for native file dialogs

## Workspace plumbing

- pnpm + Turborepo for non-Rust packages (landing, when added)
- prettier + eslint; husky + lint-staged + commitlint
- GitHub Actions: `ci-cross-rune` (fmt/clippy/test + five-target build
  matrix), `ci-landing`, `ci-release` rolling latest
