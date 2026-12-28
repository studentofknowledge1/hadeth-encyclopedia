*** Settings ***
Documentation       UI: «الوصول من البرامج الأخرى» in the settings: it is turned on and off by a
...                 button that says so, its state beside it, and the address is a link to the API's own page (Swagger),
...                 opened in the system's browser; while the server is off the address is no link. The browser is
...                 stood in for (run-ui.sh's xdg-open writes the address down). On a port of the test's own: another
...                 copy of the app may have 28462.
Library             ../../resources/libraries/Loopback.py
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /settings
Suite Teardown      Turn It Off And Close
Test Tags           ui    settings    not-windows


*** Test Cases ***
The Address Opens The API's Own Page In The System's Browser
    State Should Be    متوقف    تشغيل
    ${docs}=    Take A Port Of Its Own
    Page Should Not Contain Element    css:[data-robotframework-id="settings-screen"] a[href^="http://localhost"]
    Capture Page Screenshot    loopback-off.png
    Press    settings-loopback-turn
    Wait Until Keyword Succeeds    5s    200 ms    State Should Be    يعمل    إيقاف
    Text Should Be    settings-loopback-docs    ${docs}
    # the page itself, as the browser gets it
    ${page}=    Page Of    ${docs}
    Should Contain    ${page}    Swagger UI
    Capture Page Screenshot    loopback-on.png
    Press    settings-loopback-docs
    Wait Until Keyword Succeeds    10s    200 ms    Browser Should Have Opened    ${docs}
    # the window stays where it was
    Element Should Be Visible    css:[data-robotframework-id="settings-screen"]
    Press    settings-loopback-turn
    Wait Until Keyword Succeeds    5s    200 ms    State Should Be    متوقف    تشغيل
    Page Should Not Contain Element    css:[data-robotframework-id="settings-screen"] a[href^="http://localhost"]

The Window Goes To No Other Address
    [Documentation]    An address that is not the app's page nor the API's is opened nowhere.
    Execute Javascript    setTimeout(() => { location.href = "http://127.0.0.1:9/elsewhere"; }, 0)
    Sleep    1s    the window would have left by now
    Element Should Be Visible    css:[data-robotframework-id="settings-screen"]
    ${opened}=    Addresses Opened
    Should Not Contain    ${opened}    elsewhere


*** Keywords ***
Take A Port Of Its Own
    [Documentation]    A free port typed in «المنفذ»: the address of the API's page on it, which is no link yet.
    ${port}=    Free Port
    Enter    settings-loopback-port    ${port}
    Press Keys    css:[data-robotframework-id="settings-loopback-port"]    ENTER
    VAR    ${docs}=    http://localhost:${port}/docs/
    Wait Until Keyword Succeeds    5s    200 ms    Text Should Contain    settings-loopback-docs-off    ${docs}
    RETURN    ${docs}

State Should Be
    [Documentation]    What the server is said to do, and what its button does.
    [Arguments]    ${state: str}    ${button: str}
    Text Should Be    settings-loopback-state    ${state}
    Text Should Be    settings-loopback-turn    ${button}

Browser Should Have Opened
    [Documentation]    The address was given to the system's browser, once.
    [Arguments]    ${address: str}
    ${opened}=    Addresses Opened
    Should Be Equal    ${opened.strip()}    ${address}

Turn It Off And Close
    [Documentation]    The server off, whatever a test left, and the app closed.
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    fetch(window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/settings", { method: "POST",
    ...    headers: { "Content-Type": "application/json" }, body: JSON.stringify({ loopback: { enabled: false, port: 28462 } }) })
    ...    .then(() => done("ok"), (e) => done(String(e)));
    Close The App
