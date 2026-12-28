*** Settings ***
Documentation       UI: بحث نصي is one line, a box, «بحث» and «خيارات», and the rest opens in place (as few
...                 things on the page as possible, and no task longer than before). What is not usual stays in view
...                 when «خيارات» is closed: nothing narrows the results unseen, nor what was kept from an earlier
...                 start. «خيارات» stands as it was left, from one start to the next.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Start As A New Person
Suite Teardown      Forget The Options And Close
Test Setup          The Closed Form
Test Tags           ui    search


*** Test Cases ***
Before A Search The Page Is A Box And Two Buttons
    [Setup]    An Empty Form
    ${shown: list}=    Controls Of The Page
    Should Be Equal    ${shown}    ${{ ["search-text", "search-run", "search-options-toggle"] }}
    Focus Should Be On    search-text

The Results Begin Under The Line Of The Search
    [Documentation]    At 1280x800 the first result began at 479 px, three fifths down the page; and at 1024x600 a phrase of
    ...    no text («النظافة من الايمان») showed none at all.
    [Setup]    An Empty Form
    Search By Enter    الدين النصيحة
    First Hit Should Begin Above    330
    Set Window Size    1024    600
    Show Fresh    /search
    Press    search-clear
    Search By Enter    النظافة من الايمان
    Wait For    search-topic-offered
    First Hit Should Begin Above    460
    Capture Page Screenshot    search-simple-small.png
    [Teardown]    Set Window Size    1280    800

The Options Open In Place And The Search Stays
    Search By Enter    الدين النصيحة
    ${total: str}=    Text Of    search-total
    Press    search-options-toggle
    Wait For    search-options
    Capture Page Screenshot    search-simple-open.png
    Text Should Be    search-total    ${total}
    Press    search-options-toggle
    Wait For Absent    search-options

What Is Not Usual Is Seen With The Options Closed
    [Documentation]    «الجذر» chosen: its chip stands under the box, open or closed; its cross searches as usual again.
    Search By Enter    السواك
    ${usual: str}=    Text Of    search-total
    Press    search-options-toggle
    Press    search-mode-root
    Wait For    search-chip-mode
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Not Be    search-total    ${usual}
    Press    search-options-toggle
    Wait For Absent    search-options
    Text Should Contain    search-chip-mode    المطابقة: الجذر
    Capture Page Screenshot    search-simple-chip.png
    Press    search-chip-mode-drop
    Wait For Absent    search-chip-mode
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    search-total    ${usual}

What Was Kept From An Earlier Start Is Seen Before Any Search
    [Documentation]    A matching, a choice of words and the spelling kept, «خيارات» closed: a chip each, at the start.
    Start With The Options Kept    mode=root    combine=phrase    misspell=${False}    open=${False}
    Wait For    search-chip-mode
    Text Should Contain    search-chip-mode    الجذر
    Text Should Contain    search-chip-combine    عبارة
    Wait For    search-chip-misspell
    Count Should Be    search-options    0
    Capture Page Screenshot    search-simple-kept.png

The Options Stand As They Were Left
    Press    search-options-toggle
    Wait For    search-options
    Close The App
    Open The App On    /search
    Wait For    search-options
    Press    search-options-toggle
    Wait For Absent    search-options
    Close The App
    Open The App On    /search
    Wait For    search-run
    Count Should Be    search-options    0

Who Had An Option Before Finds Them Open
    [Documentation]    The record of the version before, which knew no «خيارات»: open with «الجذر» kept, closed with the usual.
    Start With The Options Kept    mode=root
    Wait For    search-options
    Start With The Options Kept    mode=exact
    Wait For    search-run
    Count Should Be    search-options    0


*** Keywords ***
Start As A New Person
    [Documentation]    The app started with no option and no search kept, whatever the suites before have left.
    Open The App On    /search
    Execute Javascript    localStorage.removeItem("talib.searches"); localStorage.removeItem("talib.searchOptions")
    Close The App
    Open The App On    /search

The Closed Form
    [Documentation]    An empty form with the usual options, «خيارات» closed.
    An Empty Form
    Choose The Search    exact    nearest    ${True}
    Close The Search Options
    Click Element    css:[data-robotframework-id="search-text"]

An Empty Form
    [Documentation]    The form with nothing in it, its options as they are (at the first start the usual ones).
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Press    search-clear
    Click Element    css:[data-robotframework-id="search-text"]

Start With The Options Kept
    [Documentation]    The app started again with the options as an earlier start kept them, no search kept.
    [Arguments]    &{options: Any}
    VAR    &{usual}=    mode=exact    combine=nearest    misspell=${True}    scope=${None}    under=${True}    v=${2}
    Execute Javascript    localStorage.removeItem("talib.searches");
    ...    localStorage.setItem("talib.searchOptions", JSON.stringify(arguments[0]))
    ...    ARGUMENTS    ${{ {**$usual, **$options} }}
    Close The App
    Open The App On    /search
    Wait For Absent    search-unavailable

Controls Of The Page
    [Documentation]    What can be clicked or typed in on the page, what was searched before aside.
    ${ids: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-screen"] :is(button, input, select, a)')]
    ...    .filter((e) => e.offsetParent !== null && !e.closest('[data-robotframework-id="search-past"]'))
    ...    .map((e) => e.dataset.robotframeworkId ?? e.textContent.trim());
    RETURN    ${ids}

Search By Enter
    [Documentation]    The words typed, then Enter, and the hits waited for.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press Keys    css:[data-robotframework-id="search-text"]    RETURN
    Wait For    search-hit

First Hit Should Begin Above
    [Documentation]    The first result begins in the window above the height given.
    [Arguments]    ${px: int}
    ${top: float}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-hit"]').getBoundingClientRect().top;
    Should Be True    ${top} < ${px}    the first result begins at ${top}

Focus Should Be On
    [Documentation]    The element with the id has the keyboard.
    [Arguments]    ${id: str}
    ${on: str}=    Execute Javascript    return document.activeElement.dataset.robotframeworkId ?? ""
    Should Be Equal    ${on}    ${id}
