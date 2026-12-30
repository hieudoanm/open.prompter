# AGENTS.md — packages/landing

Next.js 16 (App Router) static-export landing page for open.prompter, deployed to
GitHub Pages at `https://hieudoanm.github.io/open.prompter/` (project site —
`basePath: "/open.prompter"`, `assetPrefix` likewise in production).

## Commands

```bash
pnpm install
pnpm run dev      # dev server (basePath applies)
pnpm run build    # static export → out/ (uploaded to Pages by CI)
pnpm run lint
pnpm run typecheck
pnpm run test:coverage  # vitest, 80% thresholds
```

## Structure

- `src/app/layout.tsx` — metadata, fonts, theme init, JSON-LD, and the global
  `Navbar`/`Footer` (all content passed as props).
- `src/app/page.tsx` — marketing content: hero with desktop-controller
  screenshot, features, install terminal, FAQ with structured data, CTA.
- `src/app/{manifest,robots,sitemap}.ts` — metadata routes (force-static).
- `src/components/molecules/` — shared components (`Navbar`, `Hero`, `Features`,
  `CTA`, `Footer`, `SectionHead`, `Terminal`, `ThemeToggle`, `Reveal`). These
  files are byte-identical across `hieudoanm/*/packages/landing` repos — do not
  fork them; pass content via props instead.
- `src/lib/paths.ts` — `BASE` prefix helper; `src/lib/site.ts` — site constants.
- `public/` — favicons, logo, og image plus the GEO text layer (`llms.txt`,
  `llms-full.txt`, `index.md`, `humans.txt`) served under `/open.prompter/` in
  production.

## Conventions

- Keep `output: "export"` in `next.config.ts` — the site must build to static
  HTML in `out/`; no server features or API routes.
- `basePath`/`assetPrefix` are `/open.prompter` in production builds; `next/link`
  and metadata get it automatically, raw `<img src>` paths must include it (see
  the `LOGO` constant in `layout.tsx`).
- Themes are `open-prompter-light`/`open-prompter-dark` via `data-theme` on
  `<html>`; the init script in `layout.tsx` must stay in sync with
  `ThemeToggle`'s storage key (`open-prompter-theme`) and theme names.
- Fonts: Inter via `next/font`; mono stack for terminal/code only.
- Design follows the "AI unslop" rules: no filler badges, monospace only for
  code/commands, real CLI output in demos.
- The landing is marketing-only — no app functionality, no network requests.
- `public/index.md` mirrors the home page for AI crawlers; keep it in sync when
  marketing copy changes.

## Validation

`pnpm run lint` + `pnpm run typecheck` + `pnpm run test:coverage` +
`pnpm run build` (static export must produce `out/`).
