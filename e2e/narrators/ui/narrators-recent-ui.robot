*** Settings ***
Documentation       UI: the narrators opened last offered above قائمة الرواة's list while its filter is empty, as «تابع
...                 القراءة» offers the texts read lately, each opened again by a click, kept from one start of the page
...                 to the next.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
${ITEM}         (//*[@data-robotframework-id="narrators-recent-item"])


*** Test Cases ***
The Narrators Opened Last Are Opened Again By A Click
    [Documentation]    Three narrators opened, none before them: the list offers the two before the one shown, the last first, and
    ...    the same after the page is loaded again; one clicked is shown; a filter typed hides them.
    # the narrators the suites before opened are in the same storage
    Execute Javascript    localStorage.removeItem("talib.narrators"); location.reload();
    Wait For    narrators-filter
    FOR    ${id}    IN    1352    6931    1
        Show    /narrator/${id}
        Wait Until Keyword Succeeds    10s    200 ms    Kept First Should Be    ${id}
    END
    Use Latin Digits
    Show Fresh    /narrator/1
    Wait For    narrators-recent
    Count Should Be    narrators-recent-item    2
    First Offered Should Be    6931
    Capture Page Screenshot    narrators-recent.png
    Click Element    xpath:${ITEM}\[2]
    Wait Until Keyword Succeeds    10s    200 ms    Location Hash Should Be    \#/narrator/1352
    First Offered Should Be    1
    Enter    narrators-filter    سليمان
    Wait For Absent    narrators-recent


*** Keywords ***
First Offered Should Be
    [Documentation]    The first narrator offered is the one with the given id.
    [Arguments]    ${id: str}
    ${href: str}=    Get Element Attribute    xpath:${ITEM}\[1]    href
    Should End With    ${href}    \#/narrator/${id}

Kept First Should Be
    [Documentation]    The narrator kept first in the webview's storage is the one with the given id.
    [Arguments]    ${id: str}
    ${first: str}=    Execute Javascript    return String(JSON.parse(localStorage.getItem("talib.narrators") ?? "[]")[0]?.id)
    Should Be Equal As Strings    ${first}    ${id}
