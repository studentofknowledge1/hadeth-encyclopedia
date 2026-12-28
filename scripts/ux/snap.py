"""Screenshots of screens: see session.py."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(__file__))
from session import go, shot, start  # noqa: E402


def main() -> None:
    driver, proc = start(int(os.environ.get("W", "1280")), int(os.environ.get("H", "800")))
    try:
        time.sleep(6)  # the search index opens in the background
        for arg in sys.argv[1:]:
            if arg.startswith("theme="):
                driver.execute_script("document.documentElement.dataset.theme = arguments[0]", arg[6:])
                continue
            name, _, path = arg.partition("=")
            go(driver, path, 2.5)
            shot(driver, name)
    finally:
        driver.quit()
        proc.terminate()


if __name__ == "__main__":
    main()
