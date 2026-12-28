*** Settings ***
Documentation       UI: after a click on a tab the arrows are the text's: the left one goes to
...                 the next hadith and not to the next tab, after the tab's close button and Ctrl+Tab too. One who
...                 came to the tabs by the keyboard moves between them, and an arrow in a box or in a row of choices
...                 leaves the hadith as it is.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search/الصلاة
Suite Teardown      Close The App
Test Setup          Two Hadiths In Two Tabs
Test Tags           ui    shell    hadith


*** Test Cases ***
The Left Arrow After A Click On A Tab Goes To The Next Hadith
    Press    tab-1-show
    Arrow Goes To The Next Hadith    1

The Left Arrow After A Tab Is Closed Goes To The Next Hadith
    [Documentation]    The second tab closed by its button: the arrow goes on in the text of the one shown then.
    Press    tab-2-close
    Count Of Tabs Should Be    ${2}
    Arrow Goes To The Next Hadith    1

The Left Arrow After Ctrl Tab Goes To The Next Hadith
    [Documentation]    A click, then the tab before by its keys: the arrow is still the text's.
    Press    tab-2-show
    Press Keys    None    CTRL+PAGE_UP
    Active Tab Should Be    1
    Arrow Goes To The Next Hadith    1

The Keyboard Moves Between The Tabs
    [Documentation]    The focus put on the tab by the keyboard: the arrow shows the other tab, and Enter keeps the
    ...    focus there, so the next arrow goes back.
    Execute Javascript    document.querySelector('[data-robotframework-id="tab-1-show"]').focus();
    Press Keys    None    RETURN
    Active Tab Should Be    1
    Press Keys    None    ARROW_LEFT
    Active Tab Should Be    2
    Press Keys    None    ARROW_RIGHT
    Active Tab Should Be    1

An Arrow In A Box Or In A Row Of Choices Leaves The Hadith
    [Documentation]    The arrow typed in the reader's box, then on the choice «حديث / صفحة» beside it.
    Press    tab-1-show
    ${place: str}=    Execute Javascript    return location.hash;
    Show The Contents
    Enter    viewer-search    متن
    Press Keys    None    ARROW_LEFT    ARROW_RIGHT
    Location Hash Should Be    ${place}
    Press    viewer-jump-page
    Press Keys    None    ARROW_RIGHT
    Location Hash Should Be    ${place}


*** Keywords ***
Two Hadiths In Two Tabs
    [Documentation]    A search in the home tab and, after it, its first two hits, each in its tab.
    ${tabs: int}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    FOR    ${i}    IN RANGE    2
        Press    tab-0-show
        Wait For    search-hit
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="search-hit"]')[${i}].click()
        Wait For    viewer-content
    END
    Count Of Tabs Should Be    ${3}

Active Tab Should Be
    [Documentation]    The tab of this place in the bar is the one shown.
    [Arguments]    ${at: int}
    Wait Until Element Is Visible    css:[data-robotframework-id="tab-${at}-show"][aria-selected="true"]
    ...    timeout=10s

Arrow Goes To The Next Hadith
    [Documentation]    The left arrow: another text in the same tab, the tab of this place still shown.
    [Arguments]    ${at: int}
    Active Tab Should Be    ${at}
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-content"]    timeout=10s
    ${place: str}=    Execute Javascript    return location.hash;
    Press Keys    None    ARROW_LEFT
    Wait For Condition    return location.hash !== "${place}" && location.hash.startsWith("#/node/")    timeout=10s
    Active Tab Should Be    ${at}
