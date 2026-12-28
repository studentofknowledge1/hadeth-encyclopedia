#!/usr/bin/env bash
# Builds the package for macOS, on a Mac: one .dmg for Apple Silicon and Intel, with the packed data inside, into the folder given.
# It needs Rust (rustup), Node.js and Xcode's command line tools, and what the packages share: scripts/build.sh --only shared.
# Only what a Mac has is used: bash 3.2 and the BSD tools.
#   scripts/build-macos.sh <out-dir>
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = Darwin ] || { echo "the package for macOS is built on a Mac (.github/workflows/release.yml)" >&2; exit 1; }
mkdir -p "${1:?the folder to write to}"
out="$(cd "$1" && pwd)"
if [ ! -f target/packed/manifest.json ] || [ ! -f app/ui/dist/index.html ]; then
  echo "what the packages share is missing: scripts/build.sh --only shared" >&2
  exit 1
fi
[ -x app/ui/node_modules/.bin/tauri ] || (cd app/ui && npm ci)
# the first call of rustc installs the version of rust-toolchain.toml
rustc --version
rustup target add aarch64-apple-darwin x86_64-apple-darwin
# as scripts/build.sh does it
TALIB_BUILD="r$(git rev-list --count HEAD).g$(git rev-parse --short HEAD)"
export TALIB_BUILD

# without the licence file, which Tauri makes a page to agree to before the .dmg opens; its text is in the app all the same
(cd app && ui/node_modules/.bin/tauri build --target universal-apple-darwin --bundles dmg --config src-tauri/tauri.bundle.json \
  --config '{"build":{"beforeBuildCommand":""},"bundle":{"licenseFile":null}}')
release="${CARGO_TARGET_DIR:-target}/universal-apple-darwin/release"
# the home folder of GitHub's machine names nobody
[ -n "${CI:-}" ] || scripts/no-home-path.sh "$release/talib-app" app/ui/dist
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
name="talib_${version}_universal.dmg"
cp "$release/bundle/dmg/$name" "$out/$name"
(cd "$out" && du -h "$name" && shasum -a 256 "$name")
