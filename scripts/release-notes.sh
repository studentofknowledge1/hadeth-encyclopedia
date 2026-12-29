#!/usr/bin/env bash
# Prints the text of a version's release: what changed in it, its section of CHANGELOG.md, and nothing else. The marks around it,
# which GitHub does not show, are where the program finds what it shows to one who looks for updates (app/ui/src/update.ts).
# Fails when CHANGELOG.md says nothing of the version.
# The lines that name macOS are printed only with --macos: a release may be without its package (release.yml).
#   scripts/release-notes.sh <version> [--macos]
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:?the version}"
macos="${2:-}"
changes="$(awk -v head="## $version" '
  /^## / || $0 == "</div>" { inside = ($0 == head); next }
  inside' CHANGELOG.md)"
if [ -z "${changes//[[:space:]]/}" ]; then
  echo "CHANGELOG.md has nothing under \"## $version\"" >&2
  exit 1
fi
[ "$macos" = --macos ] || changes="$(grep -v macOS <<< "$changes")"
# an empty line on each side of the list, or GitHub draws it as one paragraph
printf '<div dir="rtl">\n\n<!-- changes -->\n\n%s\n\n<!-- /changes -->\n\n</div>\n' "${changes#$'\n'}"
