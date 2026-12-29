#!/usr/bin/env bash
# Puts the data in data/, as data/SOURCE.md tells to do by hand: fetches the archive of the release `data-1`, checks its sum,
# unpacks it and checks the sums of the files. The archive is not kept.
#   scripts/get-data.sh             # about 600 MB to fetch
#   scripts/get-data.sh <archive>   # one fetched before
set -euo pipefail
cd "$(dirname "$0")/.."
name=talib-data-1.tar.zst
# a Mac may have only shasum, and its tar unpacks this archive by the program zstd
check() { if command -v sha256sum > /dev/null; then sha256sum --check "$@"; else shasum -a 256 --check "$@"; fi; }
archive="${1:-}"
if [ -z "$archive" ]; then
  work="$(mktemp -d)"
  trap 'rm -r "$work"' EXIT
  archive="$work/$name"
  curl --fail --location --retry 5 --silent --show-error --output "$archive" \
    "https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/data-1/$name"
fi
sum="$(sed -n "s/^.*'\([0-9a-f]\{64\}\)  $name'.*\$/\1/p" data/SOURCE.md)"
echo "$sum  $archive" | check -
tar --zstd -xf "$archive"
check data/SOURCE.md
