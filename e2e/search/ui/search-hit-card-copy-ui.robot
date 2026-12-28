*** Settings ***
Documentation       UI: the large card of a search's hit copies its text with its reference: by its button, which says
...                 «نُسخ» a moment, or by Ctrl+C with nothing selected. The clipboard's writer is recorded, not called:
...                 the desktop's clipboard is the user's, and the web view does not let a page read it.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Tags           ui    search


*** Variables ***
${HIT}          (//a[@data-robotframework-id="search-hit"])
${COPY}         css:[data-robotframework-id="reference-card-copy"]


*** Test Cases ***
The Card's Button Copies The Text With Its Reference
    [Documentation]    The clipboard holds the hit's text, then its book, number, part and page in brackets.
    Search And Rest On The First Hit    الأعمال بالنيات
    Record The Clipboard
    Click Element    ${COPY}
    Wait Until Element Contains    ${COPY}    نُسخ    timeout=3s
    Capture Page Screenshot    search-hit-card-copied.png
    ${copied}=    Clipboard Text
    Should Be True    len($copied) > 300    the whole text: ${copied}
    Should Match Regexp    ${copied}    \\n\\n\\(صحيح [^)]*حديث \\d+، جزء \\d+ صفحة \\d+\\)$
    Wait Until Keyword Succeeds    5s    200 ms    Element Should Not Contain    ${COPY}    نُسخ

The Card's Second Button Copies The Matn Alone
    Search And Rest On The First Hit    الأعمال بالنيات
    Record The Clipboard
    Click Element    css:[data-robotframework-id="reference-card-copy-matn"]
    Wait Until Element Contains    css:[data-robotframework-id="reference-card-copy-matn"]    نُسخ    timeout=3s
    ${copied}=    Clipboard Text
    Should Not Contain    ${{ __import__("re").sub("[\u064b-\u0652]", "", $copied) }}    حدثنا
    Should Match Regexp    ${copied}    \\n\\n\\(صحيح [^)]*حديث \\d+، جزء \\d+ صفحة \\d+\\)$

Ctrl+C Copies The Card With Nothing Selected
    Search And Rest On The First Hit    الأعمال بالنيات
    Record The Clipboard
    Press Keys    None    CTRL+c
    Wait Until Element Contains    ${COPY}    نُسخ    timeout=3s
    ${copied}=    Clipboard Text
    Should Be True    len($copied) > 300    the whole text: ${copied}


*** Keywords ***
Search And Rest On The First Hit
    [Documentation]    Runs a search on an emptied form; the pointer rests on the first hit until its card's text is read.
    [Arguments]    ${text: str}
    Show Fresh    /search
    Wait For Absent    search-unavailable
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Element Should Be Visible    xpath:${HIT}\[2]
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    xpath:${HIT}\[1]
    Wait Until Element Is Enabled    ${COPY}    timeout=10s

Record The Clipboard
    [Documentation]    The texts the page puts in the clipboard are kept in the page instead.
    Execute Javascript
    ...    window.__copied = null;
    ...    Object.defineProperty(navigator, "clipboard", { configurable: true,
    ...    value: { writeText: (t) => { window.__copied = t; return Promise.resolve(); } } });

Clipboard Text
    [Documentation]    The text the page put in the clipboard last.
    ${text}=    Execute Javascript    return window.__copied
    RETURN    ${text}
