*** Settings ***
Documentation       UI: the lists keep what the person did when they come back from an item opened in another tab: the
...                 item picked, the filter as typed, and the item opened last marked by its border.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/subjects.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Setup          One Tab On    /subjects
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    reference    scholars


*** Variables ***
${TEXT}         (//a[@data-robotframework-id="nodes-item"])[2]
${VERDICT}      (//a[@data-robotframework-id="scholars-hadith"])[2]
${FIRST}        (//a[@data-robotframework-id="nodes-item"])[1]


*** Test Cases ***
A Topic's Hadith Opened Is Marked And The Topic Kept
    [Documentation]    A topic picked, its second hadith opened in a new tab: back on the first tab, the topic is still
    ...    picked, its hadith listed and the one opened marked; screenshots in the three themes.
    Open The Card Of    68
    ${topic}=    Text Of    subjects-title
    Wait Until Element Is Visible    xpath:${TEXT}    timeout=10s
    Open In A Tab And Come Back    xpath:${TEXT}    subjects-screen
    Wait Until Element Is Visible    xpath:${TEXT}    timeout=10s
    Text Should Be    subjects-title    ${topic}
    Marks Should Be    nodes-item    ${{ [False, True, False] }}
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    reference-opened-${theme}.png
    END

An Index's Filter Is Kept And Emptied Goes Back To The Start
    [Documentation]    The filter typed in an index and the item chosen stay after a text opened from it; emptied, the
    ...    index's first page shows.
    Show    /reference/indexes
    Enter    reference-filter    الحمد
    Wait Until Keyword Succeeds    10s    300 ms    Click Element    css:[data-robotframework-id="reference-items"] li a
    Wait Until Element Is Visible    xpath:${FIRST}    timeout=10s
    Open In A Tab And Come Back    xpath:${FIRST}    reference-screen
    ${v: str}=    Value Of    reference-filter
    Should Be Equal    ${v}    الحمد
    Wait Until Element Is Visible    xpath:${FIRST}    timeout=10s
    Marks Should Be    nodes-item    ${{ [True] }}
    Press Keys    css:[data-robotframework-id="reference-filter"]    CTRL+a    BACKSPACE
    ${top}=    Execute Javascript    return document.querySelector('[data-robotframework-id="reference-items"]').scrollTop
    Should Be Equal As Integers    ${top}    0

A Scholar's Filter, Pick And Hadith Opened Are Kept
    Show    /scholars/judgments
    Enter    scholars-filter    الدارقطني
    Wait Until Keyword Succeeds    10s    300 ms    Click Element    css:[data-robotframework-id="scholars-row"]
    Wait Until Element Is Visible    xpath:${VERDICT}    timeout=10s
    Open In A Tab And Come Back    xpath:${VERDICT}    scholars-screen
    ${v: str}=    Value Of    scholars-filter
    Should Be Equal    ${v}    الدارقطني
    Wait Until Element Is Visible    xpath:${VERDICT}    timeout=10s
    Element Attribute Value Should Be    css:[data-robotframework-id="scholars-row"]    class    on
    Marks Should Be    scholars-item    ${{ [False, True, False] }}
    Capture Page Screenshot    scholars-opened.png


*** Keywords ***
One Tab On
    [Documentation]    The first tab alone, on a screen shown afresh.
    [Arguments]    ${hash: str}
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    ${hash}

Open In A Tab And Come Back
    [Documentation]    Clicks the item (it opens in a new tab), then shows the first tab again.
    [Arguments]    ${item: str}    ${screen: str}
    Click Element    ${item}
    Wait For    viewer-screen
    Press    tab-0-show
    Wait For    ${screen}
    Mouse Over    css:.page-head h2

Marks Should Be
    [Documentation]    Which of the first items with this id have the mark of the one opened last.
    [Arguments]    ${id: str}    ${expected: list}
    ${marked}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${id}"]')].map((a) => a.classList.contains('opened'));
    Should Be Equal    ${marked}[:${{ len($expected) }}]    ${expected}
