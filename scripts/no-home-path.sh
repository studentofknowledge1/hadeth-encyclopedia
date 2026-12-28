#!/usr/bin/env bash
# Fails when one of the files or folders given has the path of the builder's home folder in it: nothing given to people names it.
#   scripts/no-home-path.sh <file or folder…>
# In a container the home is that of the machine it runs on (TALIB_BUILDER_HOME, scripts/build-all.sh).
set -euo pipefail
home="${TALIB_BUILDER_HOME:-$HOME}"
[ $# -gt 0 ] && [ "${#home}" -gt 1 ] || { echo "no-home-path.sh: no file given, or no home folder" >&2; exit 2; }
for made in "$@"; do [ -e "$made" ] || { echo "no-home-path.sh: $made is missing" >&2; exit 2; }; done
if found="$(grep -rlaF -- "$home" "$@")"; then
  printf 'FAILED: the path of the home folder is in:\n%s\nBuilt before scripts/rustc.sh? cargo clean --release, then build again\n' "$found" >&2
  exit 1
fi
