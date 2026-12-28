*** Settings ***
Documentation       UI: the side menu (موسوعة طالب الحديث and the sections) folds to its icons once the person starts
...                 working in the page, and every screen takes its width; going along its
...                 sections is no such work; the toggle in its header, or Ctrl+B, opens or
...                 folds it: opened by hand it folds again at the next work, folded by hand it starts folded; a narrow
...                 window folds it; nothing runs past the window at the largest interface size.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    shell


*** Variables ***
${NAMES: str}       css:[data-robotframework-id="nav-books"] span
${TOGGLE: str}      css:.side .brand [data-robotframework-id="nav-toggle"]


*** Test Cases ***
The Side Menu Stays Open While The Person Goes Along It
    [Documentation]    It folds only by work in the page. Its sections, what they open by themselves (the
    ...    cursor in the names' box), the pointer passing over the page and the scroll are no work.
    Start Afresh
    Element Should Be Visible    ${NAMES}
    Element Attribute Value Should Be    ${TOGGLE}    aria-expanded    true
    FOR    ${section}    ${screen}    IN    search    search-screen    subjects    subjects-screen    narrators    narrators-screen    takhreej
    ...    takhreej-screen    reference    reference-screen    statistics    statistics-screen    books    books-screen
        Click Element    css:[data-robotframework-id="nav-${section}"]
        Wait For    ${screen}
        Menu Should Stay Open
    END
    Mouse Over    css:[data-robotframework-id="top-search"]
    Mouse Over    css:[data-robotframework-id="books-count"]
    Execute Javascript    document.getElementById("tab-panel").scrollTop = 300
    Menu Should Stay Open

It Folds Once The Person Types In The Page, Which Takes Its Width
    Start Afresh
    ${before}=    Width Of    tab-panel
    Press    nav-search
    Wait For    search-text
    Input Text    css:[data-robotframework-id="search-text"]    الصلاة
    Menu Should Fold
    ${after}=    Width Of    tab-panel
    Should Be True    ${after} > ${before} + 150    the screen is ${after} px wide, from ${before}
    Element Attribute Value Should Be    css:[data-robotframework-id="nav-search"]    title    بحث نصي
    Element Attribute Value Should Be    ${TOGGLE}    aria-expanded    false
    Element Should Be Visible    ${TOGGLE}
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    nav-folded-${theme}.png
    END
    Click Element    css:[data-robotframework-id="nav-reference"]
    Wait For    reference-screen
    Element Should Not Be Visible    ${NAMES}

Each Kind Of Work In The Page Folds It Again
    [Documentation]    A service of the hadith, a shortcut to the search; not a name rested on to read its card.
    Show    /node/6983
    Fold The Menu
    Open The Menu
    Click Element    css:[data-robotframework-id="services-kinds"] [role="tab"]:nth-child(2)
    Menu Should Fold
    Open The Menu
    Mouse Over    css:[data-robotframework-id="viewer-content"] .who
    Wait For    narrator-card
    Sleep    0.8 s    the time of a fold
    Element Should Be Visible    ${NAMES}
    Press Keys    None    CTRL+k
    Menu Should Fold

A Narrow Window Folds It Before Work Starts
    Start Afresh
    ${width}    ${height}=    Get Window Size
    Element Should Be Visible    ${NAMES}
    Set Window Size    760    ${height}
    Wait Until Element Is Not Visible    ${NAMES}    timeout=5s
    Set Window Size    ${width}    ${height}
    Wait Until Element Is Visible    ${NAMES}    timeout=5s
    [Teardown]    Set Window Size    ${width}    ${height}

Ctrl+B Folds It On Every Screen, Which Takes Nearly All Its Width
    Start Afresh
    Show    /node/5
    Fold The Menu
    Element Attribute Value Should Be    ${TOGGLE}    title    توسيع القائمة: أسماء الأقسام (Ctrl+B)
    Press Keys    None    CTRL+b
    Wait Until Element Is Visible    ${NAMES}    timeout=5s
    Element Attribute Value Should Be    ${TOGGLE}    title    طيّ القائمة إلى أيقوناتها (Ctrl+B)
    Fold The Menu
    FOR    ${hash}    ${shot}    IN    /node/5    reader    /search/الصلاة    search    /narrators    narrators
    ...    /chains/5    chain-tree
        Show Fresh    ${hash}
        Width Taken By Folding    ${shot}
    END
    [Teardown]    Start Afresh

Every Screen Gains The Width At The Largest Interface Size
    Interface At    150
    Work In The Page
    FOR    ${hash}    IN    /books    /narrators    /search/الصلاة    /node/5    /takhreej    /compare    /reference
    ...    /scholars    /statistics    /comments    /settings
        Show Fresh    ${hash}
        Sleep    1 s    the screen drawn
        ${over}=    Execute Javascript    return document.documentElement.scrollWidth - window.innerWidth
        Should Be True    ${over} <= 1    ${hash} runs ${over} px past the window
        Side Should Be Narrower Than    80
    END
    Screenshot In Theme    light    nav-folded-150.png
    [Teardown]    Interface At    100

Opened By Its Toggle For A Look, Folded Again By The Next Work, Also After A Restart
    Show    /narrators
    Work In The Page
    Open The Menu
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    nav-open-${theme}.png
    END
    Click Element    css:[data-robotframework-id="nav-statistics"]
    Wait For    statistics-screen
    Menu Should Stay Open
    Work In The Page
    Open The Menu
    Restart The App
    Element Should Be Visible    ${NAMES}
    Work In The Page
    Open The Menu
    Click Element    ${TOGGLE}
    Wait Until Element Is Not Visible    ${NAMES}    timeout=5s
    Restart The App
    Element Should Not Be Visible    ${NAMES}


*** Keywords ***
Start Afresh
    [Documentation]    The app as it starts, its menu as never chosen (the choice taken out of the preferences): the
    ...    page loaded again on the books screen.
    Execute Javascript
    ...    const p = JSON.parse(localStorage.getItem("talib.prefs") ?? "{}"); delete p.nav;
    ...    localStorage.setItem("talib.prefs", JSON.stringify(p)); location.hash = "#/books"; location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Latin Digits
    Wait For    books-screen

Menu Should Stay Open
    [Documentation]    The menu is open, and still so once a fold would have come (work.ts: half a second after a click).
    Sleep    0.8 s    the time of a fold
    Element Should Be Visible    ${NAMES}

Menu Should Fold
    [Documentation]    The menu folds to its icons.
    Wait Until Element Is Not Visible    ${NAMES}    timeout=5s
    Side Should Be Narrower Than    80

Fold The Menu
    [Documentation]    The menu folded by its toggle, if open.
    ${open}=    Get Element Attribute    ${TOGGLE}    aria-expanded
    IF    $open == "true"    Click Element    ${TOGGLE}
    Menu Should Fold

Open The Menu
    [Documentation]    The menu folded opened by its toggle.
    Click Element    ${TOGGLE}
    Wait Until Element Is Visible    ${NAMES}    timeout=5s

Work In The Page
    [Documentation]    The person clicks in the page, in the search at its top: the menu folds.
    Click Element    css:[data-robotframework-id="top-search"]
    Menu Should Fold

Restart The App
    [Documentation]    The app closed and started again on the books screen (its preferences kept).
    Close The App
    Open The App On    /books
    Wait For    books-screen

Width Of
    [Documentation]    The width the element with the id is drawn at, in px.
    [Arguments]    ${id: str}
    ${px}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="${id}"]').getBoundingClientRect().width
    RETURN    ${px}

Side Width
    [Documentation]    The width the side menu is drawn at, in px.
    ${px}=    Execute Javascript    return document.querySelector(".side").getBoundingClientRect().width
    RETURN    ${px}

Side Should Be Narrower Than
    [Documentation]    The side menu narrower than the px given (its fold is animated).
    [Arguments]    ${px: int}
    ${side}=    Side Width
    Should Be True    ${side} < ${px}    the side menu is ${side} px wide

Side Should Be Wider Than
    [Documentation]    The side menu wider than the px given (its fold is animated).
    [Arguments]    ${px: int}
    ${side}=    Side Width
    Should Be True    ${side} > ${px}    the side menu is ${side} px wide

Width Taken By Folding
    [Documentation]    The screen shown (which folded the menu) with the menu opened by Ctrl+B, then folded by Ctrl+B:
    ...    the screen takes at least 3/4 of the menu's width, and is shot.
    [Arguments]    ${shot: str}
    Wait Until Keyword Succeeds    5s    100 ms    Side Should Be Narrower Than    60
    Press Keys    None    CTRL+b
    Wait Until Keyword Succeeds    5s    100 ms    Side Should Be Wider Than    200
    ${open}=    Side Width
    ${before}=    Width Of    tab-panel
    Press Keys    None    CTRL+b
    Wait Until Keyword Succeeds    5s    100 ms    Side Should Be Narrower Than    60
    ${after}=    Width Of    tab-panel
    Should Be True    ${after} - ${before} >= 0.75 * ${open}    the screen took ${after} - ${before} px of ${open}
    Screenshot In Theme    light    nav-folded-${shot}.png
