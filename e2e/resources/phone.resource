*** Settings ***
Documentation       The app at the size of a phone or a tablet: the program's own window goes no smaller than
...                 820x560 (tauri.conf.json), so the same page is drawn in a frame of that size over it. What the
...                 page asks of its window (its width, its height, the styles' media) is then the frame's. The frame
...                 is selected: every keyword of ui.resource works in it.
Resource            ui.resource


*** Keywords ***
Open The App On A Phone
    [Documentation]    The app's page anew in a frame of this size (CSS px, without the system's bars: 360x728 is a
    ...    phone of 360x800 held upright, 752x336 the same held sideways, 600x880 a tablet of 8 inches), at the hash
    ...    given.
    [Arguments]    ${width: int}    ${height: int}    ${hash: str}
    Put The Phone Away
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const f = document.createElement("iframe");
    ...    f.id = "phone";
    ...    f.style = "position: fixed; top: 0; left: 0; border: 0; z-index: 99; width: ${width}px; height: ${height}px";
    ...    document.body.append(f);
    ...    f.contentWindow.isTauri = true;
    ...    f.contentWindow.__TAURI_INTERNALS__ = window.__TAURI_INTERNALS__;
    ...    fetch("/index.html").then((r) => r.text()).then((page) => {
    ...    f.contentDocument.open(); f.contentDocument.write(page); f.contentDocument.close(); done(); });
    Select Frame    id:phone
    Wait For    tab-panel
    Wait Until Page Contains Element    css:[data-robotframework-id$="-screen"]    timeout=20s
    Show    ${hash}

Turn The Phone
    [Documentation]    The same page at another size, as a phone turned.
    [Arguments]    ${width: int}    ${height: int}
    Unselect Frame
    Execute Javascript
    ...    Object.assign(document.getElementById("phone").style, { width: "${width}px", height: "${height}px" });
    Select Frame    id:phone
    Wait Until Keyword Succeeds    5s    100 ms    The Page Should Be    ${width}    ${height}
    Sleep    300ms    the page is laid out for it, and what is read is held    # robocop: off=KW01

The Page Should Be
    [Documentation]    The size of the window the page sees.
    [Arguments]    ${width: int}    ${height: int}
    ${size: list}=    Execute Javascript    return [innerWidth, innerHeight]
    Should Be Equal    ${size}    ${{ [$width, $height] }}

Put The Phone Away
    [Documentation]    The program's own window again.
    Unselect Frame
    Execute Javascript    document.getElementById("phone")?.remove()

Box Of
    [Documentation]    Where the first element of a css selector is: top, height, left, width (px).
    [Arguments]    ${css: str}
    ${box: list}=    Execute Javascript
    ...    const r = document.querySelector(arguments[0]).getBoundingClientRect();
    ...    return [r.top, r.height, r.left, r.width]
    ...    ARGUMENTS    ${css}
    RETURN    ${box}
