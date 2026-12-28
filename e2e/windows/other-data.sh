#!/usr/bin/env bash
# Makes a small set of packed data that is not the app's: the tables of data/content.db with a book alone, and no search
# index. An installer with it is another version with other data (installer-SIT.robot):
#   e2e/windows/other-data.sh <folder> && TALIB_PACKED=<folder> scripts/build-windows.sh 0.7.6
set -euo pipefail
cd "$(dirname "$0")/../.."
out="$(realpath -m "${1:?the folder to make}")"
work="$(mktemp -d)"
trap 'rm -r "$work"' EXIT
mkdir "$work/index"
python3 - "${TALIB_DATA:-data}/content.db" "$work/content.db" <<'P'
import sqlite3
import sys

full, small = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True), sqlite3.connect(sys.argv[2])
for (sql,) in full.execute("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY type DESC"):
    small.execute(sql)
small.execute("INSERT INTO author (id, name) VALUES (1, 'مؤلف')")
small.execute("INSERT INTO book (id, title, author_id) VALUES (1, 'كتاب', 1)")
small.commit()
P
"${TALIB_CLI:-target/release/talib-cli}" pack --db "$work/content.db" --index "$work/index" --out "$out"
