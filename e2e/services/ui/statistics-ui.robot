*** Settings ***
Documentation       UI: the statistics screen shows the totals and the narrators per book as talib-cli gives them.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /statistics
Suite Teardown      Close The App
Test Setup          Show Fresh    /statistics
Test Tags           ui    statistics


*** Test Cases ***
The Number Of Books Is The Number Of Rows
    ${counts}=    Api Get    /v1/books/narrator-counts
    ${n}=    Get Length    ${counts}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    statistics-books    ${n}

The Number Of Reporting Narrators Is The Cli's
    ${t}=    Api Get    /v1/narrators/totals
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    statistics-reporting    ${t}[reporting]

The Number Of Names Is The Total Of The View
    # the screen counts with narrator-totals; the catalog view is the independent count
    ${v}=    Api Get    /v1/views/RwahAbsName?limit=1
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    statistics-narrators    ${v}[total]

The Table Is Shown
    Wait For    statistics-table

The Bars Start With The Book That Has Most Narrators
    ${counts}=    Api Get    /v1/books/narrator-counts
    ${top}=    Evaluate    max($counts, key=lambda r: r['narrators_count'] or 0)
    Wait For    statistics-table
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    statistics-table    ${top}[title]
    ${first}=    Execute Javascript    return document.querySelector('[data-robotframework-id="statistics-table"] li a').innerText
    ${first}=    Stored    ${first}
    ${title}=    Stored    ${top}[title]
    Should Be Equal    ${first}    ${title}

Choosing A Book Opens It
    Wait For    statistics-table
    Click Element    css:[data-robotframework-id="statistics-table"] li a
    Wait For    viewer-screen

There Is A Bar For Every Book
    ${counts}=    Api Get    /v1/books/narrator-counts
    ${n}=    Get Length    ${counts}
    Wait Until Keyword Succeeds    10s    300 ms    Items Inside Should Be    statistics-table    ${n}

The Statistics Button Marks The Screen
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be
    ...    css:[data-robotframework-id="nav-statistics"]    aria-current    page
    Element Attribute Value Should Be    css:[data-robotframework-id="nav-books"]    aria-current    ${None}

Leaving And Returning Keeps The Totals
    Press    nav-books
    Wait For    books-screen
    Press    nav-statistics
    ${t}=    Api Get    /v1/narrators/totals
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    statistics-reporting    ${t}[reporting]
