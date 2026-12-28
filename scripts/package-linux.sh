#!/usr/bin/env bash
# Builds the app and its packages for Linux, with the packed data inside: .deb, .rpm and
# AppImage, into the folder given. scripts/build.sh runs it in the container of packaging/linux: built on this machine they
# would start only on systems as new as it is.
#   scripts/package-linux.sh <out-dir>
set -euo pipefail
cd "$(dirname "$0")/.."
out="$(realpath "${1:?the folder to write to}")"
scripts/build.sh --app
release="$(realpath "${CARGO_TARGET_DIR:-target}")/release"

# the newest glibc the app cannot do without (a weak need is one it does without)
needs="$(readelf -V "$release/talib-app" | sed -n 's/.*Name: GLIBC_\([0-9.]*\)  Flags: none.*/\1/p' | sort -V | tail -1)"
if [ "$(printf '%s\n2.35\n' "$needs" | sort -V | tail -1)" != 2.35 ]; then
  echo "the app needs glibc $needs: Ubuntu 22.04 and Debian 12 are older" >&2
  exit 1
fi

# Tauri's tools for the AppImage are AppImages themselves, and a container has no FUSE to mount them with
export APPIMAGE_EXTRACT_AND_RUN=1
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
failed=''
# bundle <kind> <file>: one package, given as soon as it is whole; a failure or 10 minutes without an end leaves the others.
# The .rpm is not compressed (tauri.bundle.json): Tauri's library takes a time for it that grows with the square of the largest
# file's size (zstd: 40 MB in one file 58 s, in 40 files 19 s; ours has 450 MB), and the data is compressed already.
bundle() {
  local began=$SECONDS
  echo "== $1"
  if (cd app && timeout --kill-after=10 600 ui/node_modules/.bin/tauri bundle --config src-tauri/tauri.bundle.json --bundles "$1") \
     && cp "$release/bundle/$1/$2" "$out/$2.part" && mv "$out/$2.part" "$out/$2"; then
    echo "== $1: done in $((SECONDS - began)) s"
  else
    failed+=" $1"
    echo "== $1: FAILED after $((SECONDS - began)) s"
  fi
}
bundle deb "talib_${version}_amd64.deb"
bundle rpm "talib-$version-1.x86_64.rpm"
bundle appimage "talib_${version}_amd64.AppImage"
[ -z "$failed" ] || { echo "not built:$failed" >&2; exit 1; }
