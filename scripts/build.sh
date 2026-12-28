#!/usr/bin/env bash
# Builds everything that is given to people, in containers (docker), so that nothing is installed here for them and they run on
# systems older than this one (scripts/build-all.sh):
#   talib-hadith-bin-<version>-1-x86_64.pkg.tar.zst              Arch Linux: the .deb repacked
#   talib_<version>_amd64.deb                                    Debian, Ubuntu
#   talib-<version>-1.x86_64.rpm                                 Fedora
#   talib_<version>_amd64.AppImage                               any other Linux, without installing
#   talib_<version>_x64-setup.exe                                Windows
#   talib_<version>_SHA256SUMS
# The one for macOS, talib_<version>_universal.dmg, needs a Mac: --only macos, there or on GitHub.
#   scripts/build.sh [--keep] [out-dir]   # into ~/Projects, or the folder given. When all are made and checked, what the
#                                # builds left is deleted (scripts/clean.sh); --keep leaves it
#   scripts/build.sh --only <shared|linux|windows|arch|macos> <out-dir>   # one step, for .github/workflows/release.yml, where
#                                # each runs on a machine of its own: what the packages share, or one system's packages
#   scripts/build.sh --app       # the app alone, on this machine and without docker: to work on it, for the tests and
#                                # for scripts/run.sh (target/release/talib-app)
# --app installs the window's npm packages when they are missing or out of date, packs the data of data/ into
# target/packed when it is missing or older than data/, then builds talib-app and talib-cli (which the Robot tests call for
# the API's answers: built together, the tests never compare the window with an older API). The containers do the same.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = --only ]; then
  [ $# = 3 ] || { echo "usage: scripts/build.sh --only <shared|linux|windows|arch|macos> <out-dir>" >&2; exit 2; }
  [ "$2" != macos ] || exec scripts/build-macos.sh "$3"
  exec scripts/build-all.sh "$3" --only "$2"
fi
# --shared: what every package shares, made once: the npm packages, the window (app/ui/dist) and the packed data
if [ "${1:-}" != --app ] && [ "${1:-}" != --shared ]; then
  out='' keep=()
  for word in "$@"; do
    case "$word" in
      --keep) keep=(--keep) ;;
      -*) echo "usage: scripts/build.sh [--keep] [out-dir] | --app | --shared | --only <step> <out-dir>" >&2; exit 2 ;;
      *) out="$word" ;;
    esac
  done
  exec scripts/build-all.sh "${out:-$HOME/Projects}" "${keep[@]}"
fi

manifest=target/packed/manifest.json
data=1
if [ ! -f data/content.db ] || [ ! -d data/index ]; then
  data=''
fi
# without data/, the packed data made elsewhere is enough (release.yml)
if [ -z "$data" ] && ! grep -qs '"built"' "$manifest"; then
  echo "data/content.db and data/index/ are missing: they are not in git, data/SOURCE.md says where they come from" >&2
  exit 1
fi

# npm writes node_modules/.package-lock.json at each install: older than package-lock.json means not installed since
if [ ! -f app/ui/node_modules/.package-lock.json ] || [ app/ui/package-lock.json -nt app/ui/node_modules/.package-lock.json ]; then
  echo "== npm install"
  (cd app/ui && npm install)
fi

# dict.bin is made from the index (talib-cli prepare) and never packed: it does not make the pack old; a manifest
# of an earlier pack, without the built data's sums ("built"), does
if [ -n "$data" ] && { [ ! -f "$manifest" ] || [ data/content.db -nt "$manifest" ] || ! grep -q '"built"' "$manifest" \
   || [ -n "$(find data/index -newer "$manifest" ! -name dict.bin -print -quit)" ]; }; then
  echo "== packing data/ into target/packed (a few minutes)"
  cargo run --release -p talib-cli -- pack --db data/content.db --index data/index --out target/packed
fi

if [ "${1:-}" = --shared ]; then
  echo "== building the window"
  (cd app/ui && npm run build)
  scripts/no-home-path.sh app/ui/dist
  exit
fi

# the build, said by GET /v1/status (Settings): the git tree's commits and commit, after the version
# (0.7.3.r812.g9ff8cd7); none outside a git tree
TALIB_BUILD="$(git rev-list --count HEAD 2>/dev/null | sed 's/^/r/').g$(git rev-parse --short HEAD 2>/dev/null)" || true
case "$TALIB_BUILD" in r*.g?*) export TALIB_BUILD ;; *) unset TALIB_BUILD ;; esac

echo "== building talib-cli"
cargo build --release -p talib-cli

echo "== building the app"
# TALIB_UI_BUILT: app/ui/dist is made already, and builds side by side do not write it at once (scripts/build-all.sh)
ui=()
[ -z "${TALIB_UI_BUILT:-}" ] || ui=(--config '{"build":{"beforeBuildCommand":""}}')
(cd app && ui/node_modules/.bin/tauri build --no-bundle "${ui[@]}")
built="${CARGO_TARGET_DIR:-target}/release"
scripts/no-home-path.sh "$built/talib-app" "$built/talib-cli" app/ui/dist
echo "built: start it with scripts/run.sh"
