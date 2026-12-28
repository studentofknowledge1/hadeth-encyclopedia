#!/usr/bin/env bash
# Runs the UI suites (e2e/*/ui) against the release app: starts tauri-driver with the databases and an empty user.db,
# runs Robot Framework on the given folders (default: all but the first start and the performance suite), stops the
# driver.
#   e2e/run-ui.sh [robot arguments...]
# Needs: npm run build in app/ui, cargo build --release -p talib-app --features custom-protocol, a display,
# tauri-driver on PATH (or in ~/.cargo/bin), TALIB_CONTENT_DB and TALIB_INDEX_DIR (or the defaults below).
# With TALIB_PACKED set (the output of talib-cli pack), the app gets only the packed data and an empty folder to build
# it in, as at an installed copy's first start: TALIB_PACKED=<dir> e2e/run-ui.sh
# first-start/ui/first-start-ui.robot, and damaged-data-ui.robot, room-ui.robot and first-check-ui.robot each in a run of
# its own (they leave built data behind)
# Several runs at once: each with a display and a port of its own, TALIB_UI_PORT=4454 e2e/run-ui.sh search/ui (it takes
# that port and the next); a suite that fails so is run again alone before it is believed
set -euo pipefail
cd "$(dirname "$0")"
work="$(mktemp -d)"
if [ -n "${TALIB_PACKED:-}" ]; then
  unset TALIB_CONTENT_DB TALIB_INDEX_DIR
  export TALIB_CONTENT_DIR="$work/content"
  # the disk's free space, where a suite writes a number into it (room-ui.robot); no such file: the disk's own
  export TALIB_FREE_FILE="$work/free"
else
  export TALIB_CONTENT_DB="${TALIB_CONTENT_DB:-$PWD/../data/content.db}"
  export TALIB_INDEX_DIR="${TALIB_INDEX_DIR:-$PWD/../data/index}"
fi
export TALIB_USER_DB="$work/user.db"
# the web view keeps its preferences (digits, theme) in the user's profile: tests get their own
export XDG_DATA_HOME="$work/data" XDG_CACHE_HOME="$work/cache" XDG_CONFIG_HOME="$work/config"
# a first start asks GitHub once for a newer version: in this profile it has (first-start/ui/first-check-ui.robot forgets it)
python3 resources/scripts/first_check_made.py "$XDG_DATA_HOME"
# the system's browser: a link the app opens in it is written down instead ($TALIB_OPENED, an address a line)
mkdir "$work/bin"
export TALIB_OPENED="$work/opened"
printf '#!/bin/sh\necho "$1" >> "$TALIB_OPENED"\n' > "$work/bin/xdg-open"
chmod +x "$work/bin/xdg-open"
export PATH="$work/bin:$PATH"
# where a file the app saves goes, instead of the place asked for in the system's dialog, which no test can drive
mkdir "$work/saved"
export TALIB_SAVE_DIR="$work/saved"
driver_bin="$(command -v tauri-driver || echo "$HOME/.cargo/bin/tauri-driver")"
port="${TALIB_UI_PORT:-4444}"
"$driver_bin" --port "$port" --native-port "$((port + 1))" > "$work/driver.log" 2>&1 &
driver=$!
trap 'kill $driver 2>/dev/null || true; rm -rf "$work"' EXIT
# wait for the driver to listen (at most 30 s); stop if it died
for _ in $(seq 150); do
  kill -0 "$driver" 2>/dev/null || { echo "tauri-driver stopped:"; cat "$work/driver.log"; exit 1; }
  (exec 3<>/dev/tcp/127.0.0.1/$port) 2>/dev/null && break
  sleep 0.2
done
args=("$@")
[ ${#args[@]} -eq 0 ] && args=(smoke/ui shell/ui books/ui hadith/ui narrators/ui takhreej/ui services/ui search/ui reference/ui scholars/ui compare/ui user-data/ui)
../.venv/bin/robot -v DRIVER_URL:"http://127.0.0.1:$port" --outputdir "${ROBOT_OUT:-results/ui}" "${args[@]}"
