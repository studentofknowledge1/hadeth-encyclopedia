*** Settings ***
Documentation       UI: the search screen runs the four modes and shows the total, the page and the hits.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Fresh Search Form
Test Tags           ui    search


*** Variables ***
${SCOPE: str}       مجال البحث


*** Test Cases ***
The Screen Is Ready When The Index Is Open
    Wait For    search-screen
    Wait For Absent    search-unavailable

Search Is Disabled Without A Text
    Id Should Be Disabled    search-run

A Search Can Be Started From The Box At The Top
    ${expected}=    Engine Total    exact    الصلاة
    Enter    top-search    الصلاة
    Press Keys    css:[data-robotframework-id="top-search"]    RETURN
    Wait For    search-screen
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${expected}

A Text Enables Search
    Enter    search-text    الصلاة
    Id Should Be Enabled    search-run

An Exact Search Gives The Engine's Total
    ${expected}=    Engine Total    exact    الصلاة
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${expected}

The First Page Has Twenty Hits
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20

The Next Twenty Hits Are On The Next Page
    [Documentation]    The hits come 20 a page from the API (its offset), the pager under them: page 2 shows the next
    ...    20 (none of the first page's), and page 1 the first 20 again.
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    ${first: list}=    Hit Links
    VAR    ${pager: str}=    css:[data-robotframework-id="search-pager"]
    Element Should Be Disabled    ${pager} [data-robotframework-id="pager-prev"]
    Wait Until Keyword Succeeds    5s    500 ms    Turn To Page    ${pager}    2
    Wait Until Keyword Succeeds    5s    200 ms    Hits Should Differ From    ${first}
    Hits On Page Should Be    20
    Wait Until Keyword Succeeds    5s    500 ms    Turn To Page    ${pager}    1
    Wait Until Keyword Succeeds    5s    200 ms    Hits Should Be    ${first}

The Hits Show The Words That Were Searched
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    ${marks}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id="search-hit"] mark').length
    Should Be True    ${marks} >= 1

Two Conditions Give The Hadith That Have Both
    [Documentation]    The total is the size of the intersection of the two engine answers.
    ${a}=    Engine Ids    exact    الصلاة
    ${b}=    Engine Ids    exact    الزكاة
    ${expected}=    Evaluate    len(set($a) & set($b))
    Should Be True    0 < ${expected} < len($a)
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${{ len($a) }}
    Search Also    الزكاة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${expected}
    # the words stay in the box
    ${words: str}=    Value Of    search-text
    Should Be Equal    ${words}    الصلاة

A Condition Can Be Removed
    Run Search    الصلاة
    ${first: str}=    Text Of    search-total
    Search Also    الزكاة
    Press    search-criterion-drop
    Wait For Absent    search-criterion
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    search-total    ${first}

A Condition Is Matched As The Search Is
    [Documentation]    «المطابقة» changed after the phrase was added: both are searched by their roots.
    ${expected: int}=    Total Of    root    الصلاة    any
    ...    misspell=${False}    extra=${{ [{"mode": "root", "combine": "any", "text": "الزكاة"}] }}
    Run Search    الصلاة
    Search Also    الزكاة
    Press    search-mode-root
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${expected}
    [Teardown]    Press    search-mode-exact

A Condition Removed After The Search Ran Changes The Hits, And The Search Can Be Cleared
    [Documentation]    Two more phrases searched with the first: taking one away searches again with the others; the
    ...    clear button then takes the phrase, the conditions and the hits away.
    Run Search    الصلاة
    Search Also    الزكاة
    ${two: str}=    Text Of    search-total
    Search Also    الصيام
    Wait Until Keyword Succeeds    5s    200 ms    Count Should Be    search-criterion    2
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Not Be    search-total    ${two}
    Click Element    xpath:(//*[@data-robotframework-id="search-criterion"])[2]//button
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    search-total    ${two}
    Count Should Be    search-criterion    1
    Press    search-clear
    Wait For Absent    search-criterion
    Wait For Absent    search-total
    Hits On Page Should Be    0
    Id Should Be Disabled    search-run

A Hit Opens With The Searched Words Marked
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    Click Element    css:[data-robotframework-id="search-hit"]
    Wait For    viewer-content
    Wait Until Page Contains Element    css:[data-robotframework-id="viewer-content"] mark
    Press    viewer-unmark
    Wait Until Page Does Not Contain Element    css:[data-robotframework-id="viewer-content"] mark

A Search In One Book Gives Fewer Hits Than In All
    [Documentation]    The reader's search shows its hits in place (viewer-search-ui.robot); «افتح في بحث نصي» opens
    ...    بحث نصي in that book only.
    Show Fresh    /book/1
    Wait For    viewer-search
    Enter    viewer-search    الصلاة
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait For    viewer-search-full
    # by script: a click would leave the pointer where the hits of بحث نصي come, their card opened under it
    Execute Javascript    document.querySelector('[data-robotframework-id="viewer-search-full"]').click()
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    صحيح البخاري    timeout=20s
    ${all}=    Engine Total    exact    الصلاة
    ${in_book}=    Engine Ids In Book    exact    الصلاة    1
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${in_book}
    Should Be True    0 < ${in_book} < ${all}

A Hit Opens In The Viewer
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    Click Element    css:[data-robotframework-id="search-hit"]
    Wait For    viewer-screen

A Word That Is Not In The Texts Gives Zero
    Run Search    xyzqwv
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    0

The Root Mode Gives The Engine's Root Total
    ${exact}=    Engine Total    exact    الصلاة
    ${root}=    Engine Total    root    الصلاة
    Should Be True    ${root} > ${exact}
    Choose Mode    root
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${root}

The Combination Selector Changes The Total
    ${any}=    Engine Total    exact    الصلاة والسلام
    ${phrase}=    Engine Total    exact    الصلاة والسلام    phrase
    Should Be True    ${phrase} < ${any}
    Run Search    الصلاة والسلام
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${any}
    Choose Combine    phrase
    Run Search    الصلاة والسلام
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${phrase}

The Misspelling Option Gives The Engine's Total With Misspellings
    ${plain}=    Engine Total    exact    الصلاة
    ${misspelt}=    Engine Total    exact    الصلاة    any    --misspell
    Should Not Be Equal As Integers    ${misspelt}    ${plain}
    Enter    search-text    الصلاة
    Click Element    css:[data-robotframework-id="search-misspell"]
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${misspelt}

Scrolling To The End Of The Hits Brings No More
    [Documentation]    The hits are read a page at a time by the pager alone: scrolled to the end, the page keeps its
    ...    20 hits and the pager under them says the first page.
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="tab-panel"]'); e.scrollTop = e.scrollHeight;
    Sleep    1 s    no page comes in by the scroll
    Hits On Page Should Be    20
    Element Attribute Value Should Be    css:[data-robotframework-id="search-pager"] [data-robotframework-id="pager-status"]
    ...    data-page    1

The Hits Are Still There When The Search's Tab Is Shown Again
    [Documentation]    A hit opens in a tab of its own; the search's tab shows the same words, total and hits again, at
    ...    the scroll it was left with.
    Run Search    الصلاة
    Wait Until Keyword Succeeds    10s    200 ms    Hits On Page Should Be    20
    ${total}=    Number Of    search-total
    ${search_tab}=    Execute Javascript
    ...    return document.querySelector('.tabbar [role="tab"][aria-selected="true"]').dataset.robotframeworkId
    ${top}=    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="tab-panel"]'); e.scrollTop = 600; return e.scrollTop;
    ${n}=    First Hit In View
    ${href}=    Get Element Attribute    xpath:(//a[@data-robotframework-id="search-hit"])[${n}]    href
    Click Element    xpath:(//a[@data-robotframework-id="search-hit"])[${n}]
    Wait For    viewer-content
    Press    ${search_tab}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${total}
    Element Attribute Value Should Be    css:[data-robotframework-id="search-text"]    value    الصلاة
    Hits On Page Should Be    20
    Element Attribute Value Should Be    xpath:(//a[@data-robotframework-id="search-hit"])[${n}]    href    ${href}
    Wait Until Keyword Succeeds    5s    200 ms    Panel Scroll Should Be Near    ${top}

A Saved Scope Limits The Search To Its Books
    [Documentation]    A scope made on the comments screen from two books: chosen on the search screen, the total is
    ...    the engine's hits in those two books; the scope is still chosen when the search is shown again.
    ${books}=    Api Get    /v1/book-categories/2/books
    VAR    @{ids}=    ${books}[0][book_id]    ${books}[1][book_id]
    ${all}=    Engine Hits    exact    الصلاة
    ${expected}=    Evaluate    len([b for b in $all["books"] if b in $ids])
    Should Be True    0 < ${expected} < len($all["books"])
    Add A Scope    ${SCOPE}    ${books}[0][title]    ${books}[1][title]
    Fresh Search Form
    Run Search    الصلاة
    Search In    ${SCOPE}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${expected}
    # kept, as the other options, when the search is shown again
    Show    /books
    Show    /search
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    ${SCOPE}    timeout=10s
    [Teardown]    Delete The Scope    ${SCOPE}


*** Keywords ***
Hit Links
    [Documentation]    The links of the hits shown, in their order.
    ${links: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"]')].map((a) => a.getAttribute('href'));
    RETURN    ${links}

Hits Should Differ From
    [Documentation]    None of the hits shown is one of the given page's.
    [Arguments]    ${before: list}
    ${links: list}=    Hit Links
    Should Not Be Empty    ${links}
    Should Be True    not set($links) & set($before)

Hits Should Be
    [Documentation]    The hits shown are the given ones, in their order.
    [Arguments]    ${expected: list}
    ${links: list}=    Hit Links
    Lists Should Be Equal    ${links}    ${expected}

Fresh Search Form
    [Documentation]    The search screen with its defaults and an empty form: a tab keeps the mode, the combination
    ...    and the misspelling option chosen last, so they are set back here.
    Show Fresh    /search
    # a hit's card opened over the form, by the pointer a test left where the hits come: Escape closes it
    ${card: bool}=    Run Keyword And Return Status    Wait Until Page Contains Element
    ...    css:[data-robotframework-id="reference-card"]    timeout=2s
    IF    ${card}    Press Keys    None    ESCAPE
    Wait For Absent    reference-card
    # the phrase, the conditions and the hits are kept from screen to screen too: they are cleared
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]
    Open The Search Options
    Choose Mode    exact
    Choose Combine    any
    ${on: bool}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-misspell"]').checked
    IF    ${on}    Click Element    css:[data-robotframework-id="search-misspell"]

Engine Total
    [Documentation]    The total the search route gives through talib-cli (the same engine on the same index).
    [Arguments]    ${mode: str}    ${text: str}    ${combine: str}=any    @{extra: str}
    ${answer}=    Search    ${mode}    ${text}    ${combine}    @{extra}
    RETURN    ${answer}[count]

Engine Hits
    [Documentation]    Every hit of the search route through talib-cli: their ids and books, page after page.
    [Arguments]    ${mode: str}    ${text: str}
    ${answer}=    Search    ${mode}    ${text}    any    limit=${1000000}
    RETURN    ${answer}

Engine Ids
    [Documentation]    Every node id of the search route through talib-cli.
    [Arguments]    ${mode: str}    ${text: str}
    ${answer}=    Engine Hits    ${mode}    ${text}
    RETURN    ${answer}[ids]

Engine Ids In Book
    [Documentation]    How many of the search route's hits are in the book (each hit names its book).
    [Arguments]    ${mode: str}    ${text: str}    ${book: str}
    ${answer}=    Engine Hits    ${mode}    ${text}
    ${n}=    Evaluate    $answer["books"].count(int($book))
    RETURN    ${n}

Run Search
    [Documentation]    Type the text and run the search.
    [Arguments]    ${text: str}
    Enter    search-text    ${text}
    Press    search-run

Hits On Page Should Be
    [Documentation]    The page lists that many hits.
    [Arguments]    ${expected: int}
    ${n}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id="search-hit"]').length
    Should Be Equal As Integers    ${n}    ${expected}

Choose Mode
    [Documentation]    Choose the way words are matched.
    [Arguments]    ${value: str}
    Click Element    css:[data-robotframework-id="search-mode-${value}"]

Choose Combine
    [Documentation]    Choose how the words are combined.
    [Arguments]    ${value: str}
    Click Element    css:[data-robotframework-id="search-combine-${value}"]

First Hit In View
    [Documentation]    The place (1 = first) of the first hit whose top is in view.
    ${n}=    Execute Javascript
    ...    const top = document.querySelector('[data-robotframework-id="tab-panel"]').getBoundingClientRect().top;
    ...    const hits = [...document.querySelectorAll('[data-robotframework-id="search-hit"]')];
    ...    return hits.findIndex((h) => h.getBoundingClientRect().top >= top) + 1;
    RETURN    ${n}

Panel Scroll Should Be Near
    [Documentation]    The screen is scrolled to within 2 px of the given place.
    [Arguments]    ${expected: int}
    ${top}=    Execute Javascript    return document.querySelector('[data-robotframework-id="tab-panel"]').scrollTop
    Should Be True    abs(${top} - ${expected}) < 2    scrolled to ${top}, not ${expected}

Add A Scope
    [Documentation]    Make a scope of the books with the given titles on the comments screen.
    [Arguments]    ${name: str}    @{titles: str}
    Show Fresh    /comments
    Press    comments-tab-scopes
    Enter    comments-scope-name    ${name}
    Check Books    comments-scope-books    @{titles}
    Press    comments-scope-add
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-scopes    ${name}

Delete The Scope
    [Documentation]    Delete the scope with the given name on the comments screen (its button asks to be pressed twice).
    [Arguments]    ${name: str}
    Show Fresh    /comments
    Press    comments-tab-scopes
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-scopes    ${name}
    ${id}=    Execute Javascript
    ...    const li = [...document.querySelectorAll('[data-robotframework-id="comments-scopes"] li')]
    ...    .find((l) => l.textContent.includes(arguments[0]));
    ...    return li.querySelector('[data-robotframework-id^="comments-scope-delete-"]').dataset.robotframeworkId;
    ...    ARGUMENTS    ${name}
    Press    ${id}
    Press    ${id}
    Wait Until Keyword Succeeds    10s    300 ms    Scope Should Be Gone    ${name}

Scope Should Be Gone
    [Documentation]    The comments screen lists no scope of that name.
    [Arguments]    ${name: str}
    ${listed}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="comments-scopes"]')?.textContent ?? ""
    Should Not Contain    ${listed}    ${name}
