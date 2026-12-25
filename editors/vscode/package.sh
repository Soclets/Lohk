#!/bin/sh
# Builds the Lohk extension's installable packages, one .vsix for each kind of computer, with Lohk's language server
# and `lohk` command built for it, on 3 cores (Building rule 13), in its bin/ folder:
#   sh package.sh                 this Mac's own
#   sh package.sh darwin-x64      Intel Macs (Rust target x86_64-apple-darwin)
#   sh package.sh win32-x64       Windows (x86_64-pc-windows-gnu, linked with mingw-w64)
#   sh package.sh linux-x64       Linux (x86_64-unknown-linux-musl, linked with zig, needing nothing from the system)
#   sh package.sh all             every one of them
set -e
cd "$(dirname "$0")"
here=$(pwd)
npm ci --no-audit --no-fund
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER="$here/zig-linux-cc.sh"
# zig gives a Linux program its start-up code, so Rust leaves its own out.
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-C link-self-contained=no"

package() {
  vsce_target=$1
  case "$vsce_target" in
    darwin-arm64) rust_target=aarch64-apple-darwin; exe="" ;;
    darwin-x64) rust_target=x86_64-apple-darwin; exe="" ;;
    win32-x64) rust_target=x86_64-pc-windows-gnu; exe=".exe" ;;
    linux-x64) rust_target=x86_64-unknown-linux-musl; exe="" ;;
    *) echo "package.sh: no package for $vsce_target" >&2; exit 2 ;;
  esac
  (cd ../.. && cargo build -q -j 3 --release --target "$rust_target" -p lohk-language-server -p lohk-command)
  rm -rf bin
  mkdir -p bin
  cp "../../target/$rust_target/release/lohk-language-server$exe" "../../target/$rust_target/release/lohk$exe" bin/
  npx vsce package --target "$vsce_target" --out "lohk-$vsce_target.vsix"
}

case "${1:-}" in
  all)
    for target in darwin-arm64 darwin-x64 win32-x64 linux-x64; do
      package "$target"
    done
    ;;
  "")
    case "$(uname -m)" in
      arm64) package darwin-arm64 ;;
      *) package darwin-x64 ;;
    esac
    ;;
  *) package "$1" ;;
esac
