*** Settings ***
Documentation       UI: the compare screen lists what a book shares with others (agreed) or alone (additions), and the
...                 narrators of books, as talib-cli gives them.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /compare
Suite Teardown      Close The App
Test Setup          Show Fresh    /compare
Test Tags           ui    compare


*** Test Cases ***
The Screen Has Its Tabs
    Wait For    compare-tab-agreed
    Wait For    compare-tab-narrators
    Wait For    compare-tab-extra

Nothing Is Compared Until A Book And Others Are Chosen
    [Documentation]    A book alone compares nothing; the book and another are compared without a button.
    Choose Option    compare-book    صحيح البخاري
    Wait For    compare-sahihs
    Page Should Not Contain Element    css:[data-robotframework-id="compare-total"]
    Check Books    compare-others    صحيح مسلم
    Wait For    compare-total
    Page Should Not Contain Element    css:[data-robotframework-id="compare-sahihs"]

The Two Sahihs Are One Click Away
    ${expected}=    Api Get    /v1/books/1/compare?with=2&show=agreed
    Press    compare-sahihs
    Wait Until Keyword Succeeds    15s    300 ms    Number Should Be    compare-total    ${{ len($expected) }}
    Wait For    compare-pair

Agreed Hadith Of A Book With All The Others
    ${books}=    Api Get    /v1/book-categories/2/books
    ${others}=    Evaluate    ",".join(str(b['book_id']) for b in $books if b['book_id'] != 1)
    ${expected}=    Api Get    /v1/books/1/compare?with=${others}&show=agreed
    ${n}=    Get Length    ${expected}
    Choose Option    compare-book    صحيح البخاري
    Press    compare-all
    Wait Until Keyword Succeeds    15s    300 ms    Number Should Be    compare-total    ${n}

Additions Of A Book Over All The Others
    ${books}=    Api Get    /v1/book-categories/2/books
    ${others}=    Evaluate    ",".join(str(b['book_id']) for b in $books if b['book_id'] != 1)
    ${expected}=    Api Get    /v1/books/1/compare?with=${others}&show=additions&texts_only=true
    ${n}=    Get Length    ${expected}
    Choose Option    compare-book    صحيح البخاري
    Press    compare-mode-additions
    Press    compare-all
    Wait Until Keyword Succeeds    15s    300 ms    Number Should Be    compare-total    ${n}

A Result Opens In The Viewer
    Choose Option    compare-book    صحيح البخاري
    Press    compare-mode-additions
    Press    compare-all
    Wait Until Keyword Succeeds    15s    300 ms    Page Should Contain Element    css:[data-robotframework-id="nodes-item"]
    Click Element    css:[data-robotframework-id="nodes-item"]
    Wait For    viewer-screen

The Narrators Of A Book Are Listed
    ${expected}=    Api Get    /v1/narrators/in-books?books=1
    ${n}=    Get Length    ${expected}
    Press    compare-tab-narrators
    Check Books    compare-narrator-books    صحيح البخاري
    Wait Until Keyword Succeeds    15s    300 ms    Number Should Be    compare-narrators-total    ${n}

The Narrators Who Added To The Books Are Listed As Talib-Cli Gives Them
    ${view}=    Api Get    /v1/views/HadithBooksExtraRwah?limit=500
    Press    compare-tab-extra
    Wait Until Page Contains Element    css:[data-robotframework-id="compare-extra"]
    ${shown}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id="compare-extra"]').length
    Should Be Equal As Integers    ${shown}    ${view}[total]
