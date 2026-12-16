#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Installing Rust toolchain via rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi

rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  ARCH="$(uname -m)"
  case "$ARCH" in
    x86_64) TRUNK_TARGET="x86_64-unknown-linux-musl" ;;
    aarch64|arm64) TRUNK_TARGET="aarch64-unknown-linux-musl" ;;
    *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;;
  esac
  mkdir -p "$HOME/.cargo/bin"
  echo "Installing prebuilt trunk v0.22.2 for $TRUNK_TARGET..."
  curl -sSfL "https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-${TRUNK_TARGET}.tar.gz" | tar -xz -C "$HOME/.cargo/bin"
fi

trunk build --release
