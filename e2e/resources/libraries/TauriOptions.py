"""Capabilities for starting a Tauri app through tauri-driver (Selenium 4)."""
import os

from selenium.webdriver.common.options import ArgOptions
from selenium.webdriver.remote.client_config import ClientConfig

# No single WebDriver command may take longer than this. A script's own timeout (30 s) is kept by the web
# page's timers, and a hidden window suspends them along with its frames: a call then waits until the window
# is shown again (once 331 s). This limit is kept here, outside the page, so such a run fails in a minute.
COMMAND_SECONDS = 60


def tauri_options(application: str) -> ArgOptions:
    """Return the options asking tauri-driver to start the given binary.

    TALIB_WEBVIEW_DIR names the folder WebView2 keeps the page's storage in (Windows, run-ui-windows.sh): without it
    msedgedriver makes a new one for each start, and nothing the page keeps is there after a restart.
    """
    options = ArgOptions()
    options.set_capability("browserName", "wry")
    tauri = {"application": application}
    if folder := os.environ.get("TALIB_WEBVIEW_DIR"):
        tauri["webviewOptions"] = {"userDataFolder": folder}
    options.set_capability("tauri:options", tauri)
    return options


def tauri_client_config(driver_url: str) -> ClientConfig:
    """Return the connection settings for tauri-driver: every command ends within COMMAND_SECONDS.

    A command is sent once: urllib3 would otherwise send it again after a timeout, three more times (4 minutes).
    """
    return ClientConfig(
        remote_server_addr=driver_url,
        timeout=COMMAND_SECONDS,
        init_args_for_pool_manager={"init_args_for_pool_manager": {"retries": False}},
    )
