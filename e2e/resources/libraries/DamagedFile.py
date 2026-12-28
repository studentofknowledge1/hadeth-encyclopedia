"""Damage a file in place, as a disk error would: bytes overwritten, the size kept.

For the suite of built data damaged after its build: the app must find it (its sums at start, or SQLite's error on a
read) and build it again.
"""
import os


def overwrite_middle_of_file(path: str, count: int = 4096) -> int:
    """Overwrite `count` bytes in the middle of the file with 0xA5; return the offset written at."""
    at = os.path.getsize(path) // 2
    _overwrite(path, at, b"\xa5" * int(count))
    return at


def overwrite_header_of_file(path: str) -> None:
    """Overwrite the first 100 bytes (an SQLite file's header) with 0xFF: the next read finds no database there."""
    _overwrite(path, 0, b"\xff" * 100)


def _overwrite(path: str, at: int, data: bytes) -> None:
    size = os.path.getsize(path)
    with open(path, "r+b") as f:
        f.seek(at)
        f.write(data)
        f.flush()
        os.fsync(f.fileno())
    assert os.path.getsize(path) == size, f"{path}: the size changed"
