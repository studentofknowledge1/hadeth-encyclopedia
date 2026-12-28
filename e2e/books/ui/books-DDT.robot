*** Settings ***
Documentation       UI DDT: the first books of each list open in the viewer with their title, and talib-cli lists
...                 them under the author and category they belong to (cases drawn once from the data, frozen).
Resource            ../../resources/ui.resource
Library             DataDriver    file=${DDT_DIR}/books-ui.csv    encoding=utf-8    dialect=excel
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Template       Book Opens With Its Title
Test Tags           ui    books    ddt


*** Test Cases ***
Book Case
    ${id}    ${title}    ${author}    ${category}


*** Keywords ***
Book Opens With Its Title
    [Documentation]    The viewer of the book shows its title.
    [Arguments]    ${id: str}    ${title: str}    ${author: str}    ${category: str}
    Show Fresh    /book/${id}
    Wait Until Keyword Succeeds    15s    300 ms    Text Should Be    viewer-title    ${title}
    ${listed}=    Listed Book    ${id}
    Should Be Equal    ${listed}[author_short_name]    ${author}
    Should Be Equal    ${listed}[category_name]    ${category}

Listed Book
    [Documentation]    The book's row in talib-cli's lists of hadith (root 2) and service (root 13) books.
    [Arguments]    ${id: str}
    ${hadith}=    Api Get    /v1/book-categories/2/books
    ${service}=    Api Get    /v1/book-categories/13/books
    ${rows}=    Evaluate    [b for b in $hadith + $service if b["book_id"] == int($id)]
    Length Should Be    ${rows}    1    book ${id} is listed once
    RETURN    ${rows}[0]
