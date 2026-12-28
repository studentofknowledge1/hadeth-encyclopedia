#!/usr/bin/env python3
"""Writes the golden answers of the routes suite (e2e/routes/routes-golden-SIT.robot) and the snapshot md5s of the
catalog views DDT, through `talib-cli get` (the /v1 API's router in process) on the current content.db.

    cargo build --release -p talib-cli
    .venv/bin/python scripts/route_goldens.py [--db data/content.db] [--only ROUTE]...

Every row of e2e/resources/data-driven-resources/routes-golden.csv names a route (its path and query) and its golden
file under e2e/resources/files-to-compare/ (without extension). An answer up to 64 kB is written whole
(<golden>.json); a larger one as its length and the sha256 of its compact JSON (<golden>.digest, the same compact form
TalibApi.py hashes).

For catalog-views.csv only the `current_md5` column is written: the md5 of the first row today, for the cases whose
expected answer has no `first_md5`. The `count` and `first_md5` columns are the expected answers, frozen: never
regenerate them.

These goldens are snapshots: a deliberate change of the data or of a route shows as a diff of these files, to be read
before it is committed.
"""
import argparse
import csv
import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
E2E = ROOT / "e2e" / "resources"
CLI = ROOT / "target" / "release" / "talib-cli"
LIMIT = 64 * 1024


def compact(value) -> str:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def get(db: str, route: str) -> object:
    done = subprocess.run([str(CLI), "get", "--db", db, route], capture_output=True, text=True, encoding="utf-8",
                          check=False)
    if done.returncode != 0:
        sys.exit(f"talib-cli get {route} failed: {done.stderr}")
    return json.loads(done.stdout)


def write_golden(db: str, golden: str, route: str) -> None:
    answer = get(db, route)
    base = E2E / "files-to-compare" / golden
    base.parent.mkdir(parents=True, exist_ok=True)
    text = compact(answer)
    for old in (base.with_suffix(".json"), base.with_suffix(".digest")):
        old.unlink(missing_ok=True)
    if len(text.encode("utf-8")) <= LIMIT:
        base.with_suffix(".json").write_text(json.dumps(answer, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    else:
        length = len(answer) if isinstance(answer, (list, dict)) else 1
        digest = {"length": length, "sha256": hashlib.sha256(text.encode("utf-8")).hexdigest()}
        base.with_suffix(".digest").write_text(json.dumps(digest) + "\n", encoding="utf-8")


def write_view_snapshots(db: str) -> None:
    path = E2E / "data-driven-resources" / "catalog-views.csv"
    with path.open(encoding="utf-8", newline="") as fh:
        rows = list(csv.reader(fh))
    col = {name: i for i, name in enumerate(rows[0])}
    for row in rows[1:]:
        view, p1, table = row[col["${view}"]], row[col["${p1}"]], row[col["${table}"]]
        current = ""
        if row[col["${first_md5}"]] == "" and int(row[col["${count}"]]) > 0:
            query = "limit=1" + (f"&p1={p1}" if p1 else "") + (f"&table={table}" if table else "")
            answer = get(db, f"/v1/views/{view}?{query}")
            current = hashlib.md5(compact(answer["rows"][0]).encode("utf-8")).hexdigest()
        row[col["${current_md5}"]] = current
    with path.open("w", encoding="utf-8", newline="") as fh:
        csv.writer(fh, lineterminator="\n").writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--db", default=str(ROOT / "data" / "content.db"))
    parser.add_argument("--only", action="append", default=[], help="a route of routes-golden.csv (repeatable)")
    a = parser.parse_args()
    only = set(a.only)
    with (E2E / "data-driven-resources" / "routes-golden.csv").open(encoding="utf-8", newline="") as fh:
        rows = list(csv.reader(fh))[1:]
    for _, golden, route in rows:
        if not only or route in only:
            write_golden(a.db, golden, route)
    if not only:
        write_view_snapshots(a.db)


if __name__ == "__main__":
    main()
