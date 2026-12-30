#!/usr/bin/env bash
# Install Open Prompter from the latest GitHub release, falling back to source.
set -euo pipefail

REPO="hieudoanm/open.prompter"
command -v curl >/dev/null 2>&1 || { echo "curl is required" >&2; exit 1; }
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
APP_NAME="OpenPrompter"

usage() {
  cat <<'USAGE'
Usage: install.sh [--app|--binary|--cli]

Install Open Prompter from the latest release. On macOS --app (the default)
installs the OpenPrompter.app bundle DMG. --binary installs the native
storefront as `prompter-desktop`; --cli builds the `prompter` command line
client from source (no prebuilt CLI artifact is published yet). Linux and
Windows use --binary by default. INSTALL_DIR defaults to ~/.local/bin.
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

os_name() { uname -s; }
is_windows() { case "$(os_name)" in MINGW*|MSYS*|CYGWIN*) return 0;; *) return 1;; esac }

target_triple() {
  local machine os
  machine="$(uname -m)"
  os="$(os_name)"
  case "$machine" in
    arm64|aarch64) machine="aarch64" ;;
    x86_64|amd64) machine="x86_64" ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
  if is_windows; then
    echo "${machine}-pc-windows-msvc"
  elif [ "$os" = "Darwin" ]; then
    echo "${machine}-apple-darwin"
  elif [ "$os" = "Linux" ]; then
    echo "${machine}-unknown-linux-gnu"
  else
    echo "unsupported operating system: $os" >&2
    exit 1
  fi
}

download() { # $1 asset, $2 output
  curl -fsSL --connect-timeout 15 --retry 3 \
    -o "$2" "https://github.com/${REPO}/releases/latest/download/$1" \
    2>/dev/null && [ -s "$2" ]
}

install_downloaded_binary() {
  local triple asset exe tmp
  triple="$(target_triple)"
  exe=""
  if is_windows; then exe=".exe"; fi
  asset="open-prompter-${triple}${exe}"
  tmp="$(mktemp -d)"
  if download "$asset" "$tmp/prompter-desktop$exe"; then
    chmod +x "$tmp/prompter-desktop$exe" 2>/dev/null || true
    mkdir -p "$INSTALL_DIR"
    install -m 0755 "$tmp/prompter-desktop$exe" "$INSTALL_DIR/prompter-desktop$exe" 2>/dev/null \
      || cp "$tmp/prompter-desktop$exe" "$INSTALL_DIR/prompter-desktop$exe"
    rm -rf "$tmp"
    echo "prompter-desktop installed to $INSTALL_DIR/prompter-desktop$exe"
    return 0
  fi
  rm -rf "$tmp"
  return 1
}

install_from_source() {
  command -v git >/dev/null 2>&1 || {
    echo "No release artifact was available and git is not installed." >&2
    exit 1
  }
  command -v cargo >/dev/null 2>&1 || {
    echo "No release artifact was available and cargo is not installed." >&2
    echo "Install Rust from https://rustup.rs and retry." >&2
    exit 1
  }
  local tmp mode
  mode="$MODE"
  if [ "$mode" != "cli" ] && [ "$mode" != "binary" ]; then
    mode="binary"
  fi
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  git clone --depth 1 "https://github.com/${REPO}.git" "$tmp/open.prompter"
  "$tmp/open.prompter/scripts/install-local.sh" "--$mode"
}

if [ -z "$MODE" ]; then
  if [ "$(os_name)" = "Darwin" ]; then MODE="app"; else MODE="binary"; fi
fi

if [ "$MODE" = "cli" ]; then
  install_from_source
  exit 0
fi

if [ "$MODE" = "binary" ]; then
  install_downloaded_binary || install_from_source
  exit 0
fi

if [ "$(os_name)" != "Darwin" ]; then
  install_downloaded_binary || install_from_source
  exit 0
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
APPLE_TRIPLE="$(target_triple)"
DMG_ASSET="open-prompter-${APPLE_TRIPLE}.dmg"
DMG="$TMP/$DMG_ASSET"
if download "$DMG_ASSET" "$DMG" \
    && hdiutil attach "$DMG" -mountpoint "$TMP/mnt" -nobrowse -quiet; then
  SRC="$TMP/mnt/$APP_NAME.app"
  if [ -d "$SRC" ]; then
    DEST="/Applications"
    [ -w "$DEST" ] || { DEST="$HOME/Applications"; mkdir -p "$DEST"; }
    rm -rf "$DEST/$APP_NAME.app"
    cp -R "$SRC" "$DEST/$APP_NAME.app"
    hdiutil detach "$TMP/mnt" -quiet 2>/dev/null || true
    echo "OpenPrompter installed to $DEST/$APP_NAME.app"
    exit 0
  fi
  hdiutil detach "$TMP/mnt" -quiet 2>/dev/null || true
fi

echo "No prebuilt app artifact available; falling back to source build." >&2
install_from_source
