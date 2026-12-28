#!/usr/bin/env bash
# Tries the package for macOS, on a Mac where the program has no data yet: what is in the .dmg, then two starts of the app.
#   scripts/test-macos.sh <file.dmg> <out-dir>     # the app's logs and pictures of the screen go to the folder
# The first start prepares the data, which its page asks for: when it is done, the page has run and reached the program, and the
# files had their sums (crates/talib-core/src/data.rs). The second, with the loopback server on, checks the files again and
# answers a search. The app must be running at the end of each.
# It is by hand as an app is: from a copy outside the .dmg. The data it made is left. bash 3.2 and the BSD tools.
set -euo pipefail
cd "$(dirname "$0")/.."
dmg="${1:?the .dmg}"
mkdir -p "${2:?the folder for the logs}"
out="$(cd "$2" && pwd)"
data="$HOME/Library/Application Support/org.talib.hadith"
[ ! -e "$data" ] || { echo "the program has data here already: $data" >&2; exit 2; }
work="$(mktemp -d)"
app="$work/talib.app"
inside="$app/Contents/Resources"
pid=''
mounted=''

fail() { echo "FAILED: $*" >&2; exit 1; }

end() {
  [ -z "$pid" ] || kill "$pid" 2> /dev/null || true
  [ -z "$mounted" ] || hdiutil detach "$work/dmg" -force || true
  # the report the system writes of a crash
  cp "$HOME/Library/Logs/DiagnosticReports"/talib* "$out/" 2> /dev/null || true
}
trap end EXIT

echo "== what is in it"
mkdir "$work/dmg"
hdiutil attach -nobrowse -readonly -mountpoint "$work/dmg" "$dmg"
mounted=1
ls -la "$work/dmg"
ditto "$work/dmg/talib.app" "$app"
hdiutil detach "$work/dmg"
mounted=''
program="$app/Contents/MacOS/talib-app"
lipo -info "$program"
lipo "$program" -verify_arch arm64 x86_64 || fail "it is not for both architectures"
codesign --verify --deep --strict --verbose=2 "$app" || fail "its signature does not hold"
codesign --display --verbose=2 "$app"
diff -rq target/packed "$inside/data" || fail "its packed data is not that of target/packed"
cmp LICENSE "$inside/licenses/GPL-3.0.txt" || fail "the licence is not in it"
for text in app/ui/src/fonts/*-*.txt; do
  cmp "$text" "$inside/licenses/${text##*/}" || fail "the licence ${text##*/} is not in it"
done

# picture <name>: the whole screen; none is no failure
picture() { screencapture -x "$out/$1.png" || echo "no picture of the screen"; }

# start <name>: the app, its output in a log
start() {
  "$program" > "$out/$1.log" 2>&1 &
  pid=$!
  echo "== the $1 start"
}

# running: it has not ended by itself
running() {
  kill -0 "$pid" 2> /dev/null && return
  local code=0
  wait "$pid" || code=$?
  pid=''
  fail "the app ended by itself (code $code)"
}

# until_done <seconds> <command…>: asks the command again until it succeeds, while the app runs
until_done() {
  local limit=$((SECONDS + $1)); shift
  while ! "$@"; do
    running
    [ $SECONDS -lt $limit ] || { picture late; fail "not in time: $*"; }
    sleep 2
  done
}

stop() {
  running
  kill "$pid"
  wait "$pid" 2> /dev/null || true
  pid=''
  if grep -n panicked "$out"/*.log; then fail "it panicked"; fi
}

built() { cmp -s "$inside/data/manifest.json" "$data/content/built.json"; }
port=28462
ask() { curl --fail --silent --max-time 60 "http://127.0.0.1:$port$1" "${@:2}"; }
# ready: the search index is open, and the files of the data have been found whole
ready() { ask /v1/status > "$out/status.json" && grep -q '"search":true' "$out/status.json" && grep -q '"state":"ok"' "$out/status.json"; }

start first
sleep 10
picture preparing
until_done 1200 built
echo "the data is prepared, in $SECONDS s"
sleep 10
picture first
stop
ls -la "$data" "$data/content"

sqlite3 "$data/user.db" "INSERT OR REPLACE INTO setting (key, value) VALUES ('loopback.enabled', 'true'), ('loopback.port', '$port')"
start second
until_done 300 ready
cat "$out/status.json"; echo
ask /v1/search -H 'Content-Type: application/json' -d '{"mode":"stem","combine":"all","text":"النية","limit":1}' > "$out/search.json" \
  || fail "the search does not answer"
grep -q '"node_id":' "$out/search.json" || fail "the search finds nothing"
picture second
stop
echo "== whole: the app starts, prepares its data and searches"
