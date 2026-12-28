*** Settings ***
Documentation       UI: where بحث نصي searches is one place, beside the count: «في كل الكتب» opens the
...                 two Sahihs, the six books, the user's own scopes and every book, found by its name. Two clicks, where
...                 a scope had to be made on another screen first. A scope is kept, one book lasts for its search, and
...                 what narrows the search is seen before any search too.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Setup          Search In All The Books
Test Tags           ui    search


*** Variables ***
${OPTION: str}      //li[@data-robotframework-id="search-books-option"]


*** Test Cases ***
The Two Sahihs Are Two Clicks Away
    ${both: int}=    Total Of    exact    السواك    nearest    book_ids=${{ [1, 2] }}
    Press    search-books
    Wait For    search-books-find
    Capture Page Screenshot    search-books-open.png
    Click Element    xpath:${OPTION}\[normalize-space()="الصحيحان"]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${both}
    Text Should Be    search-books    في الصحيحين
    ${books: list}=    Books Of The Hits
    Should Be True    set($books) == {"صحيح البخاري", "صحيح مسلم"}    ${books}
    Capture Page Screenshot    search-books-sahihs.png

The Six Books Are The Six
    ${six: int}=    Total Of    exact    السواك    nearest    book_ids=${{ [1, 2, 3, 4, 5, 6] }}
    Search In    الكتب الستة    في الكتب الستة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${six}

Any Book Is Found By Its Name With The Keyboard
    [Documentation]    Written without its hamzas and points; the arrows go to another, Escape changes nothing.
    ${tirmidhi: int}=    Total Of    exact    السواك    nearest    book_ids=${{ [4] }}
    Search In    الترمذى    الترمذي
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${tirmidhi}
    Press    search-books
    Wait For    search-books-find
    Enter    search-books-find    صحيح
    Press Keys    css:[data-robotframework-id="search-books-find"]    ARROW_DOWN
    ${second: str}=    Get Text    css:[data-robotframework-id="search-books-option"][aria-selected="true"]
    Press Keys    css:[data-robotframework-id="search-books-find"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    ${second}    timeout=10s
    Press    search-books
    Wait For    search-books-find
    Press Keys    None    ESCAPE
    Wait Until Element Is Not Visible    css:[data-robotframework-id="search-books-find"]
    Text Should Contain    search-books    ${second}

A Book That Is Not Searched Is Offered To Be Opened
    [Documentation]    فتح المغيث is in the app and no hadith book: said to be there, and a click opens it. What is no book
    ...    of the app is said to be none.
    Press    search-books
    Wait For    search-books-find
    Enter    search-books-find    فتح المغيث
    Wait For    book-offer-open
    Element Should Contain    css:[data-robotframework-id="book-offer"]    يُبحث في كتب الحديث وحدها
    Page Should Not Contain    لا كتاب بهذا الاسم
    Capture Page Screenshot    search-books-offer.png
    Press    book-offer-open
    Wait For    viewer-content
    Show The Contents
    Element Should Contain    css:[data-robotframework-id="viewer-title"]    فتح المغيث
    Show Fresh    /search
    Press    search-books
    Wait For    search-books-find
    Enter    search-books-find    زخرفونيات
    Wait Until Page Contains    لا كتاب بهذا الاسم    timeout=10s
    Count Should Be    book-offer    0
    Press Keys    None    ESCAPE

One Book Lasts For Its Search And A Scope Is Kept
    [Documentation]    The two Sahihs chosen, then صحيح مسلم alone: the next search from the top is in the two again, and
    ...    says so. The cross searches all the books.
    Search In    الصحيحان    في الصحيحين
    Search In    صحيح مسلم    في صحيح مسلم
    ${both: int}=    Total Of    exact    الوضوء    nearest    book_ids=${{ [1, 2] }}
    ${all: int}=    Total Of    exact    الوضوء    nearest
    Enter    top-search    الوضوء
    Press Keys    css:[data-robotframework-id="top-search"]    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${both}
    Text Should Be    search-books    في الصحيحين
    Press    search-books-clear
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${all}
    Text Should Be    search-books    في كل الكتب

What Is Kept Is Seen Before Any Search
    Search In    الصحيحان    في الصحيحين
    Close The App
    Open The App On    /search
    Wait For    search-books
    Text Should Be    search-books    في الصحيحين
    Count Should Be    search-total    0
    Capture Page Screenshot    search-books-kept.png
    Press    search-books-clear
    Wait For Absent    search-books

A Book Searched From The Reader Is Said In That Place Alone
    [Documentation]    A scope kept and a book from the reader were both said, though only the book was searched.
    Search In    الصحيحان    في الصحيحين
    ${in_book: int}=    Total Of    exact    السواك    nearest    book_ids=${{ [4] }}
    Show Fresh    /search/السواك/4
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${in_book}
    Text Should Contain    search-books    الترمذي
    ${screen: str}=    Text Of    search-screen
    Should Not Contain    ${screen}    في الصحيحين

A Book Chosen Leaves The Results Uncovered
    [Documentation]    The list lies over the hits: once a book is clicked, the pointer rests on one of them, and its card
    ...    must not open over the first until the pointer is moved.
    ${muslim: int}=    Total Of    exact    السواك    nearest    book_ids=${{ [2] }}
    Press    search-books
    Wait For    search-books-find
    Click Element    xpath:${OPTION}\[normalize-space()="صحيح مسلم"]
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${muslim}
    Sleep    1.5s    a card opens after 350 ms: here none may
    Count Should Be    reference-card    0
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    css:[data-robotframework-id="search-hit"]
    Wait For    reference-card


*** Keywords ***
Open With The Usual Options
    [Documentation]    The search screen, a phrase searched as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest    ${True}
    Close The Search Options

Search In All The Books
    [Documentation]    «السواك» searched in every book.
    Show Fresh    /search
    ${narrowed: int}=    Count Of    search-books-clear
    IF    ${narrowed}    Press    search-books-clear
    Enter    search-text    السواك
    Press    search-run
    Wait For    search-hit
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    في كل الكتب    timeout=10s

Books Of The Hits
    [Documentation]    The books of the hits shown, each once.
    ${books: list}=    Execute Javascript
    ...    return [...new Set([...document.querySelectorAll('[data-robotframework-id="search-hit"] .chip')].map((c) => c.textContent.trim()))];
    RETURN    ${books}
