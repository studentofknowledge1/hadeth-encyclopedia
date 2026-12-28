#!/usr/bin/env bash
# Prints the text of a version's release: .github/release-notes.md with the version's section of CHANGELOG.md in it, between
# the marks <!-- changes --> and <!-- /changes -->, where the program finds what it shows to one who looks for updates
# (app/ui/src/update.ts). Fails when CHANGELOG.md says nothing of the version.
#   scripts/release-notes.sh <version>
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:?the version}"
changes="$(awk -v head="## $version" '
  /^## / || $0 == "</div>" { inside = ($0 == head); next }
  inside' CHANGELOG.md)"
if [ -z "${changes//[[:space:]]/}" ]; then
  echo "CHANGELOG.md has nothing under \"## $version\"" >&2
  exit 1
fi
notes=.github/release-notes.md
[ "$(grep -cxF -e '<!-- changes -->' -e '<!-- /changes -->' "$notes")" = 2 ] || { echo "$notes lost its marks" >&2; exit 1; }
# an empty line on each side of the list, or GitHub draws it as one paragraph
sed '/^<!-- changes -->$/q' "$notes"
printf '\n%s\n\n' "${changes#$'\n'}"
sed -n '/^<!-- \/changes -->$/,$p' "$notes"
