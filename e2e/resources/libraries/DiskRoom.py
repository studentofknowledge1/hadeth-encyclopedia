"""The disk's free space as the app is told it in the tests (TALIB_FREE_FILE, set by run-ui.sh), and a room as the app
writes it."""
import math
import os
from pathlib import Path


def let_the_disk_have(free: int) -> None:
    """The app takes this for the free bytes of the disk, at each build it begins."""
    Path(os.environ["TALIB_FREE_FILE"]).write_text(str(int(free)), encoding="ascii")


def room_as_written(bytes_: int, up: bool) -> str:
    """Gigabytes to a tenth, less than one in megabytes, in the Arabic digits; up for what is needed, down for what there
    is."""
    whole = math.ceil if up else math.floor
    mb = whole(int(bytes_) / (1 << 20))
    if mb < 1024:
        number, unit = str(mb), "ميغابايت"
    else:
        number, unit = f"{whole(int(bytes_) * 10 / (1 << 30)) / 10:g}", "جيغابايت"
    return f"{number.translate(str.maketrans('0123456789.', '٠١٢٣٤٥٦٧٨٩٫'))} {unit}"
