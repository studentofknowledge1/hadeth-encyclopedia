*** Settings ***
Documentation       UI: التخريج finds a hadith by its book and number, and shows the groups, members and additions of it as
...                 talib-cli gives them. The tree the members are drawn in: matn-tree-ui.robot.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /takhreej
Suite Teardown      Close The App
Test Setup          Show Fresh    /takhreej
Test Tags           ui    takhreej


*** Test Cases ***
Show Is Disabled Until A Number Is Typed
    Id Should Be Disabled    takhreej-show

A Text That Is Not A Number Keeps Show Disabled
    Enter    takhreej-hadith    abc
    Id Should Be Disabled    takhreej-show

A Number Without A Book Keeps Show Disabled
    Enter    takhreej-hadith    2
    Id Should Be Disabled    takhreej-show

A Book And A Number Enable Show
    Choose Option    takhreej-book    صحيح البخاري
    Enter    takhreej-hadith    2
    Id Should Be Enabled    takhreej-show

The Arabic Digits ٠١٢٣ Are Understood
    Choose Option    takhreej-book    صحيح البخاري
    Enter    takhreej-hadith    ٢
    Id Should Be Enabled    takhreej-show

Show Goes To The Hadith's Address
    ${ids}=    Api Get    /v1/hadith/numbered?kind=2&token=2&book=1
    Choose Option    takhreej-book    صحيح البخاري
    Enter    takhreej-hadith    2
    Press    takhreej-show
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/takhreej/${ids}[0]

A Number That Does Not Exist Is Reported
    Choose Option    takhreej-book    صحيح البخاري
    Enter    takhreej-hadith    99999999
    Press    takhreej-show
    Wait Until Page Contains    لا حديث بهذا الرقم

The Groups Of The Hadith Are Listed Once Each
    [Documentation]    A hadith of three groups: a button for all of them, then one for each with its distinct members
    ...    counted, the largest first. The one group of 122877, which the data lists twice, is not a choice: no button.
    Show    /takhreej/148001
    ${groups}=    Api Get    /v1/hadith/148001/takhreej-groups
    VAR    @{counts}=    @{EMPTY}
    VAR    @{all}=    @{EMPTY}
    FOR    ${g}    IN    @{{ list(dict.fromkeys($groups)) }}
        ${m}=    Api Get    /v1/takhreej-groups/${g}/hadith
        ${distinct}=    Evaluate    len(set($m))
        Append To List    ${counts}    ${distinct}
        VAR    @{all}=    @{all}    @{m}
    END
    Wait Until Keyword Succeeds    15s    500 ms    Count Should Be    takhreej-group    ${{ len($counts) + 1 }}
    ${values}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="takhreej-group"]')].map((e) => Number(e.dataset.value))
    Should Be Equal    ${values}    ${{ [len(set($all))] + sorted($counts, reverse=True) }}
    Show    /takhreej/122877
    Wait For    takhreej-matn
    Page Should Not Contain Element    css:[data-robotframework-id="takhreej-group"]

The Members Are The Distinct Hadiths Of The Groups
    [Documentation]    Each distinct member of its groups is a text of the tree, all of them, no pages to turn.
    Show    /takhreej/122877
    ${groups}=    Api Get    /v1/hadith/122877/takhreej-groups
    VAR    @{all}=    @{EMPTY}
    FOR    ${g}    IN    @{{ list(dict.fromkeys($groups)) }}
        ${m}=    Api Get    /v1/takhreej-groups/${g}/hadith
        VAR    @{all}=    @{all}    @{m}
    END
    Wait Until Keyword Succeeds    15s    500 ms    Count Should Be    takhreej-text    ${{ len(set($all)) }}
    Number Should Be    takhreej-count    ${{ len(set($all)) }}

The Comparison Count Is The Cli's
    Show    /takhreej/122877
    ${c}=    Api Get    /v1/matn-comparisons/122877
    ${n}=    Get Length    ${c}
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    takhreej-comparisons    ${n}

The Current Hadith Is Linked
    Show    /takhreej/122877
    Wait For    takhreej-current
    Click Element    css:[data-robotframework-id="takhreej-current"]
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/122877

A Member Opens In The Viewer
    Show    /takhreej/122877
    Wait For    takhreej-member
    ${href}=    Get Element Attribute    css:[data-robotframework-id="takhreej-member"]    href
    Click Element    css:[data-robotframework-id="takhreej-member"]
    Wait For    viewer-screen
    ${node}=    Evaluate    $href.split("#")[1]
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#${node}

An Unknown Hadith Shows The Prompt, Not A Hadith
    Show    /takhreej/999999999
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    takhreej-screen    اختر كتابًا وأدخل رقم حديث
    Wait For Absent    takhreej-current
    Page Should Not Contain Element    css:[data-robotframework-id="app-error"]

The Additions Are Listed When The Hadith Has Some
    ${add}=    Api Get    /v1/hadith/122877/additions
    ${n}=    Get Length    ${add}
    Should Be True    ${n} > 0    122877 has additions (talib-cli)
    Show    /takhreej/122877
    Press    takhreej-view-additions
    # a page of 50 at most, the pager under them counting them all
    ${distinct}=    Evaluate    len(set($add))
    Wait Until Keyword Succeeds    15s    500 ms    Additions Shown Should Be    ${{ min($distinct, 50) }}
    IF    ${distinct} > 50
        Element Attribute Value Should Be
        ...    css:[data-robotframework-id="takhreej-additions-pager"] [data-robotframework-id="pager-status"]
        ...    data-total    ${distinct}
        Wait Until Keyword Succeeds    15s    500 ms    Turn To Page    css:[data-robotframework-id="takhreej-additions-pager"]    2
        Wait Until Keyword Succeeds    15s    500 ms    Additions Shown Should Be    ${{ min($distinct - 50, 50) }}
    END


*** Keywords ***
Additions Shown Should Be
    [Documentation]    The additions list holds that many hadiths.
    [Arguments]    ${expected: int}
    ${n: int}=    Items Inside    takhreej-additions
    Should Be Equal As Integers    ${n}    ${expected}
