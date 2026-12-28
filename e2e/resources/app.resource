*** Settings ***
Documentation       Starting and stopping the app through tauri-driver.
Library             SeleniumLibrary
Library             libraries/TauriOptions.py
Resource            ../variables/app.resource


*** Keywords ***
Open The App
    [Documentation]    Connect to tauri-driver and start the app under test. A command that takes over a minute
    ...    fails (see TauriOptions.py): a hidden window stops the page, so keep the app's window on screen. Another
    ...    binary may be given (a script that starts the app with other settings: see SlowIndex.py).
    [Arguments]    ${binary: str}=${APP_BINARY}
    ${options: object}=    Tauri Options    ${binary}
    ${config: object}=    Tauri Client Config    ${DRIVER_URL}
    # a storage kept from one start to the next (run-ui-windows.sh) is held for a moment by the start before
    ${tries: str}=    Evaluate    "10x" if __import__("os").environ.get("TALIB_WEBVIEW_DIR") else "1x"
    Wait Until Keyword Succeeds    ${tries}    1s    Create Webdriver    Remote    command_executor=${DRIVER_URL}
    ...    options=${options}    client_config=${config}
    Wait Until Keyword Succeeds    30s    100 ms    The Page Is The App's

The Page Is The App's
    [Documentation]    WebKitWebDriver gives the session with the app's page loaded, msedgedriver (Windows) with
    ...    about:blank still shown.
    ${page: str}=    Execute Javascript    return location.href + " " + document.readyState
    Should Match Regexp    ${page}    ^(tauri://localhost|http://tauri\\.localhost)\\S* complete$

Close The App
    [Documentation]    End the WebDriver session, which also closes the app.
    Close All Browsers

Element With ID Should Be Visible
    [Documentation]    Check that the element tagged with the given data-robotframework-id is shown.
    [Arguments]    ${id: str}
    Wait Until Element Is Visible    css:[data-robotframework-id="${id}"]    timeout=15s
