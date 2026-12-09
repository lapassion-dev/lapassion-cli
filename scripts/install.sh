#!/usr/bin/env bash
set -euo pipefail

REPO="${LAPASSION_CLI_REPO:-lapassion-dev/lapassion-cli}"
INSTALL_DIR="${LAPASSION_INSTALL_DIR:-$HOME/.local/bin}"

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
  x86_64|amd64)   arch_part="x86_64" ;;
  aarch64|arm64)  arch_part="aarch64" ;;
  *)
    printf 'Unsupported architecture: %s\n' "$arch" >&2
    exit 1
    ;;
esac

target="${arch_part}-${os_part}"
url="https://github.com/${REPO}/releases/latest/download/lapassion-${target}.tar.gz"

mkdir -p "$INSTALL_DIR"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

printf 'Downloading lapassion (%s)...\n' "$target"
curl -fsSL "$url" -o "$tmp/lapassion.tar.gz"
tar -xzf "$tmp/lapassion.tar.gz" -C "$tmp"
install -m 0755 "$tmp/lapassion" "$INSTALL_DIR/lapassion"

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
