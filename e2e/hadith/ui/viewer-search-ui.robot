*** Settings ***
Documentation       UI: «ابحث في هذا الكتاب» in the reader: the hits show beside the text, in the
...                 reader's own tab, with their place and the word marked; a click shows a hit in the reader, the result
...                 bar goes to the next; Escape hides the hits; a service book (فتح الباري) finds its text as a hadith
...                 book does, the totals those of the search route through talib-cli.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App With The Words As Spelled
Suite Teardown      Close The App
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    hadith    search


*** Variables ***
${FATH: str}        34
${HIT: str}         (//a[@data-robotframework-id="viewer-search-hit"])


*** Test Cases ***
A Service Book Finds Its Text And The Reader Stays
    [Documentation]    متروك in فتح الباري: the hits beside the text, the reader's address unchanged, the total the
    ...    route's for that book; the word marked in a hit's excerpt and in the text.
    ${before}=    Search In Book    ${FATH}    متروك
    ${expected}=    Engine Total In Book    exact    متروك    ${FATH}
    Should Be True    ${expected} > 0
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    viewer-search-total    ${expected}
    Location Hash Should Be    ${before}
    Element Should Be Visible    xpath:${HIT}\[1]//mark
    Element Should Not Be Visible    css:[data-robotframework-id="viewer-tree"]
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    viewer-search-fath-${theme}.png
    END

A Hit Opens In The Same Tab And The Result Bar Goes To The Next
    ${tabs}=    Tabs Open
    Search In Book    ${FATH}    متروك
    ${third}=    Get Element Attribute    xpath:${HIT}\[3]    href
    Click Element    xpath:${HIT}\[3]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    3
    ${hash}=    Execute Javascript    return location.hash
    Should End With    ${third}    ${hash}
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-content"] mark    timeout=10s
    ${now}=    Tabs Open
    Should Be Equal As Integers    ${now}    ${tabs}
    Press Keys    None    ALT+ARROW_DOWN
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    4
    Wait Until Element Is Visible    xpath:${HIT}\[4][@aria-current="true"]
    Screenshot In Theme    light    viewer-search-hit.png

Escape Hides The Hits And The Result Bar Shows Them Again
    Search In Book    ${FATH}    متروك
    Click Element    xpath:${HIT}\[1]
    Wait For    viewer-results
    Press Keys    None    ESCAPE
    Wait For Absent    viewer-search-results
    Wait For    viewer-tree
    Press    results-list
    Wait For    viewer-search-results

The Full Search Opens In That Book With The Same Total
    Search In Book    ${FATH}    متروك
    ${in_panel}=    Wait Until Keyword Succeeds    20s    200 ms    Number Of    viewer-search-total
    # by script: a click would leave the pointer where the hits of بحث نصي come, their card opened under it
    Execute Javascript    document.querySelector('[data-robotframework-id="viewer-search-full"]').click()
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    فتح الباري    timeout=20s
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    search-total    ${in_panel}

A Hadith Book Is Searched By The Index As Before
    Search In Book    1    الصلاة
    ${expected}=    Engine Total In Book    exact    الصلاة    ${1}
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    viewer-search-total    ${expected}
    Click Element    css:[data-robotframework-id="viewer-search-mode-root"]
    ${root}=    Engine Total In Book    root    الصلاة    ${1}
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    viewer-search-total    ${root}

The Options Kept From The Search Are Said Over The Hits
    [Documentation]    «عبارة» without the spelling's tolerance, kept in بحث نصي, narrowed the reader's search unseen
    ...    («إنما الأعمال» in Sahih al-Bukhari). Each is a chip now, as there; with all as usual there is none.
    [Setup]    Keep The Options    phrase    ${False}
    ${phrase: int}=    Total Of    exact    إنما الأعمال    phrase    book_ids=${{ [1] }}    misspell=${False}
    Search In Book    1    إنما الأعمال
    Wait Until Keyword Succeeds    20s    200 ms    Number Should Be    viewer-search-total    ${phrase}
    Text Should Be    viewer-search-chip-combine    الكلمات: عبارة
    Text Should Be    viewer-search-chip-misspell    دون تجاوز الأخطاء الإملائية
    Screenshot In Theme    light    viewer-search-options-light.png
    Screenshot In Theme    dark    viewer-search-options-dark.png
    Press    viewer-search-chip-combine-drop
    Wait For Absent    viewer-search-chip-combine
    # the nearest search again: the texts that have the words apart come after the phrase, under their heading
    Wait For    search-tier

An Option Given Up In The Reader Does Not Come Back With The Next Words
    [Documentation]    «دون تجاوز الأخطاء الإملائية», the only chip left, given up by its cross.
    ${forgiving: int}=    Total Of    exact    الصلاة    nearest    book_ids=${{ [1] }}
    Press    viewer-search-chip-misspell-drop
    Wait For Absent    viewer-search-chip-misspell
    Enter    viewer-search    الصلاة
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="viewer-search-results"]    لـ «الصلاة»    timeout=20s
    Number Should Be    viewer-search-total    ${forgiving}
    Count Should Be    viewer-search-chip-combine    0
    Count Should Be    viewer-search-chip-misspell    0
    [Teardown]    Keep The Options    any    ${False}


*** Keywords ***
Keep The Options
    [Documentation]    The options chosen in بحث نصي, in the exact matching: kept for every search after.
    [Arguments]    ${combine: str}    ${misspell: bool}
    Show Fresh    /search
    Choose The Search    exact    ${combine}    ${misspell}

Open The App With The Words As Spelled
    [Documentation]    The reader's search follows the options of بحث نصي, which forgives spelling by default: the totals
    ...    are compared with those of the words as spelled.
    Open The App On    /search
    Choose The Search

Search In Book
    [Documentation]    Open the book afresh, type the words in its search box, press Enter and choose the exact
    ...    mode; the address before the search.
    [Arguments]    ${book: str}    ${words: str}
    Show Fresh    /book/${book}
    Wait For    viewer-content
    ${before}=    Execute Javascript    return location.hash
    Press Keys    css:[data-robotframework-id="viewer-search"]    CTRL+a    BACKSPACE
    Enter    viewer-search    ${words}
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait For    viewer-search-results
    Click Element    css:[data-robotframework-id="viewer-search-mode-exact"]
    RETURN    ${before}

Tabs Open
    [Documentation]    How many tabs the tab bar has.
    ${n}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id^="tab-"]')]
    ...    .filter((e) => /^tab-\\d+$/.test(e.dataset.robotframeworkId)).length;
    RETURN    ${n}
