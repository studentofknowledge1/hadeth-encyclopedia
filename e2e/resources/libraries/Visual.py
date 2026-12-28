"""Visual baselines: a screenshot of a screen is compared with its baseline by WatchUI (SSIM)."""
import os
import platform
import shutil
from pathlib import Path


def baseline_path(folder: str, name: str) -> str:
    """The baseline of a screen on the app's operating system: this one's, or Windows' when the suites drive an app there."""
    from robot.libraries.BuiltIn import BuiltIn
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    windows = "Windows" in driver.execute_script("return navigator.userAgent")
    return str(Path(folder) / ("windows" if windows else platform.system().lower()) / f"{name}.png")


def check_against_baseline(screenshot: str, folder: str, name: str, ssim: float = 0.95) -> str:
    """Compares the screenshot with the baseline; with VISUAL_UPDATE=1 the baseline is (re)written from it.

    Returns what happened: "equal", "written". Raises AssertionError when the screen differs.
    """
    base = baseline_path(folder, name)
    if os.environ.get("VISUAL_UPDATE") == "1":
        Path(base).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(screenshot, base)
        return "written"
    if not Path(base).exists():
        raise AssertionError(f"no baseline {base}: run with VISUAL_UPDATE=1 once and review the image")
    from WatchUI import WatchUI  # imported here: the library needs OpenCV only for this suite
    out = Path(screenshot).parent / "visual-diff"
    out.mkdir(exist_ok=True)
    try:
        WatchUI(outputs_folder=str(out), ssim_basic=ssim).compare_images(base, screenshot, save_folder=str(out), ssim=ssim)
    except AssertionError as error:
        raise AssertionError(f"{name} differs from its baseline {base}: {error}") from error
    return "equal"


def wait_until_the_screen_is_still(timeout: float = 15.0, interval: float = 0.3) -> None:
    """Waits until the fonts are loaded and two screenshots taken `interval` apart are the same (nothing still being
    drawn or loaded), instead of a fixed sleep. Fails after `timeout` seconds."""
    import time
    from robot.libraries.BuiltIn import BuiltIn
    driver = BuiltIn().get_library_instance("SeleniumLibrary").driver
    driver.execute_async_script("const done = arguments[arguments.length - 1]; document.fonts.ready.then(() => done());")
    end = time.monotonic() + timeout
    last = driver.get_screenshot_as_png()
    while time.monotonic() < end:
        time.sleep(interval)
        shot = driver.get_screenshot_as_png()
        if shot == last:
            return
        last = shot
    raise AssertionError(f"the screen was still changing after {timeout} s")
