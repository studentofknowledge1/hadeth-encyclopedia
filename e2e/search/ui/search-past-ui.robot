*** Settings ***
Documentation       UI: the phrases searched last offered again on بحث نصي's empty form, each with its options:
...                 a click searches it again, with the topics and narrators it had.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Tags           ui    search


*** Variables ***
${PAST}         (//*[@data-robotframework-id="search-past-item"])
${OPTION}       (//*[@data-robotframework-id="search-narrator-option"])


*** Test Cases ***
A Phrase Searched Before Is Searched Again By A Click
    [Documentation]    «الصلاة» by root, then «الزكاة» exactly: the form cleared offers «الزكاة» first; «الصلاة» clicked
    ...    is searched by root again, to the same total.
    Clear The Search
    Enter    search-text    الصلاة
    Press    search-mode-root
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Element Should Be Visible    css:[data-robotframework-id="search-total"]
    ${total}=    Number Of    search-total
    Enter    search-text    الزكاة
    Press    search-mode-exact
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Not Be    search-total    ${total}
    Clear The Search
    Wait For    search-past
    Capture Page Screenshot    search-past.png
    Element Text Should Be    xpath:${PAST}\[1]    الزكاة
    Element Should Contain    xpath:${PAST}\[2]    المطابقة: الجذر
    Click Element    xpath:${PAST}\[2]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${total}
    Element Attribute Value Should Be    css:[data-robotframework-id="search-mode-root"]    aria-checked    true

A Past Search Keeps Its Topic And Narrator
    [Documentation]    Narrator 2599 (سليمان بن زياد) and the topic الفقه, no words: 15 hits (search-narrator-ui).
    ...    The form cleared offers it first, its phrase empty, the two as tags; clicked, both are criteria again: 15.
    Clear The Search
    Enter    search-narrator-find    سليمان بن زياد
    Wait Until Element Is Visible    xpath:${OPTION}\[1]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-narrator-find"]    ENTER
    Enter    search-topic-find    الفقه
    Wait Until Element Is Visible    css:[data-robotframework-id="search-topic-option"]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    15
    Clear The Search
    Wait For    search-past
    Element Should Contain    xpath:${PAST}\[1]    الفقه
    Element Should Contain    xpath:${PAST}\[1]    سليمان بن زياد
    # by root, as the last words were: with no words that says nothing
    Element Should Not Contain    xpath:${PAST}\[1]    الجذر
    Capture Page Screenshot    search-past-criteria.png
    Click Element    xpath:${PAST}\[1]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    15
    Text Should Contain    search-narrator    سليمان بن زياد

A Past Search Keeps Its Other Phrases And Its Books
    [Documentation]    «الصلاة» with «الزكاة» («وفيه أيضًا») in the two Sahihs: the past search was «الصلاة» alone, in all
    ...    the books. Its line says both now, and a click brings both back, to the same total.
    ${both: int}=    Search Prayer With Zakat In The Two Sahihs
    Press    search-clear
    Press    search-books-clear
    Wait For    search-past
    Element Should Contain    xpath:${PAST}\[1]    الصلاة
    Text Should Be    search-past-also    وفيه: الزكاة
    Text Should Be    search-past-place    في الصحيحين
    Screenshot In Theme    light    search-past-phrases-light.png
    Screenshot In Theme    dark    search-past-phrases-dark.png
    Click Element    xpath:${PAST}\[1]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${both}
    Text Should Contain    search-criteria    وفيه: الزكاة
    Text Should Be    search-books    في الصحيحين
    [Teardown]    Run Keywords    Press    search-books-clear
    ...    AND    Execute Javascript    document.documentElement.dataset.theme = "light"

A Search Kept By An Older Version Still Opens
    [Documentation]    One kept without a word of other phrases or books: it is there after a start, and is searched.
    ${total: int}=    Total Of    root    السواك    nearest    exclude=${{ [{"mode": "root", "combine": "phrase", "misspell": True, "text": "الوضوء"}] }}
    Execute Javascript
    ...    localStorage.setItem("talib.searches", JSON.stringify([{ text: "السواك", mode: "root", combine: "nearest",
    ...    misspell: true, excluded: [{ text: "الوضوء", any: false }] }]));
    Close The App
    Open The App On    /search
    Wait For Absent    search-unavailable
    Wait For    search-past
    Count Should Be    search-past-item    1
    Press    search-past-item
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${total}
    Text Should Contain    search-criteria    دون: الوضوء


*** Keywords ***
Open With The Usual Options
    [Documentation]    The search screen as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest    ${True}

Search Prayer With Zakat In The Two Sahihs
    [Documentation]    «الصلاة», «وفيه أيضًا» «الزكاة», in «الصحيحان»: how many the search route gives, and the page shows.
    ${both: int}=    Total Of    exact    الصلاة    nearest    book_ids=${{ [1, 2] }}
    ...    extra=${{ [{"mode": "exact", "combine": "nearest", "misspell": True, "text": "الزكاة"}] }}
    Clear The Search
    Press    search-mode-exact
    Enter    search-text    الصلاة
    Search Also    الزكاة
    Search In    الصحيحان    في الصحيحين
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${both}
    RETURN    ${both}

Clear The Search
    [Documentation]    The search's form and hits cleared.
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]
    Open The Search Options

Number Should Not Be
    [Documentation]    The number shown by the element is not the given one.
    [Arguments]    ${id: str}    ${other: int}
    ${n}=    Number Of    ${id}
    Should Not Be Equal As Integers    ${n}    ${other}
