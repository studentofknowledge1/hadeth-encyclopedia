*** Settings ***
Documentation       UI: a search made in the page's own box is the tab's:
...                 the tab's name, its place and what it shows when the person comes back follow the search made
...                 last in it, and two search tabs open at once keep each its own.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Tags           ui    search


*** Variables ***
${HIT}          css:[data-robotframework-id="search-hit"]


*** Test Cases ***
The Tab Comes Back To The Search Made Last In It
    [Documentation]    «الأعمال بالنيات» from the top box, «الطهور شطر الإيمان» in the page's: the tab is named after
    ...    the second, and a click on it from a result shows the second, that result marked.
    Search From The Top    الأعمال بالنيات
    Choose The Search    combine=all
    Search In The Page    الطهور شطر الإيمان
    ${total}=    Element Value    search-total
    Active Tab Should Be Named    بحث: الطهور شطر الإيمان
    Click Element    ${HIT}
    Wait For    viewer-results
    Click Element    xpath://*[@role="tab"][contains(., "بحث: الطهور")]
    The Search Shown Should Be    الطهور شطر الإيمان    ${total}
    Element Should Be Visible    css:[data-robotframework-id="search-hit"].opened

The Results Link Goes Back To The Same Search
    [Documentation]    «النتائج» of the result's bar, as the tab.
    ${total}=    Element Value    search-total
    Click Element    ${HIT}
    Wait For    viewer-results
    Press    results-list
    The Search Shown Should Be    الطهور شطر الإيمان    ${total}

Two Search Tabs Keep Each Its Own
    [Documentation]    A second search from the top box, then the first tab again.
    ${total}=    Element Value    search-total
    Search From The Top    الدين النصيحة
    Active Tab Should Be Named    بحث: الدين النصيحة
    Click Element    xpath://*[@role="tab"][contains(., "بحث: الطهور")]
    The Search Shown Should Be    الطهور شطر الإيمان    ${total}

A Move Made As The Results Arrive Is Not Lost
    [Documentation]    The answer of a search names its tab after the words, and wrote the search's address over one set
    ...    in the same instant, which was lost: the page stayed. By a click on the menu and by the address itself, each
    ...    made just as the last answer of the search is read.
    [Template]    The Move Should Be Made
    المسافر    document.querySelector('[data-robotframework-id="nav-narrators"]').click()
    الجنازة    location.hash = "#/narrators"


*** Keywords ***
The Move Should Be Made
    [Documentation]    The words searched, the move made as the texts and the marks of the hits have both been read: the
    ...    narrators' screen is shown, and the search is a step back.
    [Arguments]    ${words: str}    ${move: str}
    Show Fresh    /search
    Wait For Absent    search-unavailable
    Execute Javascript
    ...    const fetched = window.fetch; let read = 0; window.__moved = false;
    ...    window.fetch = async (...a) => {
    ...    const r = await fetched(...a);
    ...    if (!/search\\/marks|nodes\\/texts/.test(String(a[0]))) return r;
    ...    const json = r.json.bind(r);
    ...    r.json = async () => {
    ...    const v = await json();
    ...    if (++read === 2) { window.fetch = fetched; window.__moved = true; ${move}; }
    ...    return v; };
    ...    return r; };
    Enter    search-text    ${words}
    Press    search-run
    Wait For Condition    return window.__moved === true    timeout=20s
    Wait For    narrators-screen
    Location Hash Should Be    \#/narrators
    Press    top-back
    The Search Is Done    ${words}

Search From The Top
    [Documentation]    Searches from the box at the top of the window and waits for the hits of these words.
    [Arguments]    ${words: str}
    Enter    top-search    ${words}
    Press Keys    None    RETURN
    The Search Is Done    ${words}

Search In The Page
    [Documentation]    Searches from the page's own box and waits for the hits of these words.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press    search-run
    The Search Is Done    ${words}

The Search Is Done
    [Documentation]    Waits until the line over the hits says these words.
    [Arguments]    ${words: str}
    Wait Until Element Is Visible    xpath://p[contains(@class, "summary")][contains(., "«${words}»")]    timeout=20s

The Search Shown Should Be
    [Documentation]    The words in the box, the line over the hits and their count are of this search.
    [Arguments]    ${words: str}    ${total: str}
    The Search Is Done    ${words}
    ${typed}=    Get Element Attribute    css:[data-robotframework-id="search-text"]    value
    Should Be Equal    ${typed}    ${words}
    ${now}=    Element Value    search-total
    Should Be Equal    ${now}    ${total}

Active Tab Should Be Named
    [Documentation]    The name of the tab shown.
    [Arguments]    ${name: str}
    Wait Until Page Contains Element    xpath://*[@role="tab"][@aria-selected="true"][contains(., "${name}")]
    ...    timeout=10s
