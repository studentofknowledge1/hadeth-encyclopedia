"""Whether every text of the screen shown fits the box it is drawn in: the detector of resources/scripts/fits.js, run in
the app's window in each font of the text, at the smallest, the normal and the largest size of the interface, in a small
window and in a wide one."""
import re
from pathlib import Path

from robot.api import logger
from robot.libraries.BuiltIn import BuiltIn
from selenium.webdriver.common.actions.action_builder import ActionBuilder

DETECTOR = Path(__file__).resolve().parent.parent / "scripts" / "fits.js"
FONTS = ("Noto Naskh", "Amiri", "Kitab", "Nazli")
SCALES = (80, 100, 150)
WINDOWS = ((1024, 600), (1920, 1080))

# What the detector finds and is meant to be so: the kind, the place, the reason.
DELIBERATE = (
    ("sideways", r"^tabs \|", "the tabs past the bar's width scroll, by its two arrows"),
    ("sideways", r"^chain-tree-viewport \|", "the chain tree is a sheet wider than the window, moved by hand"),
    ("sideways", r"^subjects-columns \|", "the levels of the topics past the page's width scroll, by the arrow at each side"),
    ("sideways", r"^subjects-path \| div > div\.path\S* > nav\.line\.cut\S*$",
     "the way to a deep topic scrolls, its end in view and its start faded"),
    ("out", r"^takhreej-tree \| li\.stem > div\.balls\S* > span\.(joint|line)\S*$",
     "the line to a ball starts under the ball before it, in the column of that one"),
)

LOOK = """
const done = arguments[arguments.length - 1];
const [font, scale, again] = arguments;
const root = document.documentElement.style;
if (font) root.setProperty('--arabic', `"${font}"`); else root.removeProperty('--arabic');
root.setProperty('--ui-scale', String(scale / 100));
// an open list or explanation is placed again, and a card closes, as when the window changes its size
if (again) window.dispatchEvent(new Event("resize"));
const frame = () => new Promise((next) => requestAnimationFrame(() => setTimeout(next, 0)));
(async () => {
  await frame();
  await document.fonts.ready;
  await frame();
  await frame();
  done(font === null ? [] : window.talibFits());
})().catch((e) => done(String(e)));
"""


def _driver():
    return BuiltIn().get_library_instance("SeleniumLibrary").driver


def _kept(fault: dict) -> bool:
    return not any(fault["kind"] == kind and re.search(place, fault["where"]) for kind, place, _ in DELIBERATE)


def faults_of_the_screen(font: str = FONTS[0], scale: int = 100, again: bool = False) -> list[dict]:
    """What does not fit on the screen as it is shown now, in one font and at one size of the interface; `again`: what is
    open is placed again first (a card closes)."""
    driver = _driver()
    if not driver.execute_script("return !!window.talibFits"):
        driver.execute_script(DETECTOR.read_text(encoding="utf-8"))
    found = driver.execute_async_script(LOOK, font, scale, again)
    if isinstance(found, str):
        raise AssertionError(f"the detector failed: {found}")
    return [f for f in found if _kept(f)]


def put_the_pointer_away() -> None:
    """The pointer in the window's corner, on nothing that opens a card."""
    actions = ActionBuilder(_driver())
    actions.pointer_action.move_to_location(1, 1)
    actions.perform()


def everything_should_fit(windows: tuple = WINDOWS) -> None:
    """Fails with what does not fit on the screen shown, in any font, size of the interface and window; the screen is
    left as it was (the default font, the normal size, the window's size of before)."""
    driver = _driver()
    before = driver.get_window_size()
    worst: dict[tuple, dict] = {}
    try:
        for width, height in windows:
            driver.set_window_size(width, height)
            for font in FONTS:
                for scale in SCALES:
                    for f in faults_of_the_screen(font, scale, again=True):
                        key = (f["kind"], f["where"], f["more"])
                        old = worst.get(key)
                        if old is None or f["by"] > old["by"]:
                            worst[key] = dict(f, seen=f"{width}x{height}, {font}, {scale}%", times=(old or {}).get("times", 0) + 1)
                        else:
                            old["times"] += 1
    finally:
        driver.set_window_size(before["width"], before["height"])
        driver.execute_async_script(LOOK, None, 100, True)
    if worst:
        lines = [f"{f['kind']} {f['more']} by {f['by']} px at {f['where']}: «{f['text']}» ({f['seen']}; {f['times']} of "
                 f"{len(windows) * len(FONTS) * len(SCALES)} looks)" for f in worst.values()]
        logger.info("\n".join(lines))
        raise AssertionError(f"{len(lines)} texts do not fit:\n" + "\n".join(lines[:12]))
