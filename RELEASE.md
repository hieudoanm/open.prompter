# Release process

open.prompter ships two kinds of artifacts: the native teleprompter binaries
built by the Rune desktop app, and the landing site deployed to GitHub Pages.

## Binary releases

Binary releases are rolling: the `latest` tag always points at the most recent
successful build of `master`.

```bash
scripts/release.sh            # dispatch ci-release.yaml for the default branch
scripts/release.sh latest     # same, explicit
```

`ci-release.yaml` collects the per-platform artifacts produced by
`ci-cross-rune.yaml` and attaches them to the `latest` release:

| Platform            | Asset                                       |
| ------------------- | ------------------------------------------- |
| macOS Apple Silicon | `open-prompter-aarch64-apple-darwin`        |
| macOS Intel         | `open-prompter-x86_64-apple-darwin`         |
| Linux x86_64        | `open-prompter-x86_64-unknown-linux-gnu`    |
| Windows x86_64      | `open-prompter-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `open-prompter-aarch64-pc-windows-msvc.exe` |

Each asset carries a `<asset>.sha256` checksum file. Verify after downloading:

```bash
shasum -a 256 -c open-prompter-<triple>.sha256
```

## Landing site

Every push to `master` that touches the landing package runs `ci-landing.yaml`
(format/lint/typecheck/test/build) and deploys the static export to GitHub
Pages. There is no versioned landing release — the deployed site always
reflects `master`.
