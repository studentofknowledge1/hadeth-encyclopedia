"""Timing and memory for the performance suites: the resident memory of the app (the app process and its web
view processes) and the time until a condition holds in the browser."""

import math
import time

import psutil


def _tree(root: psutil.Process) -> list[psutil.Process]:
    return [root, *root.children(recursive=True)]


def app_processes(name: str = "talib-app") -> list[psutil.Process]:
    """The app's processes: those named `name` and all their descendants."""
    found: dict[int, psutil.Process] = {}
    for p in psutil.process_iter(["name"]):
        if (p.info["name"] or "").startswith(name):
            for q in _tree(p):
                found[q.pid] = q
    return list(found.values())


def percentile(values: list[float], p: float) -> float:
    """The p-quantile (0..1) of the values, nearest rank."""
    s = sorted(float(v) for v in values)
    rank = max(1, min(len(s), math.ceil(len(s) * p)))
    return s[rank - 1]


def now_ms() -> float:
    return time.perf_counter() * 1000.0


def app_memory_breakdown(name: str = "talib-app") -> str:
    """One line per app process: name, resident, unique (USS) and proportional (PSS) memory in MB."""
    lines = []
    for p in app_processes(name):
        try:
            m = p.memory_full_info()
            lines.append(
                f"{p.name()}[{p.pid}] rss {m.rss / 1e6:.0f} uss {m.uss / 1e6:.0f} pss {getattr(m, 'pss', 0) / 1e6:.0f}"
            )
        except psutil.NoSuchProcess:
            pass
    return "; ".join(lines)


def app_pss_mb(name: str = "talib-app") -> float:
    """Proportional memory of all app processes (shared pages divided among their users), in MB."""
    total = 0
    for p in app_processes(name):
        try:
            total += getattr(p.memory_full_info(), "pss", p.memory_info().rss)
        except psutil.NoSuchProcess:
            pass
    return total / 1e6


def app_only_pss_mb(name: str = "talib-app") -> float:
    """Proportional memory of the app process itself (not its web view processes), in MB."""
    total = 0
    for p in psutil.process_iter(["name"]):
        if (p.info["name"] or "").startswith(name):
            try:
                total += getattr(p.memory_full_info(), "pss", p.memory_info().rss)
            except psutil.NoSuchProcess:
                pass
    return total / 1e6
