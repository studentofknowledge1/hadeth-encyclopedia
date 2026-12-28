"""Makes a profile in which the first start's check for updates has been made (app/ui/src/update.ts), so that no test asks
GitHub or gets the dialog of a newer version over its page:

    first_check_made.py <the profile's XDG_DATA_HOME>

It writes the page's own storage as WebKitGTK keeps it, before the app is started for the first time.
"""
import sqlite3
import sys
from pathlib import Path


def first_check_made(data_home: str) -> None:
    folder = Path(data_home) / "org.talib.hadith" / "localstorage"
    folder.mkdir(parents=True, exist_ok=True)
    storage = sqlite3.connect(folder / "tauri_localhost_0.localstorage")
    with storage:
        storage.execute(
            "CREATE TABLE IF NOT EXISTS ItemTable"
            " (key TEXT UNIQUE ON CONFLICT REPLACE, value BLOB NOT NULL ON CONFLICT FAIL)"
        )
        storage.execute("INSERT INTO ItemTable VALUES (?, ?)", ("talib.updateAsked", "1".encode("utf-16-le")))
    storage.close()


if __name__ == "__main__":
    first_check_made(sys.argv[1])
