*** Settings ***
Documentation       UI: the hits of بحث نصي. Resting the pointer on a hit opens a large card with
...                 its whole text, read in place; the hit opened last is marked by its border when the person comes back
...                 to the search's tab.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Empty Search
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    search


*** Variables ***
${HIT}          (//a[@data-robotframework-id="search-hit"])
${IN_CARD}      css:[data-robotframework-id="reference-card-text"]


*** Test Cases ***
Resting On A Hit Reads Its Whole Text In A Large Card
    [Documentation]    The card is wide, holds the hit's whole text (longer than its excerpt) with the words searched
    ...    marked, and scrolls inside; screenshots in the three themes.
    Search For    الأعمال بالنيات
    Rest On The First Hit
    ${card}=    Execute Javascript
    ...    const c = document.querySelector('[data-robotframework-id="reference-card"]');
    ...    return { large: c.classList.contains('large'), width: c.getBoundingClientRect().width };
    Should Be True    ${card}[large]
    Should Be True    ${card}[width] >= 700    the card is wide: ${card}[width]
    Wait Until Element Is Visible    ${IN_CARD} mark    timeout=10s
    ${whole}=    Get Text    ${IN_CARD}
    ${excerpt}=    Get Text    xpath:${HIT}\[1]
    Should Be True    len($whole) > len($excerpt) - 60    the card holds the whole text
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-hit-card-${theme}.png
    END

The Card Closes On Escape
    Search For    الأعمال بالنيات
    Rest On The First Hit
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card

The Hit Opened Is Marked When The Search's Tab Is Shown Again
    [Documentation]    The second hit opened in a new tab; back on the search's tab it alone has the mark, a border in
    ...    the theme's accent; screenshots in the three themes.
    Search For    الأعمال بالنيات
    Click Element    xpath:${HIT}\[2]
    Wait For    viewer-screen
    Press    tab-0-show
    Wait For    search-screen
    Mouse Over    css:[data-robotframework-id="search-text"]
    ${marked}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"]')].map((a) => a.classList.contains('opened'));
    Should Be Equal    ${marked}[:3]    ${{ [False, True, False] }}
    ${line}=    Execute Javascript
    ...    return getComputedStyle(document.querySelectorAll('[data-robotframework-id="search-hit"]')[1]).outlineWidth;
    Should Be Equal    ${line}    2px
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-hit-opened-${theme}.png
    END


*** Keywords ***
Empty Search
    [Documentation]    The search's tab shown alone, its form and hits cleared (they are kept from screen to screen).
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]

Rest On The First Hit
    [Documentation]    The pointer comes from the screen's title onto the first hit, and its card opens.
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    xpath:${HIT}\[1]
    Wait For    reference-card

Search For
    [Documentation]    Runs a search and waits for its hits.
    [Arguments]    ${text: str}
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Element Should Be Visible    xpath:${HIT}\[2]
