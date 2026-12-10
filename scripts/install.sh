#!/usr/bin/env bash
set -euo pipefail

REPO="${LAPASSION_CLI_REPO:-lapassion-dev/lapassion-cli}"
INSTALL_DIR="${LAPASSION_INSTALL_DIR:-$HOME/.local/bin}"
FORCE_RELEASE="${LAPASSION_FROM_RELEASE:-0}"
FORCE_SOURCE=0

for arg in "$@"; do
  case "$arg" in
    --release) FORCE_RELEASE=1 ;;
    --source)  FORCE_SOURCE=1 ;;
    -h|--help)
      printf 'Usage: install.sh [--source | --release]\n'
      printf '  Inside a cloned lapassion-cli repo: builds and installs from source.\n'
      printf '  Piped via curl (no local repo):     downloads latest GitHub Release.\n'
      exit 0
      ;;
  esac
done

find_source_dir() {
  local src="${BASH_SOURCE[0]:-}"
  if [ -n "$src" ] && [ -f "$src" ]; then
    local dir
    dir="$(cd "$(dirname "$src")/.." 2>/dev/null && pwd || true)"
    if [ -n "$dir" ] && [ -f "$dir/Cargo.toml" ] && grep -q 'name = "lapassion-cli"' "$dir/Cargo.toml" 2>/dev/null; then
      printf '%s\n' "$dir"
      return 0
    fi
  fi
  if [ -f "./Cargo.toml" ] && grep -q 'name = "lapassion-cli"' "./Cargo.toml" 2>/dev/null; then
    pwd
    return 0
  fi
  return 1
}

SOURCE_DIR=""
if [ "$FORCE_RELEASE" != "1" ]; then
  SOURCE_DIR="$(find_source_dir || true)"
fi

mkdir -p "$INSTALL_DIR"

if [ -n "$SOURCE_DIR" ] || [ "$FORCE_SOURCE" = "1" ]; then
  if [ -z "$SOURCE_DIR" ]; then
    printf 'Error: --source requested, but lapassion-cli Cargo.toml was not found.\n' >&2
    exit 1
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    if [ -x "$HOME/.cargo/bin/cargo" ]; then
      export PATH="$HOME/.cargo/bin:$PATH"
    else
      printf 'Error: cargo not found. Install Rust (https://rustup.rs) or run with --release.\n' >&2
      exit 1
    fi
  fi

  printf 'Building lapassion from source (%s)...\n' "$SOURCE_DIR"
  (
    cd "$SOURCE_DIR"
    # shellcheck disable=SC2086
    cargo build --release --locked ${LAPASSION_CARGO_FLAGS:-}
  )
  install -m 0755 "$SOURCE_DIR/target/release/lapassion" "$INSTALL_DIR/lapassion"
else
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Linux)  os_part="unknown-linux-gnu" ;;
    Darwin) os_part="apple-darwin" ;;
    *)
      printf 'Unsupported OS: %s (download Windows zip from GitHub Releases)\n' "$os" >&2
      exit 1
      ;;
  esac

  case "$arch" in
    x86_64|amd64)  arch_part="x86_64" ;;
    aarch64|arm64) arch_part="aarch64" ;;
    *)
      printf 'Unsupported architecture: %s\n' "$arch" >&2
      exit 1
      ;;
  esac

  target="${arch_part}-${os_part}"
  url="https://github.com/${REPO}/releases/latest/download/lapassion-${target}.tar.gz"

  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT

  printf 'Downloading lapassion (%s)...\n' "$target"
  curl -fsSL "$url" -o "$tmp/lapassion.tar.gz"
  tar -xzf "$tmp/lapassion.tar.gz" -C "$tmp"
  install -m 0755 "$tmp/lapassion" "$INSTALL_DIR/lapassion"
fi

printf 'Installed %s/lapassion\n' "$INSTALL_DIR"
case "${SHELL:-}" in
  */zsh)  "$INSTALL_DIR/lapassion" completions zsh --install >/dev/null 2>&1 || true ;;
  */bash) "$INSTALL_DIR/lapassion" completions bash --install >/dev/null 2>&1 || true ;;
  */fish) "$INSTALL_DIR/lapassion" completions fish --install >/dev/null 2>&1 || true ;;
esac

case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) printf 'Add %s to your PATH to run `lapassion`.\n' "$INSTALL_DIR" ;;
esac

resolved="$(command -v lapassion 2>/dev/null || true)"
if [ -n "$resolved" ] && [ "$resolved" != "$INSTALL_DIR/lapassion" ]; then
  printf 'Note: `lapassion` currently resolves to %s (shadows %s/lapassion).\n' "$resolved" "$INSTALL_DIR"
fi
