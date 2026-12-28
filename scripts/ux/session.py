"""Exploratory testing of the real window: starts the app under tauri-driver and drives it with Selenium.

    TALIB_CONTENT_DB=... TALIB_INDEX_DIR=... .venv/bin/python scripts/ux/snap.py "name=#/books" "name2=#/node/6"

Each argument `name=<hash>` shows that screen and saves `<name>.png` in TALIB_UX_OUT (default /tmp/talib-ux); `theme=dark`
switches the theme; W and H set the window size. Read the pictures as images: this is how the screens were reviewed.
Never run it while a Robot UI suite runs (both use port 4444 of tauri-driver).
"""
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from selenium import webdriver
from selenium.webdriver.common.options import ArgOptions

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "e2e/resources/scripts"))
from first_check_made import first_check_made  # noqa: E402

APP = os.environ.get("TALIB_APP", str(ROOT / "target/release/talib-app"))
OUT = Path(os.environ.get("TALIB_UX_OUT", "/tmp/talib-ux"))


def start(width: int = 1280, height: int = 800):
    """The app in a window of the given size: (driver, tauri-driver process)."""
    OUT.mkdir(parents=True, exist_ok=True)
    work = tempfile.mkdtemp()
    # own profile: the web view's stored preferences (digits, theme) must not leak into the user's real ones
    env = dict(
        os.environ,
        TALIB_USER_DB=work + "/user.db",
        XDG_DATA_HOME=work + "/data",
        XDG_CACHE_HOME=work + "/cache",
        XDG_CONFIG_HOME=work + "/config",
    )
    first_check_made(env["XDG_DATA_HOME"])  # no first start: it asks GitHub for a newer version
    proc = subprocess.Popen(
        [os.path.expanduser("~/.cargo/bin/tauri-driver")], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    )
    time.sleep(2)
    options = ArgOptions()
    options.set_capability("tauri:options", {"application": APP})
    driver = webdriver.Remote(command_executor="http://127.0.0.1:4444", options=options)
    driver.set_window_size(width, height)
    time.sleep(2)
    return driver, proc


def shot(driver, name: str) -> str:
    path = str(OUT / f"{name}.png")
    driver.save_screenshot(path)
    return path


def go(driver, path: str, wait: float = 1.5) -> None:
    driver.execute_script("window.location.hash = arguments[0]", path)
    time.sleep(wait)
