*** Settings ***
Documentation       UI: the books screen lists the hadith and service books as talib-cli does, filters them and opens
...                 the viewer.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Show Fresh    /books
Test Tags           ui    books


*** Test Cases ***
The Hadith Books Are Listed
    [Documentation]    The count shown equals the books under category 2 from talib-cli.
    ${books}=    Api Get    /v1/book-categories/2/books
    Wait For    books-table
    ${count: int}=    Get Length    ${books}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    ${count}

The Screen Has A Title And All Navigation Buttons
    Wait For    books-screen
    FOR    ${id}    IN    nav-books    nav-narrators    nav-search    nav-takhreej    nav-statistics    nav-comments    nav-settings
        Wait For    ${id}
    END

The Service Books Tab Lists The Service Books
    ${books}=    Api Get    /v1/book-categories/13/books
    Press    books-tab-services
    ${count: int}=    Get Length    ${books}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    ${count}

Going Back To The Hadith Books Tab Restores The List
    ${books}=    Api Get    /v1/book-categories/2/books
    Press    books-tab-services
    Press    books-tab-hadith
    ${count: int}=    Get Length    ${books}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    ${count}

The Filter Narrows The List To One Book
    Enter    books-filter    صحيح البخاري
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    1

The Filter Accepts An Author
    [Documentation]    الطحاوي is in no title: the books found are those of the author, as many as talib-cli lists.
    ${books}=    Api Get    /v1/book-categories/2/books
    ${by_title}=    Evaluate    sum(1 for b in $books if "الطحاوي" in b["title"])
    ${expected}=    Evaluate    sum(1 for b in $books if b["author_short_name"] == "الطحاوي")
    Should Be True    ${by_title} == 0 and ${expected} > 0
    Enter    books-filter    الطحاوي
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    ${expected}

A Filter Without A Match Gives An Empty List
    Enter    books-filter    xyz-no-such-book
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    books-count    0

The Books Are Grouped By Kind
    [Documentation]    Each kind of book (الصحاح، السنن…) is a heading with its books under it.
    Wait For    books-table
    ${headings: int}=    Get Element Count    css:[data-robotframework-id="books-table"] h3
    Should Be True    ${headings} >= 3

One Click On A Book Opens It
    ${books}=    Api Get    /v1/book-categories/2/books
    Wait For    books-table
    Press    book-${books}[0][book_id]
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[0][title]

A Book That Was Read Is Offered To Continue
    Show    /book/1
    Wait For    viewer-content
    Press    viewer-next
    Show    /books
    Wait For    books-recent

Navigation Buttons Change The Screen
    Press    nav-narrators
    Wait For    narrators-screen
    Press    nav-books
    Wait For    books-screen
