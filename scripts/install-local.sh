#!/usr/bin/env bash
# Build and install Open Prompter from this checkout.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUNE_DIR="$REPO_ROOT/packages/apps/cross/rune"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
APP_NAME="OpenPrompter"
DESKTOP_BIN="prompter-desktop"
CLI_BIN="prompter"

usage() {
  cat <<'USAGE'
Usage: install-local.sh [--app|--binary|--cli]

  --app     Build and install OpenPrompter.app on macOS (default on macOS)
  --binary  Build the native storefront and install it as `prompter-desktop`
            in INSTALL_DIR (default ~/.local/bin)
  --cli     Build the command line client and install it as `prompter` in
            INSTALL_DIR (default ~/.local/bin)
USAGE
}

MODE=""
for arg in "$@"; do
  case "$arg" in
    --app) MODE="app" ;;
    --binary) MODE="binary" ;;
    --cli) MODE="cli" ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $arg" >&2; usage >&2; exit 2 ;;
  esac
done
if [ -z "$MODE" ]; then
  if [ "$(uname -s)" = "Darwin" ]; then MODE="app"; else MODE="binary"; fi
fi

command -v cargo >/dev/null 2>&1 || {
  echo "cargo not found; install Rust from https://rustup.rs" >&2
  exit 1
}

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) EXE=".exe" ;;
  *) EXE="" ;;
esac

install_binary() {
  (cd "$RUNE_DIR" && cargo build --release --locked)
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$RUNE_DIR/target/release/$DESKTOP_BIN$EXE" "$INSTALL_DIR/$DESKTOP_BIN$EXE" 2>/dev/null \
    || cp "$RUNE_DIR/target/release/$DESKTOP_BIN$EXE" "$INSTALL_DIR/$DESKTOP_BIN$EXE"
  echo "prompter-desktop installed to $INSTALL_DIR/$DESKTOP_BIN$EXE"
}

install_cli() {
  (cd "$REPO_ROOT" && cargo build --release --locked -p prompter-cli)
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$REPO_ROOT/target/release/$CLI_BIN$EXE" "$INSTALL_DIR/$CLI_BIN$EXE" 2>/dev/null \
    || cp "$REPO_ROOT/target/release/$CLI_BIN$EXE" "$INSTALL_DIR/$CLI_BIN$EXE"
  echo "prompter installed to $INSTALL_DIR/$CLI_BIN$EXE"
}

case "$MODE" in
  binary) install_binary ;;
  cli) install_cli ;;
  app)
    (cd "$RUNE_DIR" && ./scripts/package-app.sh)
    APP="$RUNE_DIR/target/dist/$APP_NAME.app"
    if [ ! -d "$APP" ]; then
      echo "expected app bundle at $APP" >&2
      exit 1
    fi
    DEST="/Applications"
    [ -w "$DEST" ] || { DEST="$HOME/Applications"; mkdir -p "$DEST"; }
    rm -rf "$DEST/$APP_NAME.app"
    cp -R "$APP" "$DEST/$APP_NAME.app"
    echo "OpenPrompter installed to $DEST/$APP_NAME.app"
    ;;
esac
