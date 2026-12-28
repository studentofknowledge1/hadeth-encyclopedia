*** Settings ***
Documentation       UI: Escape empties a list's filter box, as the
...                 pickers of بحث نصي do; the list goes back to its start, as a box emptied by hand does.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    shell


*** Test Cases ***
Escape Empties The Narrators' Box And The List Starts Again
    Show Fresh    /narrators
    # the count is 0 until the list is read
    Wait For    narrators-row
    ${all}=    Number Of    narrators-count
    Enter    narrators-filter    سليمان بن
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Differ    narrators-count    ${all}
    Press Keys    css:[data-robotframework-id="narrators-filter"]    ESCAPE
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    narrators-count    ${all}
    ${v: str}=    Value Of    narrators-filter
    Should Be Empty    ${v}
    Capture Page Screenshot    escape-clears-narrators.png

Escape Empties The Books' And The Scholars' Boxes
    [Template]    Escape Should Empty
    /books    books-filter    البخاري
    /scholars    scholars-filter    ابن


*** Keywords ***
Escape Should Empty
    [Documentation]    Text typed in the screen's box, then Escape: the box is empty and keeps the cursor.
    [Arguments]    ${path: str}    ${box: str}    ${text: str}
    Show Fresh    ${path}
    Enter    ${box}    ${text}
    Press Keys    css:[data-robotframework-id="${box}"]    ESCAPE
    Wait Until Keyword Succeeds    5s    200 ms    Value Should Be Empty    ${box}
    ${focused}=    Execute Javascript    return document.activeElement.dataset.robotframeworkId
    Should Be Equal    ${focused}    ${box}

Value Should Be Empty
    [Documentation]    The box's value is empty.
    [Arguments]    ${box: str}
    ${v: str}=    Value Of    ${box}
    Should Be Empty    ${v}

Count Should Differ
    [Documentation]    The number shown by the element is not the given one.
    [Arguments]    ${id: str}    ${other: str}
    ${n}=    Number Of    ${id}
    Should Not Be Equal As Strings    ${n}    ${other}
