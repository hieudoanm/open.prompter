# @open.prompter/landing

Next.js 16 static-export landing site for
[open.prompter](https://github.com/hieudoanm/open.prompter) — the teleprompter
hieudoanm's projects, deployed to GitHub Pages at
`https://hieudoanm.github.io/open.prompter/`.

## Commands

```bash
pnpm dev              # dev server on :3000
pnpm build            # static export → out/
pnpm typecheck
pnpm lint
pnpm test:coverage    # vitest, 80% thresholds enforced
pnpm e2e:screenshots  # recapture screenshots/ from the built export
```

## Routes

- `/` — landing site home: hero with install terminal, features, FAQ,
  FAQ, CTA
- `/downloads/` — the five platform binaries with sha256 checksums and
  install one-liners, release and repository links

See [AGENTS.md](AGENTS.md) for structure and conventions.
