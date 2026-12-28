*** Settings ***
Documentation       UI: the right click shows a small Arabic menu where it is of use (a text selected, a box typed in) and
...                 nothing elsewhere; never the webview's own menu, which is in English
...                 (ContextMenu.vue). The clipboard is stood in for, not touched: the desktop's is the user's.
Library             ../../resources/libraries/Pointer.py
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Tags           ui    shell


*** Test Cases ***
The Right Click Shows Nothing Where There Is Nothing To Do
    [Documentation]    On a card, a heading, the menu of the sections, a link: the webview's menu is kept away.
    Show    /node/7
    Show The Contents
    FOR    ${where}    IN    css:h2    css:[data-robotframework-id="nav-books"]
    ...    css:[data-robotframework-id="text-narrator-3026"]    css:[data-robotframework-id="viewer-next"]
        Right Click    ${where}
        Page Should Not Contain Element    css:[data-robotframework-id="context-menu"]
    END

A Text Selected Is Copied From The Menu As Stored
    [Documentation]    The hadith's text selected: «نسخ» alone, and the copy has no joiner of the screen (text.ts).
    Show    /node/7
    Wait For    viewer-content
    Execute Javascript
    ...    getSelection().selectAllChildren(document.querySelector('[data-robotframework-id="viewer-content"]'))
    Right Click    css:[data-robotframework-id="text-narrator-3026"]
    Choices Should Be    نسخ
    Capture Page Screenshot    context-menu-text.png
    Press    context-menu-copy
    ${copied}=    Execute Javascript    return window.__clip
    Should Contain    ${copied}    قَالَتْ
    Should Not Contain    ${copied}    \u200c
    Wait For Absent    context-menu

A Box Is Cut, Pasted And Selected From The Menu
    Show Fresh    /search
    VAR    ${box}=    css:[data-robotframework-id="search-text"]
    Right Click    ${box}
    Choices Should Be    قص (off)    نسخ (off)    لصق    تحديد الكل (off)
    Paste In    ${box}    الصلاة
    Right Click    ${box}
    Capture Page Screenshot    context-menu-box.png
    Press    context-menu-all
    Right Click    ${box}
    Choices Should Be    قص    نسخ    لصق    تحديد الكل
    Press    context-menu-cut
    Wait Until Keyword Succeeds    3s    100 ms    Box Should Hold    ${EMPTY}
    Paste In    ${box}    الزكاة
    # as if typed: it can be undone (the driver's own Ctrl+Z undoes nothing, not even what it typed)
    Execute Javascript    document.execCommand("undo")
    Wait Until Keyword Succeeds    3s    100 ms    Box Should Hold    ${EMPTY}

The Page May Read The Clipboard For Its Own Paste
    [Documentation]    WebKit gives «لصق» the clipboard without a prompt of its own (in English) only when the window
    ...    was made so (main.rs `windows`): asked here without reading it. WebView2 asks the window each time, which
    ...    says yes: here only that the page is not refused.
    Press    nav-search
    ${allowed: bool}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    document.querySelector('[data-robotframework-id="search-text"]').focus();
    ...    if (!navigator.userAgent.includes("Windows")) return done(document.queryCommandEnabled("paste"));
    ...    navigator.permissions.query({ name: "clipboard-read" }).then((p) => done(p.state !== "denied"), () => done(false));
    Should Be True    ${allowed}

The Menu Is Drawn Over A Dialog And Goes By Escape
    [Documentation]    In the comment's box, in its dialog (whose outside takes no click), at a small window; Escape
    ...    closes the menu and not the dialog.
    [Setup]    Set Window Size    1024    600
    Show    /node/7
    Press    viewer-comment
    Wait For    comments-body
    Right Click    css:[data-robotframework-id="comments-body"]
    Choices Should Be    قص (off)    نسخ (off)    لصق    تحديد الكل (off)
    ${on_top}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="context-menu-paste"]');
    ...    const r = b.getBoundingClientRect();
    ...    return b.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)) && r.bottom < innerHeight
    Should Be True    ${on_top}
    Capture Page Screenshot    context-menu-dialog.png
    Press Keys    None    ESCAPE
    Wait For Absent    context-menu
    Element Should Be Visible    css:[data-robotframework-id="comments-body"]
    [Teardown]    Set Window Size    1280    820


*** Keywords ***
Right Click
    [Documentation]    A real right click on the element (a locator): the webview's own menu must have been refused by
    ...    the page (it is refused here too after that is seen, so that it never stays open over a failed test).
    [Arguments]    ${locator: str}
    Wait Until Element Is Visible    ${locator}
    Execute Javascript
    ...    window.__clip ??= "";
    ...    Object.defineProperty(navigator, "clipboard", { configurable: true, value: {
    ...    writeText: (t) => { window.__clip = t; return Promise.resolve(); },
    ...    readText: () => Promise.resolve(window.__clip) } });
    ...    window.__refused = null;
    ...    addEventListener("contextmenu", (e) => { window.__refused = e.defaultPrevented; e.preventDefault(); }, { once: true });
    Press Right Button    ${locator}
    ${refused}=    Execute Javascript    return window.__refused
    Should Be True    ${refused}    the webview's own menu opens on ${locator}

Paste In
    [Documentation]    «لصق» in the box of بحث نصي, with the text in the (stood in) clipboard.
    [Arguments]    ${box: str}    ${text: str}
    Right Click    ${box}
    Execute Javascript    window.__clip = arguments[0];    ARGUMENTS    ${text}
    Press    context-menu-paste
    Wait Until Keyword Succeeds    3s    100 ms    Box Should Hold    ${text}

Choices Should Be
    [Documentation]    The menu's choices, «(off)» after one that cannot be taken now.
    [Arguments]    @{expected: str}
    Wait For    context-menu
    ${choices}=    Execute Javascript
    ...    return [...document.querySelectorAll('[role="menuitem"]')]
    ...    .map((b) => b.querySelector("span").textContent.replace(/\\u200c/g, "") + (b.disabled ? " (off)" : ""))
    Lists Should Be Equal    ${choices}    ${expected}

Box Should Hold
    [Documentation]    The box of بحث نصي holds the text.
    [Arguments]    ${expected: str}
    ${value}=    Value Of    search-text
    Should Be Equal    ${value}    ${expected}
