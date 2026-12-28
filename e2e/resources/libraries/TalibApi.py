"""Helpers for the suites that read the /v1 API through `talib-cli get` and `talib-cli post` (one request through the
API's router in process), and for reading their JSON."""
import json
import subprocess


def _run(argv: list) -> dict:
    done = subprocess.run([str(a) for a in argv], capture_output=True, text=True, encoding="utf-8", timeout=600,
                          check=False)
    # a failure's {error, message} is the last line of stderr, after what the state said when it opened the files
    out = done.stdout if done.returncode == 0 else (done.stderr.strip().splitlines() or [""])[-1]
    try:
        data = json.loads(out) if out.strip() else None
    except json.JSONDecodeError:
        data = None
    return {"rc": done.returncode, "json": data, "stdout": done.stdout, "stderr": done.stderr}


def run_api(cli: str, db: str, route: str, body: str = "") -> dict:
    """A GET of the route (its path and query) on content.db, or a POST of the JSON body when one is given. Returns
    {'rc', 'json', 'stdout', 'stderr'}: 'json' is the answer, or the API's {error, message} when rc is not 0."""
    method = ["post", "--db", db, route, body] if body else ["get", "--db", db, route]
    return _run([cli, *method])


def compact(value) -> str:
    """The compact JSON the data-driven files use for a row."""
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def md5_of_row(value) -> str:
    """The md5 of the compact JSON of a row."""
    import hashlib
    return hashlib.md5(compact(value).encode("utf-8")).hexdigest()


def answer_matches_golden(value, base: str) -> bool:
    """Whether an answer equals its golden: <base>.json (the whole answer) or <base>.digest (its length and the sha256 of
    its compact JSON, for large answers). scripts/route_goldens.py writes both kinds."""
    import hashlib
    import os
    if os.path.exists(base + ".digest"):
        with open(base + ".digest", encoding="utf-8") as fh:
            digest = json.load(fh)
        length = len(value) if isinstance(value, (list, dict)) else 1
        return digest == {"length": length, "sha256": hashlib.sha256(compact(value).encode("utf-8")).hexdigest()}
    return json_equals_file(value, base + ".json")


TIMES = ("created_at", "imported_at")
OF_THE_WINDOW = ("saved_at", "window")


def without_times(value):
    """A user export without the moments it was written (created_at, imported_at), which differ on every run."""
    if isinstance(value, dict):
        return {k: without_times(v) for k, v in value.items() if k not in TIMES}
    if isinstance(value, list):
        return [without_times(v) for v in value]
    return value


def export_equals_file(value, path: str) -> bool:
    """Whether a user export equals the one stored in a file of an earlier version, the moments of writing left out, and what
    such a file does not have: what the window adds to a backup (null in an export), and what a comment keeps of its text."""
    value = {k: v for k, v in value.items() if k not in OF_THE_WINDOW}
    value["comments"] = [{k: v for k, v in c.items() if k != "text"} for c in value["comments"]]
    with open(path, encoding="utf-8") as fh:
        return without_times(json.load(fh)) == without_times(value)


def json_equals_file(value, path: str) -> bool:
    """Whether a JSON value equals the JSON stored in a file."""
    with open(path, encoding="utf-8") as fh:
        return json.load(fh) == value


def copy_part_of_file(source: str, target: str, size: int) -> None:
    """Writes the first `size` bytes of a file to another."""
    with open(source, "rb") as fh, open(target, "wb") as out:
        out.write(fh.read(size))


def user_request(cli: str, user_db: str, route: str, body: str = "", db: str = "") -> dict:
    """A request on user.db alone (or with content.db when `db` is given): a GET of the route, or a POST of the JSON
    body when one is given. Returns {'rc', 'json', 'stdout', 'stderr'} as run_api."""
    files = ["--user-db", user_db, *(["--db", db] if db else [])]
    method = ["post", *files, route, body] if body else ["get", *files, route]
    return _run([cli, *method])


def export_user_data(cli: str, user_db: str) -> dict:
    """GET /v1/user/export: everything in user.db."""
    return user_request(cli, user_db, "/v1/user/export")
