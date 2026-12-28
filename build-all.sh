#!/usr/bin/env bash
set -euo pipefail

# Build CLIVN release binaries for all supported targets from macOS.
#
# macOS targets use the native clang linker via plain `cargo build`.
# Linux & Windows targets need a cross-linker, so they use `cargo zigbuild`.
#
# Prereqs:
#   rustup targets:
#     aarch64-apple-darwin x86_64-apple-darwin
#     aarch64-unknown-linux-gnu x86_64-unknown-linux-gnu
#     x86_64-pc-windows-gnu aarch64-pc-windows-gnullvm
#   cargo-zigbuild  (cargo install cargo-zigbuild)
#   zig             (brew install zig)

cd "$(dirname "$0")"

# Ensure cargo-installed binaries (cargo-zigbuild, etc.) are on PATH
export PATH="$HOME/.cargo/bin:$PATH"

CARGO="${CARGO:-cargo}"

MACOS_TARGETS=(
  aarch64-apple-darwin
  x86_64-apple-darwin
)

CROSS_TARGETS=(
  aarch64-unknown-linux-gnu
  x86_64-unknown-linux-gnu
  x86_64-pc-windows-gnu
  aarch64-pc-windows-gnullvm
)

echo "==> Building macOS targets (native linker)"
for t in "${MACOS_TARGETS[@]}"; do
  echo "---- $t ----"
  "$CARGO" build --release --target "$t"
done

echo "==> Building cross-platform targets (zig linker)"
if ! command -v zig >/dev/null 2>&1; then
  echo "error: 'zig' not found on PATH. Install it (e.g. brew install zig) or skip cross targets."
  exit 1
fi
if ! command -v cargo-zigbuild >/dev/null 2>&1; then
  echo "error: 'cargo-zigbuild' not found. Install it: cargo install cargo-zigbuild"
  exit 1
fi

for t in "${CROSS_TARGETS[@]}"; do
  echo "---- $t ----"
  cargo zigbuild --release --target "$t"
done

echo
echo "==> All builds finished."
echo "Binaries:"
find target -maxdepth 3 -name 'CLIVN*' -type f | sort
