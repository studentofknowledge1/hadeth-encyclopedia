*** Settings ***
Documentation       UI: a text opened from a search is printed as the book has it: without the bar of
...                 the results over it and without the yellow of the words searched. The print's rules are drawn on the
...                 screen (Colours.py): no window of the system's is opened.
Library             ../../resources/libraries/Colours.py
Resource            ../../resources/search-ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Tags           ui    search


*** Test Cases ***
The Printed Text Has No Results Bar And No Marks
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest
    Enter    search-text    اطلبوا العلم ولو بالصين
    Press    search-run
    Wait For    search-hit
    Press    search-hit
    Wait For    viewer-results
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-content"] mark    timeout=10s
    ${marked}=    Ground Of The First Mark
    Should Not Be Equal    ${marked}    rgba(0, 0, 0, 0)    no word is marked on the screen
    Draw As Printed
    Element Should Not Be Visible    css:[data-robotframework-id="viewer-results"]
    ${printed}=    Ground Of The First Mark
    Should Be Equal    ${printed}    rgba(0, 0, 0, 0)
    Element Should Be Visible    css:[data-robotframework-id="viewer-content"]
    Capture Page Screenshot    search-printed.png


*** Keywords ***
Ground Of The First Mark
    [Documentation]    The colour under the first word marked in the text.
    ${colour: str}=    Execute Javascript
    ...    const m = document.querySelector('[data-robotframework-id="viewer-content"] mark');
    ...    return getComputedStyle(m).backgroundColor;
    RETURN    ${colour}
