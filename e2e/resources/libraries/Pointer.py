"""The pointer's gestures that SeleniumLibrary has no keyword for."""
from robot.libraries.BuiltIn import BuiltIn
from selenium.webdriver import ActionChains
from selenium.webdriver.common.actions.action_builder import ActionBuilder
from selenium.webdriver.common.actions.mouse_button import MouseButton
from selenium.webdriver.common.actions.wheel_input import ScrollOrigin

# The middle of the first place of a word in the texts of an element, brought into view.
WORD_AT = """
const [word, inside] = arguments;
const walker = document.createTreeWalker(document.querySelector(inside), NodeFilter.SHOW_TEXT);
const bare = (s) => s.replace(/[\\u064b-\\u0670\\u0640\\u200c\\u200d]/g, "");
for (let n = walker.nextNode(); n; n = walker.nextNode()) {
  for (const m of n.data.matchAll(/[\\p{L}\\p{M}\\u200c\\u200d]+/gu)) {
    if (bare(m[0]) !== word) continue;
    const range = document.createRange();
    range.setStart(n, m.index);
    range.setEnd(n, m.index + m[0].length);
    n.parentElement.scrollIntoView({ block: "center" });
    const r = range.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  }
}
throw new Error("no such word: " + word);
"""


def on_windows() -> bool:
    """Whether the app under test runs on Windows (in WebView2), whatever machine the suites run on."""
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    return "Windows" in driver.execute_script("return navigator.userAgent")


def click_twice(locator: str, gap: float = 0.15) -> None:
    """Double click an element as a hand does: two clicks at one place, `gap` seconds apart, wherever the first led.

    SeleniumLibrary's Double Click Element leaves no time between the two: the second falls on the old screen.
    """
    selenium = BuiltIn().get_library_instance("SeleniumLibrary")
    element = selenium.find_element(locator)
    selenium.driver.execute_script("arguments[0].scrollIntoView({block: 'center'})", element)
    ActionChains(selenium.driver).move_to_element(element).click().pause(gap).click().perform()


def press_right_button(locator: str) -> None:
    """The right button pressed on an element, which is when the menu opens.

    WebKitWebDriver lets go of the left button instead (the page gets a mouseup and a click of button 0, on a link a
    click that opens it): the button is not let go here. On Windows (WebView2) the menu opens as it is let go.
    """
    selenium = BuiltIn().get_library_instance("SeleniumLibrary")
    element = selenium.find_element(locator)
    selenium.driver.execute_script("arguments[0].scrollIntoView({block: 'center'})", element)
    actions = ActionBuilder(selenium.driver)
    actions.pointer_action.move_to(element).pointer_down(MouseButton.RIGHT)
    if on_windows():
        actions.pointer_action.pointer_up(MouseButton.RIGHT)
    actions.perform()


def press_right_button_on_word(word: str, inside: str) -> None:
    """The right button pressed on a word of a text, which has no element of its own: its harakat do not count."""
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    x, y = driver.execute_script(WORD_AT, word, inside)
    actions = ActionBuilder(driver)
    actions.pointer_action.move_to_location(int(x), int(y)).pointer_down(MouseButton.RIGHT)
    if on_windows():
        actions.pointer_action.pointer_up(MouseButton.RIGHT)
    actions.perform()


def move_the_pointer(right: int, down: int = 0, click: bool = False) -> None:
    """The pointer goes on a few px from where it is, as a hand does, and clicks there if asked."""
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    actions = ActionChains(driver).move_by_offset(right, down)
    (actions.click() if click else actions).perform()


def rest_the_pointer_at(x: int, y: int) -> None:
    """The pointer moved to a point of the window, whatever is there."""
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    actions = ActionBuilder(driver)
    actions.pointer_action.move_to_location(x, y)
    actions.perform()


def turn_the_wheel(by: int, x: int, y: int) -> None:
    """The mouse's wheel with the pointer at rest at a point: the driver takes the pointer to the point given."""
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    ActionChains(driver).scroll_from_origin(ScrollOrigin.from_viewport(x, y), 0, by).perform()
