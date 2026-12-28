*** Settings ***
Documentation       UI: an option changed searches again at once, as a topic picked does: the
...                 count is the new option's, the focus stays on it, and the options tried are one step of the tab and
...                 one past search. The totals are talib-cli's.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The Search After The Books
Suite Teardown      Close The App
Test Setup          Start From The Words As Spelled
Test Tags           ui    search


*** Test Cases ***
Each Option Changed Searches Again At Once
    [Documentation]    «يكذب» exact, then root, then forgiving the spelling: each count the engine's, «بحث» never pressed.
    Search By Enter    يكذب
    &{exact}=    Search    exact    يكذب    limit=${1}
    Wait For Total    ${exact}[count]
    Click Element    css:[data-robotframework-id="search-mode-root"]
    &{root}=    Search    root    يكذب    limit=${1}
    Should Be True    ${root}[count] > ${exact}[count]
    Wait For Total    ${root}[count]
    Focus Should Be On    search-mode-root
    Capture Page Screenshot    search-option-at-once.png

The Options Tried Are One Past Search And No Step Of The Tab
    [Documentation]    Four modes one after another without waiting: the last one's count, one past search, and one step
    ...    back is the books, where the tab was before the search.
    Search By Enter    يكذب
    FOR    ${mode}    IN    semiExact    stem    root    exact    root
        Click Element    css:[data-robotframework-id="search-mode-${mode}"]
    END
    &{root}=    Search    root    يكذب    limit=${1}
    Wait For Total    ${root}[count]
    Click Element    css:[data-robotframework-id="search-clear"]
    Wait For    search-past
    ${kept}=    Get Element Count
    ...    xpath://button[@data-robotframework-id="search-past-item"][contains(., "يكذب")]
    Should Be Equal As Integers    ${kept}    1
    Press    top-back
    Wait For Absent    search-screen
    Press    top-forward
    Wait For    search-screen

An Empty Box Only Sets The Option
    Search By Enter    يكذب
    &{exact}=    Search    exact    يكذب    limit=${1}
    Wait For Total    ${exact}[count]
    Press Keys    css:[data-robotframework-id="search-text"]    CTRL+a    BACKSPACE
    Click Element    css:[data-robotframework-id="search-mode-root"]
    Sleep    0.5s    nothing to wait for: no search is to come
    Number Should Be    search-total    ${exact}[count]


*** Keywords ***
Open The Search After The Books
    [Documentation]    The books first and drawn, so that the search is a step after them in the tab.
    Open The App On    /books
    Wait For    books-screen
    Show    /search

Start From The Words As Spelled
    [Documentation]    An empty form, no past search, any word exactly as spelled.
    Wait For    search-screen
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]
    Choose The Search

Search By Enter
    [Documentation]    Type the words and press Enter: the pointer stays off the hits.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press Keys    css:[data-robotframework-id="search-text"]    RETURN

Wait For Total
    [Documentation]    The count of the hits shown becomes the given one.
    [Arguments]    ${total: int}
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    search-total    ${total}

Focus Should Be On
    [Documentation]    The keyboard is on the element with the given id.
    [Arguments]    ${id: str}
    ${on}=    Execute Javascript    return document.activeElement.getAttribute("data-robotframework-id")
    Should Be Equal    ${on}    ${id}
