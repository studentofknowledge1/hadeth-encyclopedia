"""A start of the app whose search index takes seconds to open, for the suite of the search asked meanwhile.

The index opens in about 60 ms with its prepared dictionary (dict.bin), and about 3.5 s more without it (decoded from
dict.bin.zst). A copy of the index made of links to every file but dict.bin opens the slow way; the app is pointed at it
by a script that sets TALIB_INDEX_DIR and runs the app (tauri-driver starts the script as the app's binary).
"""
import os
import shutil
from pathlib import Path

PREPARED = ("dict.bin", "dict.bin.tmp")


def slow_index_start(binary: str, index_dir: str, work_dir: str) -> str:
    """Build the linked index and the starting script in work_dir; return the script's path."""
    work = Path(work_dir)
    shutil.rmtree(work, ignore_errors=True)
    index = work / "index"
    index.mkdir(parents=True)
    for f in Path(index_dir).iterdir():
        if f.is_file() and f.name not in PREPARED:
            os.symlink(f.resolve(), index / f.name)
    script = work / "talib-app"
    script.write_text(f"#!/bin/sh\nexport TALIB_INDEX_DIR='{index}'\nexec '{Path(binary).resolve()}' \"$@\"\n",
                      encoding="utf-8")
    script.chmod(0o755)
    return str(script)


def remove_slow_index_start(work_dir: str) -> None:
    """Remove what slow_index_start built (links only: the index itself is not touched)."""
    shutil.rmtree(work_dir, ignore_errors=True)
