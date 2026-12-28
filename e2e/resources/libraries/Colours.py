"""Whether every text of the screen shown is legible on the ground it is really drawn on: resources/scripts/contrast.js reads
the colours in the app's window, and what is under 4.5:1 (a text) or 3:1 (a sign, the edge of a field) is told."""
from pathlib import Path

from robot.api import logger
from robot.libraries.BuiltIn import BuiltIn

READER = Path(__file__).resolve().parent.parent / "scripts" / "contrast.js"
# faint on purpose: the place, the reason
DELIBERATE = (("span.pager-sep", "the line between two parts of the pager's words, drawn as a border is"),)
LEAST = {"text": 4.5, "sign": 3.0, "edge": 3.0}


def _driver():
    return BuiltIn().get_library_instance("SeleniumLibrary").driver


def _run(function: str):
    driver = _driver()
    if not driver.execute_script("return !!window.talibContrast"):
        driver.execute_script(READER.read_text(encoding="utf-8"))
    return driver.execute_script(f"return window.{function}()")


def contrasts_of_the_screen() -> list[dict]:
    """The texts, signs and edges on the screen, each kind of place once, the faintest first."""
    return _run("talibContrast")


def everything_should_be_legible() -> float:
    """Fails with the texts under 4.5:1, the signs and the fields' edges under 3:1; returns the least contrast of a text."""
    found = [f for f in contrasts_of_the_screen() if not any(f["place"].endswith(place) for place, _ in DELIBERATE)]
    texts = [f for f in found if f["what"] == "text"]
    if not texts:
        raise AssertionError("no text on the screen")
    faint = [f for f in found if f["by"] < LEAST[f["what"]] - 0.005]
    for kind, least in LEAST.items():
        of_kind = [f for f in found if f["what"] == kind]
        if of_kind:
            f = of_kind[0]
            logger.info(f"faintest {kind} (at least {least}): {f['by']:.2f} {f['colour']} on {f['ground']} at {f['place']}")
    if faint:
        raise AssertionError(f"{len(faint)} too faint:\n" + "\n".join(
            f"{f['what']} {f['by']:.2f}:1, {f['colour']} on {f['ground']} at {f['place']} «{f['text']}»" for f in faint[:20]))
    return round(texts[0]["by"], 2)


def draw_as_printed() -> None:
    """The page drawn as it is printed, until it is loaded again."""
    _run("talibAsPrinted")
