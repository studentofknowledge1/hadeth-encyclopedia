#!/usr/bin/env bash
# Makes the archive of the data that is attached to the release `data-1` (data/SOURCE.md): talib-data-1.tar.zst, the files
# data/SOURCE.md lists and no other, once their sums are right. The same files give the same bytes, with the same versions of
# tar and zstd: the order, the dates, the owners and the modes in it are fixed, and say nothing of the machine.
#   scripts/data-archive.sh <out-dir>
set -euo pipefail
cd "$(dirname "$0")/.."
out="$(realpath "${1:?the folder to write to}")"
root="$PWD"
case "$out/" in "$root"/*) echo "the archive goes outside the repo, not in $out" >&2; exit 2 ;; esac
archive="$out/talib-data-1.tar.zst"

sha256sum --check --quiet data/SOURCE.md 2> /dev/null || { echo "data/ is not as data/SOURCE.md says" >&2; exit 1; }
sed -n 's/^ *[0-9a-f]\{64\}  \(data\/.*\)$/\1/p' data/SOURCE.md \
  | LC_ALL=C sort \
  | tar --create --format=ustar --files-from=- --mtime='2026-01-01 00:00:00 UTC' --owner=0 --group=0 --numeric-owner --mode=u=rw,go=r \
  | zstd -19 --long=27 --threads=0 --force --quiet -o "$archive.part"
mv "$archive.part" "$archive"
# a file on a release has to be under 2 GiB
[ "$(stat --format=%s "$archive")" -lt 2147483648 ] || { echo "$archive is too large for a release" >&2; exit 1; }
du -h "$archive"
sha256sum "$archive"
