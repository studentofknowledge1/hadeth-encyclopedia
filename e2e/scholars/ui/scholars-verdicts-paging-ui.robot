*** Settings ***
Documentation       UI: a scholar's verdicts on hadith («الحكم على الأحاديث» of the scholars' screen) are read from the
...                 server a page at a time, the filter included (/v1/judgments/scholars/{scholar}/verdicts with
...                 offset, limit and filter): الدارقطني's 39,006 verdicts show their first 20 as the route gives
...                 them, with the total; the second and the last page are the route's; «والصحيح حديث المغيرة» finds
...                 Abu Dawud 1's row (judgment 480389) with its reference and the route's count; clearing the filter
...                 gives the total back; a scholar with few verdicts shows them all on one page; the page left is shown
...                 again when the screen is (it showed the first). The time from the click on الدارقطني to his first
...                 page drawn is logged.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /scholars/judgments
Suite Teardown      Close The App
Test Tags           ui    scholars


*** Variables ***
${ROUTE}            /v1/judgments/scholars/12982/verdicts
${ITEM}             css:[data-robotframework-id="scholars-item"]
${PAGER}            css:[data-robotframework-id="scholars-pager"]
${SAID}             والصحيح حديث المغيرة
${ABU_DAWUD}        css:[data-robotframework-id="scholars-item"][data-hadith="89054"][data-judgment="480389"]
${AL_ILAL}          العلل الواردة في الأحاديث النبوية


*** Test Cases ***
Al-Daraqutni's First Page Is The Route's First 20 With The Total
    [Documentation]    The click on الدارقطني draws his first 20 verdicts, those of the route's first page in its
    ...    order, and the count of all 39,006; the time from the click to the page drawn is logged.
    ${page: dict}=    Api Get    ${ROUTE}
    Should Be Equal As Integers    ${page}[total]    39006
    Show Fresh    /scholars/judgments
    Enter    scholars-filter    الدارقطني
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element
    ...    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="الدارقطني"]
    ${ms: float}=    Click Al-Daraqutni And Time His First Page    ${page}[verdicts][0]
    Log    From the click on الدارقطني to his first page drawn: ${ms} ms    console=True
    Rows Should Be The Route's Page    ${page}
    Number Should Be    scholars-total    39006
    Element Attribute Value Should Be    ${PAGER} [data-robotframework-id="pager-status"]    data-total    39006
    Element Attribute Value Should Be    ${PAGER} [data-robotframework-id="pager-status"]    data-pages    1951

His Second And Last Pages Are The Route's
    [Documentation]    Page 2 shows verdicts 21 to 40 of the route, the last page (1,951) its last 6.
    Show Al-Daraqutni's Verdicts
    ${second: dict}=    Api Get    ${ROUTE}?offset=20
    Turn To Page    ${PAGER}    2
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${second}
    ${last: dict}=    Api Get    ${ROUTE}?offset=39000
    Should Be Equal As Integers    ${{ len($last["verdicts"]) }}    6
    Turn To Page    ${PAGER}    1951
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${last}
    Number Should Be    scholars-total    39006

The Filter Finds Abu Dawud 1's Verdict With Its Reference And The Route's Count
    [Documentation]    «والصحيح حديث المغيرة» typed: the count is the route's (33), the rows its first page, Abu Dawud
    ...    1's row among them citing «العلل الواردة في الأحاديث النبوية 7/111»; page 2 is the route's.
    Show Al-Daraqutni's Verdicts Filtered
    VAR    ${ref: str}=    ${ABU_DAWUD} [data-robotframework-id="scholars-ref"][data-node="755060"]
    Wait Until Keyword Succeeds    20s    300 ms    Page Should Contain Element    ${ref}
    ${shown: str}=    Get Text    ${ref}
    Should Be Equal    ${shown}    ${AL_ILAL} 7/111
    ${second: dict}=    Api Get    ${ROUTE}?filter=${SAID}&offset=20
    Turn To Page    ${PAGER}    2
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${second}

Clearing The Filter Gives The Total Back
    [Documentation]    The filter cleared, the count is 39,006 again and the rows the route's first page.
    Show Al-Daraqutni's Verdicts Filtered
    ${all: dict}=    Api Get    ${ROUTE}
    Clear Element Text    css:[data-robotframework-id="scholars-row-filter"]
    Press Keys    css:[data-robotframework-id="scholars-row-filter"]    SPACE    BACKSPACE
    Wait Until Keyword Succeeds    20s    300 ms    Number Should Be    scholars-total    39006
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${all}

A Scholar With Few Verdicts Shows Them All On One Page
    [Documentation]    يعقوب بن شيبة (scholar 15082): his 15 verdicts, as the route gives them, and no pager.
    ${page: dict}=    Api Get    /v1/judgments/scholars/15082/verdicts
    Should Be Equal As Integers    ${page}[total]    15
    Show Fresh    /scholars/judgments
    Enter    scholars-filter    يعقوب بن شيبة
    VAR    ${row: str}=    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="يعقوب بن شيبة"]
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    ${row}
    Click Element    ${row}
    Wait Until Keyword Succeeds    20s    300 ms    Number Should Be    scholars-total    15
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${page}
    Page Should Not Contain Element    ${PAGER}

The Page Left Is Shown Again When The Screen Is
    [Documentation]    His second page, the tab on another screen and Back: the second page again, the route's, not
    ...    the first (the page was the screen's own, lost when it was drawn anew).
    Show Al-Daraqutni's Verdicts
    ${second: dict}=    Api Get    ${ROUTE}?offset=20
    Turn To Page    ${PAGER}    2
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${second}
    Show    /settings
    Press    top-back
    Wait Until Keyword Succeeds    30s    300 ms    Number Should Be    scholars-total    39006
    Element Attribute Value Should Be    ${PAGER} [data-robotframework-id="pager-status"]    data-page    2
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${second}


*** Keywords ***
Show Al-Daraqutni's Verdicts
    [Documentation]    The scholars' screen afresh, الدارقطني (scholar 12982) chosen, his first page drawn.
    Show Fresh    /scholars/judgments
    Enter    scholars-filter    الدارقطني
    # the name typed whole first: a row found while it is typed may be drawn again before the click lands
    Wait Until Keyword Succeeds    10s    200 ms    Textfield Value Should Be    css:[data-robotframework-id="scholars-filter"]    الدارقطني
    VAR    ${row: str}=    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="الدارقطني"]
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    ${row}
    Wait Until Keyword Succeeds    5s    300 ms    Click Element    ${row}
    Wait Until Keyword Succeeds    30s    300 ms    Number Should Be    scholars-total    39006
    Wait Until Keyword Succeeds    30s    300 ms    Page Should Contain Element    ${ITEM}

Show Al-Daraqutni's Verdicts Filtered
    [Documentation]    His verdicts filtered by «والصحيح حديث المغيرة»: the route's count (33) and first page drawn.
    Show Al-Daraqutni's Verdicts
    ${found: dict}=    Api Get    ${ROUTE}?filter=${SAID}
    Should Be Equal As Integers    ${found}[total]    33
    Enter    scholars-row-filter    ${SAID}
    Wait Until Keyword Succeeds    20s    300 ms    Number Should Be    scholars-total    33
    Wait Until Keyword Succeeds    20s    300 ms    Rows Should Be The Route's Page    ${found}

Click Al-Daraqutni And Time His First Page
    [Documentation]    Clicks الدارقطني in the list and returns the milliseconds until his first page is drawn: the
    ...    first row is the verdict given (hadith and judgment) and the page holds 20 rows.
    [Arguments]    ${first: dict}
    ${ms: float}=    Execute Async Javascript
    ...    const [hadith, judgment, done] = arguments;
    ...    const a = [...document.querySelectorAll('a[data-robotframework-id="scholars-row"]')]
    ...    .find((x) => x.textContent.trim() === "الدارقطني");
    ...    const t0 = performance.now();
    ...    a.click();
    ...    const drawn = () => {
    ...    const rows = document.querySelectorAll('[data-robotframework-id="scholars-item"]');
    ...    return rows.length === 20 && rows[0].dataset.hadith === String(hadith) && rows[0].dataset.judgment === String(judgment);
    ...    };
    ...    const poll = () => (drawn() ? done(performance.now() - t0) : requestAnimationFrame(poll));
    ...    poll();
    ...    ARGUMENTS    ${first}[hadith_id]    ${first}[judgment_id]
    RETURN    ${ms}

Rows Should Be The Route's Page
    [Documentation]    The rows drawn are the verdicts of the route's page (a VerdictPage), in its order: their
    ...    hadith, judgment and verdict.
    [Arguments]    ${page: dict}
    ${shown: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="scholars-item"]')].map((r) =>
    ...    [Number(r.dataset.hadith), Number(r.dataset.judgment), r.querySelector('.verdict').textContent.replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim()]);
    ${want: list}=    Evaluate
    ...    [[v["hadith_id"], v["judgment_id"], " ".join((v["text"] or "").split())] for v in $page["verdicts"]]
    Should Be Equal    ${shown}    ${want}
