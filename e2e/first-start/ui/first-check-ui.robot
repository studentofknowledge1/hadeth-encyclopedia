*** Settings ***
Documentation       UI: the one check for updates that the program makes by itself, on the first start, once the data is
...                 prepared: a newer version is shown in the dialog of «التحقق من التحديثات», and not again at the next
...                 start; a check that fails shows nothing. The start is held on its first screen by a disk too full
...                 (TALIB_FREE_FILE, set by run-ui.sh) while GitHub is stood in for in the page, and the mark of a check
...                 made, which run-ui.sh puts in the profile, is taken away. Run it apart, as first-start-ui.robot, with
...                 TALIB_PACKED set: TALIB_PACKED=<packed dir> e2e/run-ui.sh first-start/ui/first-check-ui.robot.
...                 Without it, it is skipped.
Resource            ../../resources/ui.resource
Resource            ../../resources/updates.resource
Suite Setup         Skip Without Packed Data
Suite Teardown      Close The App
Test Teardown       Close The App
Test Tags           ui    first-start    slow    not-windows


*** Test Cases ***
A First Start Whose Check Fails Shows Nothing
    Start For The First Time    NONE
    Wait Until Keyword Succeeds    30s    200 ms    The Check Is Made
    GitHub Was Asked    1
    Sleep    2s    a dialog would be drawn by now
    Nothing Is Said
    Remove Directory    %{TALIB_CONTENT_DIR}    recursive=True

A First Start With A Newer Version Shows It Once
    ${releases}=    Releases    98.0.1
    Start For The First Time    ${releases}
    Wait For    update-newer
    Page Should Not Contain Element    css:[data-robotframework-id="setup-screen"]
    Text Should Contain    update-newer    98.0.1
    GitHub Was Asked    1
    Capture Page Screenshot    first-check-newer.png
    Press Keys    None    ESCAPE
    Wait For Absent    update
    The Check Is Made
    Close The App
    Open The App
    Wait For    books-screen
    Sleep    5s    the check would have begun, and its request would be in the page's list
    The Check Is Made
    ${asked}=    Execute Javascript
    ...    return performance.getEntriesByType("resource").filter((r) => r.name.includes("github")).length
    Should Be Equal As Integers    ${asked}    0
    Nothing Is Said


*** Keywords ***
Skip Without Packed Data
    [Documentation]    The first start needs packed data (talib-cli pack).
    ${packed: str}=    Get Environment Variable    TALIB_PACKED    ${EMPTY}
    Skip If    not $packed    TALIB_PACKED is not set: the first start needs packed data (talib-cli pack)

Start For The First Time
    [Documentation]    The app started without its data, in a profile that never asked; GitHub answers with the releases
    ...    given, or not at all (NONE). It asks nothing until the data is prepared.
    [Arguments]    ${releases: str}
    Create File    %{TALIB_FREE_FILE}    1
    Open The App
    Wait For    setup-room
    GitHub Answers    ${releases}
    Execute Javascript    localStorage.removeItem("talib.updateAsked")
    Remove File    %{TALIB_FREE_FILE}
    Press    setup-retry
    Wait For    setup-progress
    GitHub Was Asked    0
    Wait Until Page Does Not Contain Element    css:[data-robotframework-id="setup-screen"]    timeout=5 min

The Check Is Made
    [Documentation]    The mark of it is in the profile.
    ${mark}=    Execute Javascript    return localStorage.getItem("talib.updateAsked")
    Should Be Equal    ${mark}    1

Nothing Is Said
    [Documentation]    No dialog, no error.
    FOR    ${id}    IN    update    app-error    app-notice
        Page Should Not Contain Element    css:[data-robotframework-id="${id}"]
    END
