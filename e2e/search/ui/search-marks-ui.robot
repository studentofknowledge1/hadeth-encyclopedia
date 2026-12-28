*** Settings ***
Documentation       UI: the words marked in the texts found are those that matched, in the mode searched, and no other:
...                 every hit has one in its excerpt, a word that only holds the letters asked has none («تعالى» for
...                 «إلى»), and the card and the reader mark the same words as the list.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Empty Search
Test Tags           ui    search


*** Variables ***
${HIT: str}     css:[data-robotframework-id="search-hit"]


*** Test Cases ***
A Word That Holds The Letters Asked Is Not Marked
    [Documentation]    «إلى» is marked in every hit, and «تعالى» or «إليه», which hold its letters, in none.
    ${marks}=    Marks Of The Hits    إلى    exact
    FOR    ${words}    IN    @{marks}
        Should Not Be Empty    ${words}
        FOR    ${word}    IN    @{words}
            Should Be Equal    ${word}    الي
        END
    END

A Word Found By Its Root Is Marked As It Is Written
    [Documentation]    By the root every hit has its word marked, though none of its letters may be those typed.
    ${marks}=    Marks Of The Hits    الوضوء    root
    Length Should Be    ${marks}    20
    FOR    ${words}    IN    @{marks}
        Should Not Be Empty    ${words}
    END
    ${other}=    Evaluate    [w for words in $marks for w in words if 'الوضوء' not in w]
    Should Not Be Empty    ${other}    the root finds other words than the one typed

A Phrase Of A Few Words Marks No Word Like Them
    [Documentation]    «النظافة من الإيمان» by the root: each hit is marked, and «إلا» is not one of its words.
    ${marks}=    Marks Of The Hits    النظافة من الإيمان    root
    FOR    ${words}    IN    @{marks}
        Should Not Be Empty    ${words}
        Should Not Contain    ${words}    الا
    END

The Card And The Reader Mark What The List Marks
    ${marks}=    Marks Of The Hits    النظافة من الإيمان    root
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    ${HIT}
    Wait Until Element Is Visible    css:[data-robotframework-id="reference-card-text"] mark    timeout=10s
    ${card}=    Words Marked In    [data-robotframework-id="reference-card-text"]
    Lists Should Contain    ${card}    ${marks}[0]
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card
    Click Element    ${HIT}
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-content"] mark    timeout=10s
    ${reader}=    Words Marked In    [data-robotframework-id="viewer-content"]
    Should Be Equal    ${reader}    ${card}

A Book Opened By Itself Is Not Marked By A Search Made Before
    [Documentation]    The words of the last search were marked, and named over the text, in every
    ...    book opened after it. They are of the text the hit opened, and of what is read on from it in its tab.
    Marks Of The Hits    السلام    exact
    Click Element    ${HIT}
    Wait Until Element Is Visible    css:.viewer .marked    timeout=10s
    Click Element    css:[data-robotframework-id="viewer-next"]
    Wait For    viewer-content
    Element Should Contain    css:.viewer .marked    السلام
    Press    nav-books
    Wait Until Element Is Visible    css:a[href="#/book/3"]    timeout=15s
    Click Element    css:a[href="#/book/3"]
    Wait For    viewer-jump
    Enter    viewer-jump    5193
    Press Keys    css:[data-robotframework-id="viewer-jump"]    RETURN
    Wait Until Keyword Succeeds    15s    200 ms    Text Should Contain    viewer-number    5193
    Sleep    1 s    the words of a search marked
    Page Should Not Contain Element    css:.viewer .marked
    Page Should Not Contain Element    css:[data-robotframework-id="viewer-content"] mark


*** Keywords ***
Empty Search
    [Documentation]    The search's tab shown alone, its form and hits cleared.
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]

Marks Of The Hits
    [Documentation]    Searches by a mode, and gives the words marked in each hit's excerpt, without harakat.
    [Arguments]    ${text: str}    ${mode: str}
    Choose The Search    ${mode}    nearest    ${True}
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Element Is Visible    ${HIT}    timeout=20s
    Wait For Condition    return !document.querySelector('[data-robotframework-id="search-run"][aria-busy="true"]')
    ${marks}=    Execute Javascript
    ...    const bare = (s) => s.replace(/[^\\u0621-\\u064a]/g, '').replace(/[أإآ]/g, 'ا').replace(/ى/g, 'ي');
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"]')]
    ...    .map((h) => [...h.querySelectorAll('.snippet mark')].map((m) => bare(m.textContent)));
    RETURN    ${marks}

Words Marked In
    [Documentation]    The words marked in a text shown, in their order, without harakat.
    [Arguments]    ${where: str}
    ${words}=    Execute Javascript
    ...    const bare = (s) => s.replace(/[^\\u0621-\\u064a]/g, '').replace(/[أإآ]/g, 'ا').replace(/ى/g, 'ي');
    ...    return [...document.querySelectorAll('${where} mark')].map((m) => bare(m.textContent));
    RETURN    ${words}

Lists Should Contain
    [Documentation]    Every word of the second list is in the first.
    [Arguments]    ${all: list}    ${some: list}
    ${missing}=    Evaluate    [w for w in $some if w not in $all]
    Should Be Empty    ${missing}    marked in the list and not in the card: ${missing}
