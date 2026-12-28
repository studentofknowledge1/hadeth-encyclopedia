"""Helpers for the search suites: the search route (POST /v1/search) through `talib-cli post`."""
import json
import subprocess

# the most hits one page of the route holds
PAGE = 1000


def _page(cli: str, db: str, index: str, query: dict, timeout: float) -> tuple:
    done = subprocess.run([cli, "post", "--db", db, "--index", index, "--timing", "/v1/search", json.dumps(query)],
                          capture_output=True, text=True, encoding="utf-8", timeout=timeout, check=False)
    if done.returncode != 0:
        raise AssertionError(f"talib-cli post /v1/search {json.dumps(query, ensure_ascii=False)}: {done.stderr}")
    ms = next(float(line.split()[1]) for line in done.stderr.splitlines() if line.startswith("ms "))
    return json.loads(done.stdout), ms


def search_route(cli: str, db: str, index: str, mode: str, text: str, combine: str = "any", misspell: bool = False,
           limit: int = 5, timeout: float = 600, book: int = 0) -> dict:
    """{'count', 'ids', 'books', 'search_ms'}: the total, the ids and books of the first `limit` hits (every hit when
    `limit` is larger than a page: the pages are asked one after another), and the router's time for the first page
    (the search itself, the index already open). `book`: in that book only (a service book read in its texts)."""
    query = {"mode": mode, "combine": combine, "misspell": bool(misspell), "text": text,
             "limit": max(1, min(limit, PAGE))}
    if book:
        query["book_ids"] = [book]
    first, ms = _page(cli, db, index, query, timeout)
    hits = first["hits"]
    while len(hits) < min(limit, first["total"]):
        page, _ = _page(cli, db, index, {**query, "offset": len(hits)}, timeout)
        if not page["hits"]:
            break
        hits.extend(page["hits"])
    hits = hits[:limit]
    return {"count": first["total"], "ids": [h["node_id"] for h in hits], "books": [h["book_id"] for h in hits],
            "search_ms": ms}


def search_count(cli: str, db: str, index: str, query: dict, timeout: float = 600) -> int:
    """The total of any search of the route, given as its JSON body."""
    return _page(cli, db, index, {**query, "limit": 1}, timeout)[0]["total"]
