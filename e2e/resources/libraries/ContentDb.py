"""Helpers for the content.db suites: schema dump, pragmas, row counts, checksums."""
import json
import os
import sqlite3
import subprocess
from pathlib import Path


def schema_dump(db: str) -> str:
    """The CREATE statements of the database, sorted by name, one per paragraph."""
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    try:
        rows = con.execute("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY name").fetchall()
    finally:
        con.close()
    return "\n\n".join(r[0] for r in rows) + "\n"


def pragma_report(db: str) -> str:
    """The pragmas the golden file fixes: one `name value` line each."""
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    try:
        lines = [
            f"integrity_check {con.execute('PRAGMA integrity_check').fetchone()[0]}",
            f"foreign_key_check {len(con.execute('PRAGMA foreign_key_check').fetchall())}",
            f"page_size {con.execute('PRAGMA page_size').fetchone()[0]}",
            f"encoding {con.execute('PRAGMA encoding').fetchone()[0]}",
            "schema_version_row " + con.execute("SELECT value FROM _meta WHERE key = 'schema_version'").fetchone()[0],
        ]
    finally:
        con.close()
    return "\n".join(lines) + "\n"


def row_count(db: str, table: str) -> int:
    """Number of rows of a table of content.db."""
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    try:
        return con.execute(f'SELECT count(*) FROM "{table}"').fetchone()[0]
    finally:
        con.close()


def read_json(path: str) -> dict:
    """A JSON file as a dictionary."""
    return json.loads(Path(path).read_text(encoding="utf-8"))



def sha256_of(path: str) -> str:
    """SHA-256 of a file."""
    import hashlib

    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def env_or(name: str, default: str) -> str:
    """An environment variable, or the default."""
    return os.environ.get(name) or default
