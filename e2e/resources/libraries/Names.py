"""Whether every narrator's or scholar's name on the screen shown has his hover card, and every link to a text the card of
its reference: resources/scripts/names.js finds them in the app's window, one of each kind of place is rested on with the
pointer and entered with the keyboard, and a name that is not known to the app's card at all is told."""
import re
import time
from pathlib import Path

from robot.api import logger
from robot.libraries.BuiltIn import BuiltIn
from selenium.common.exceptions import MoveTargetOutOfBoundsException, NoSuchElementException, StaleElementReferenceException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.actions.action_builder import ActionBuilder
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys

FINDER = Path(__file__).resolve().parent.parent / "scripts" / "names.js"
CARDS = {"name": ("narrator-card", "data-narrator"), "text": ("reference-card", "data-node")}

# The places without a card, meant to be so: what it is (a name in the open, a name or a text that is a link), the place,
# the reason.
DELIBERATE = (
    ("bare", r"^(narrator-name|narrator-panel|narrator-fields|narrator-[a-z-]+-what|tab-N-\w+) \|",
     "the narrator whose whole entry is on the screen: his card would say what is beside it"),
    ("bare", r"^narrator-(form-text|person-aka) \|", "a form of his name, or what else he is called, beside his name"),
    ("bare", r"^chain-tree-card \|", "the card itself, opened by a click on his name in the tree"),
    ("bare", r"^narrator-biography \| div\.text", "a book's own words, in which the data marks no man there"),
    ("bare", r"^(books-recent|viewer-|reference-items|reference-tree|subjects-|search-topic|takhreej-|nodes-|statistics-)",
     "a book's title, a chapter or an entry of an index that reads as a name"),
    ("text", r"^(viewer-search-hit|viewer-crumbs|viewer-under|viewer-screen|viewer-[\w-]+) \|",
     "a place in the book being read: it opens in the same page, beside its contents"),
    ("text", r"^books-recent", "a place the person himself has read: its opening words are under the pointer (title)"),
)


def _driver():
    return BuiltIn().get_library_instance("SeleniumLibrary").driver


def _deliberate(what: str, place: str) -> bool:
    return any(what == kind and re.search(where, place) for kind, where, _ in DELIBERATE)


def _card(what: str, element_id: int, wait: float) -> bool:
    """Whether the card of this narrator, or text, is open within `wait` seconds."""
    robot_id, attribute = CARDS[what]
    end = time.monotonic() + wait
    while time.monotonic() < end:
        found = _driver().find_elements(By.CSS_SELECTOR, f'[data-robotframework-id="{robot_id}"][{attribute}="{element_id}"]')
        if found:
            return True
        time.sleep(0.05)
    return False


def _no_card(wait: float = 3) -> None:
    end = time.monotonic() + wait
    selector = ", ".join(f'[data-robotframework-id="{robot_id}"]' for robot_id, _ in CARDS.values())
    while time.monotonic() < end and _driver().find_elements(By.CSS_SELECTOR, selector):
        time.sleep(0.05)


def _away() -> None:
    """The pointer in the window's corner. By two steps: a click of the driver moves the pointer without telling its
    actions, and one to where they think it is would be none."""
    for x in (5, 1):
        actions = ActionBuilder(_driver())
        actions.pointer_action.move_to_location(x, 1)
        actions.perform()
    _no_card()


def _rest(probe: str) -> None:
    driver = _driver()
    element = driver.find_element(By.CSS_SELECTOR, f'[data-probe="{probe}"]')
    driver.execute_script("arguments[0].scrollIntoView({block: 'center'})", element)
    time.sleep(0.1)
    ActionChains(driver).move_to_element(element).perform()


def _entered(probe: str, what: str, element_id: int) -> bool:
    """Whether the card opens when the keyboard comes to the name."""
    driver = _driver()
    # the row clicked to come here has the keyboard already
    driver.execute_script("document.activeElement?.blur()")
    ActionChains(driver).send_keys(Keys.SHIFT).perform()
    script = "document.querySelector(`[data-probe=\"${arguments[0]}\"]`)?."
    driver.execute_script(script + "focus()", probe)
    opened = _card(what, element_id, 2)
    driver.execute_script(script + "blur()", probe)
    _no_card()
    return opened


def _tried(kind: dict, told: str) -> list[str]:
    """The faults of one name: no card for the pointer, none for the keyboard."""
    faults = []
    _rest(kind["probe"])
    if not _card(kind["what"], kind["id"], 3):
        faults.append(f"no card for the pointer on {told}")
    _away()
    if kind["link"] and not _entered(kind["probe"], kind["what"], kind["id"]):
        faults.append(f"no card for the keyboard on {told}")
    return faults


class Names:
    """The places looked at are kept for a suite: a kind of place seen on one screen is not tried on the next."""

    ROBOT_LIBRARY_SCOPE = "SUITE"

    def __init__(self) -> None:
        self.tried: set[tuple[str, str]] = set()

    def every_name_should_have_its_card(self) -> None:
        """Fails with the kinds of places on the screen shown whose names, or whose links to a text, have no card."""
        driver = _driver()
        if not driver.execute_script("return !!window.talibNames"):
            driver.execute_script(FINDER.read_text(encoding="utf-8"))
            known = driver.execute_async_script(
                "const done = arguments[arguments.length - 1]; window.talibNamesRead().then(done, (e) => done(String(e)))")
            if not isinstance(known, int) or known < 20000:
                raise AssertionError(f"the names were not read: {known}")
        _away()
        found = driver.execute_script("return window.talibNames()")
        faults = [f"a name without a card at {b['place']}: «{b['text']}»" for b in found["bare"] if not _deliberate("bare", b["place"])]
        for kind in found["kinds"]:
            key = (kind["what"], kind["place"])
            if key in self.tried or _deliberate(*key):
                continue
            self.tried.add(key)
            logger.info(f"{kind['what']} {kind['place']}: «{kind['text']}» ({kind['id']})")
            told = f"the {kind['what']} at {kind['place']}: «{kind['text']}»"
            try:
                faults += _tried(kind, told)
            except (StaleElementReferenceException, NoSuchElementException, MoveTargetOutOfBoundsException) as error:
                # the list was drawn again as it was tried (its grades read): once more, on what stands there now
                logger.info(f"drawn again: {type(error).__name__}")
                time.sleep(1)
                _away()
                again = [k for k in driver.execute_script("return window.talibNames()")["kinds"] if (k["what"], k["place"]) == key]
                faults += _tried(again[0], told) if again else [f"gone as it was tried, {told}"]
        if faults:
            raise AssertionError(f"{len(faults)} places without a card:\n" + "\n".join(faults))
