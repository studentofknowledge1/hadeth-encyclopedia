*** Settings ***
Documentation       UI: the next and the previous result from inside a hit opened from بحث نصي: the hit's tab shows
...                 «النتيجة ٢٠ من …», each result a step of that tab's history, across the pages of the results, and a
...                 way back to them.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    search


*** Variables ***
${HIT}          (//a[@data-robotframework-id="search-hit"])


*** Test Cases ***
The Next Result Crosses The Page And Back Finds The One Before
    [Documentation]    The 20th hit (the last of the first page) opened: the next is the 21st, read from the second
    ...    page, in the same tab; Back shows the 20th again; Alt+↓ the 21st.
    Search For    الصلاة
    ${twentieth}=    Get Element Attribute    xpath:${HIT}\[20]    href
    Click Element    xpath:${HIT}\[20]
    Wait For    viewer-results
    Number Should Be    results-position    20
    Capture Page Screenshot    search-result-bar.png
    Press    results-next
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    21
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-content"] mark    timeout=10s
    Press    top-back
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    20
    ${hash}=    Execute Javascript    return location.hash
    Should End With    ${twentieth}    ${hash}
    Press Keys    None    ALT+ARROW_DOWN
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    21
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-result-bar-${theme}.png
    END

Back To The Results Shows The Page Of The Result Read Last
    [Documentation]    From the 21st result, «النتائج» shows the search's tab on its second page, the 21st marked.
    Press    results-list
    Wait For    search-screen
    Wait Until Keyword Succeeds    10s    200 ms    Text Of Should Be    pager-current    2
    Wait Until Keyword Succeeds    5s    200 ms    The First Two Hits Should Be Marked    ${True}    ${False}


*** Keywords ***
The First Two Hits Should Be Marked
    [Documentation]    Whether each is marked as the one read last.
    [Arguments]    ${first: bool}    ${second: bool}
    ${marked}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"]')].map((a) => a.classList.contains('opened'));
    Should Be Equal    ${marked}[:2]    ${{ [$first, $second] }}

Search For
    [Documentation]    Runs a search on an emptied form and waits for its hits.
    [Arguments]    ${text: str}
    Show Fresh    /search
    Wait For Absent    search-unavailable
    Choose The Search
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Element Should Be Visible    xpath:${HIT}\[20]

Text Of Should Be
    [Documentation]    The text of the element with the id.
    [Arguments]    ${id: str}    ${text: str}
    Element Text Should Be    css:[data-robotframework-id="search-pager"] [data-robotframework-id="${id}"]    ${text}
