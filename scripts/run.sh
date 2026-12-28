#!/usr/bin/env bash
# Starts the app scripts/build.sh --app built, on the packed data of target/packed. The first start prepares the data in the
# app's data folder (a minute or two, with a progress bar); later starts are instant.
#   scripts/run.sh         # the release app
#   scripts/run.sh --dev   # the development app instead: built on the fly, the window reloads as the UI's code changes
set -euo pipefail
cd "$(dirname "$0")/.."

export TALIB_PACKED="${TALIB_PACKED:-$PWD/target/packed}"
if [ ! -f "$TALIB_PACKED/manifest.json" ]; then
  echo "no packed data in $TALIB_PACKED: run scripts/build.sh --app first" >&2
  exit 1
fi

case "${1:-}" in
  "")
    app=target/release/talib-app
    [ -x "$app" ] || { echo "no app in $app: run scripts/build.sh --app first" >&2; exit 1; }
    exec "$app"
    ;;
  --dev)
    [ -x app/ui/node_modules/.bin/tauri ] || { echo "the npm packages are missing: run scripts/build.sh --app first" >&2; exit 1; }
    cd app && exec ui/node_modules/.bin/tauri dev
    ;;
  *) echo "usage: scripts/run.sh [--dev]" >&2; exit 2 ;;
esac
