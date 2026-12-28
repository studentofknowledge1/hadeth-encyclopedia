*** Settings ***
Documentation       UI: the scholars screen lists the scholars, their verdicts on hadith, their sayings on narrators and
...                 the terms of criticism as talib-cli gives them.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /scholars/judgments
Suite Teardown      Close The App
Test Setup          Show Fresh    /scholars/judgments
Test Tags           ui    scholars


*** Test Cases ***
The Four Tabs Are There
    FOR    ${id}    IN    judgments    critics    terms    sciences
        Wait For    scholars-tab-${id}
    END

The Scholars Who Judged Hadith Are Listed
    ${scholars}=    Api Get    /v1/judgments/scholars
    Wait For    scholars-list
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    scholars-list    ${scholars}[0][name]

A Scholar Shows His Verdicts As Many As The Cli Gives
    ${page}=    Api Get    /v1/judgments/scholars/44/verdicts
    VAR    ${n}=    ${page}[total]
    Choose Scholar    إبراهيم بن خالد أبو ثور الكلبي
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    scholars-total    ${n}
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-item"]

A Verdict Opens Its Hadith
    Choose Scholar    إبراهيم بن خالد أبو ثور الكلبي
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-item"]
    Click Element    css:[data-robotframework-id="scholars-hadith"]
    Wait For    viewer-screen

The Scholars Can Be Filtered Without Vowels Or Hamza
    [Documentation]    ابراهيم typed without hamza finds the names written إبراهيم: as many as talib-cli's list holds.
    ${scholars}=    Api Get    /v1/judgments/scholars
    ${expected}=    Evaluate    sum(1 for s in $scholars if "ابراهيم" in (s["name"] or "").replace("إ", "ا").replace("أ", "ا"))
    Should Be True    0 < ${expected} < len($scholars)
    Enter    scholars-filter    ابراهيم
    # a page of 50 at most, the pager counting them all when there are more
    Wait Until Keyword Succeeds    10s    300 ms    Paged List Should Hold    scholars-list    scholars-list-pager
    ...    ${expected}
    Text Should Contain    scholars-list    إبراهيم

The Critics Tab Lists The Scholars With Their Sayings
    Show    /scholars/critics
    ${scholars}=    Api Get    /v1/critics/scholars
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    scholars-list    ${scholars}[0][name]

A Critic Shows What He Said About Narrators
    Show    /scholars/critics
    ${scholars}=    Api Get    /v1/critics/scholars
    ${sayings}=    Api Get    /v1/critics/scholars/${scholars}[0][scholar_id]/sayings
    ${n}=    Get Length    ${sayings}
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    scholars-list    ${scholars}[0][name]
    Click Element    css:[data-robotframework-id="scholars-row"]
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    scholars-total    ${n}

A Saying Names Its Narrator And Links To Him
    Show    /scholars/critics
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-row"]
    Click Element    css:[data-robotframework-id="scholars-row"]
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-item"] .who
    Click Element    css:[data-robotframework-id="scholars-item"] .who
    Wait For    narrator-panel

The Terms Of Criticism Are Listed
    Show    /scholars/terms
    ${terms}=    Api Get    /v1/jarh-terms
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    scholars-list    ${terms}[0][text]

A Term Shows The Narrators It Was Said About
    Show    /scholars/terms
    ${pairs}=    Api Get    /v1/jarh-terms/1/narrators
    ${narrators}=    Evaluate    len({p["narrator_id"] for p in $pairs})
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-row"]
    Click Element    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="ثقة"]
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    scholars-total    ${narrators}
    # the names are read 50 a page, the pager under them counting them all
    Wait Until Keyword Succeeds    15s    500 ms    Count Of Items Should Be    ${{ min(50, $narrators) }}
    Element Attribute Value Should Be    css:[data-robotframework-id="scholars-pager"] [data-robotframework-id="pager-status"]
    ...    data-total    ${narrators}
    Wait Until Keyword Succeeds    15s    500 ms    Turn To Page    css:[data-robotframework-id="scholars-pager"]    2
    Wait Until Keyword Succeeds    15s    500 ms    Count Of Items Should Be    50

A Scholar Of The Sciences Shows As Many Sayings As The Cli Gives
    Show    /scholars/sciences
    ${scholars}=    Api Get    /v1/topics/scholars
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-row"]
    Click Element    css:[data-robotframework-id="scholars-row"]
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    scholars-total    ${scholars}[0][sayings]


*** Keywords ***
Count Of Items Should Be
    [Documentation]    How many items the main panel draws.
    [Arguments]    ${expected: int}
    ${n}=    Count Of    scholars-item
    Should Be Equal As Integers    ${n}    ${expected}

Choose Scholar
    [Documentation]    Click the scholar with the given name in the list.
    [Arguments]    ${name: str}
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element
    ...    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="${name}"]
    Click Element    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="${name}"]
