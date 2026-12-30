# scripts

Helper scripts for `open.prompter`. Run from the repository root unless noted otherwise.

## `install-local.sh`

Build the Rune teleprompter from this checkout and install the binary.

## `install.sh`

Download and install the prebuilt artifacts from the latest GitHub Release (`curl | sh`-style installer). `--app` installs the app bundle where available, `--binary` the bare native binary; `INSTALL_DIR` defaults to `~/.local/bin`.

## `release.sh`

Dispatch the CI release workflow for a tag (default `latest`).
