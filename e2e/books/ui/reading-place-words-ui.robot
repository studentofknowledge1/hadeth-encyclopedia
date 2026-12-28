*** Settings ***
Documentation       UI: how the place a book is read at is told: «تابع القراءة: جزء ٥،
...                 صفحة ١٠٦», in a book without volumes «تابع القراءة: صفحة ٣٠». It was the opening words of the text,
...                 which ran out of the card, over «من أوله» and the next card.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Tags           ui    books


*** Variables ***
# فتح الباري (13 volumes): a text of its volume 5, the heading it stands under, the next text
${FATH: str}            34
${IN VOLUME 5: str}     348439
${HEADING: str}         348438
# سنن النسائي, one volume
${NASAI: str}           book-5
# معجم المعالم الجغرافية, one of its three texts without a page
${PLACES: str}          95
${NO PAGE: str}         935861


*** Test Cases ***
A Book With Volumes Is Gone On With From Its Volume And Page
    Keep A Place    {"book":"فتح الباري شرح صحيح البخاري","bookId":${FATH},"id":${IN VOLUME 5},"number":"","title":"قوله"}
    Press    books-tab-services
    Card Should Say    book-${FATH}-place    تابع القراءة: جزء 5، صفحة 7
    Text Should Be    books-recent-place    جزء 5، صفحة 7
    ${title}=    Get Element Attribute    css:[data-robotframework-id="book-${FATH}-place"]    title
    Should Be Equal    ${title}    قوله
    Press    book-${FATH}
    Wait Until Keyword Succeeds    10s    200 ms    Location Hash Should Be    \#/node/${IN VOLUME 5}

A Book Without Volumes Is Gone On With From Its Page
    [Documentation]    Read as a reader does: the book opened, the next text, the books again.
    Keep No Place
    Press    ${NASAI}
    Wait For    viewer-content
    Press    viewer-next
    Wait For    viewer-content
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-page    صفحة
    ${page}=    Text Of    viewer-page
    Should Not Contain    ${page}    جزء
    Press    nav-books
    Card Should Say    ${NASAI}-place    تابع القراءة: ${page}

A Place Kept By An Older Version Learns Its Volume And Page
    [Documentation]    0.7.8 kept the text's number and words only; both places learn theirs, and keep them.
    Keep A Place
    ...    {"book":"صحيح البخاري","id":5,"number":"3","title":"أ","also":{"id":3942,"number":"2435","title":"ب"}}
    Card Should Say    book-1-place    تابع القراءة: جزء 1، صفحة 6
    Text Should Be    books-recent-also    وقرأت أيضًا: جزء 3، صفحة 126
    ${kept}=    Execute Javascript    return JSON.parse(localStorage.getItem("talib.recent"))[0]
    Should Be Equal    ${{ ($kept["part"], $kept["page"], $kept["also"]["page"]) }}    ${{ (1, 6, 126) }}

A Heading Is Told By The Page Of The First Text Under It
    Keep A Place    {"book":"فتح الباري شرح صحيح البخاري","bookId":${FATH},"id":${HEADING},"number":"","title":"باب"}
    Press    books-tab-services
    Card Should Say    book-${FATH}-place    تابع القراءة: جزء 5، صفحة 7

A Text Without A Page Has No Page Told
    Keep A Place    {"book":"ب","bookId":${PLACES},"id":${NO PAGE},"number":"","title":"كلام"}
    Press    books-tab-services
    Card Should Say    book-${PLACES}-place    تابع القراءة
    Text Should Be    books-recent-place    كلام


*** Keywords ***
Keep No Place
    [Documentation]    Nothing read, one tab on the books.
    Execute Javascript    localStorage.removeItem("talib.recent"); location.hash = "#/books"; location.reload();
    Wait For Absent    books-recent
    Wait For    book-1

Keep A Place
    [Documentation]    What the reader keeps, one item written as an older version did; then the books.
    [Arguments]    ${item: str}
    Execute Javascript
    ...    localStorage.setItem("talib.recent", "[" + arguments[0] + "]"); location.hash = "#/books"; location.reload();
    ...    ARGUMENTS    ${item}
    Wait For    books-recent

Card Should Say
    [Documentation]    The place on a book's card, whole inside the card.
    [Arguments]    ${id: str}    ${words: str}
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    ${id}    ${words}
    ${inside}=    Execute Javascript
    ...    const line = document.querySelector('[data-robotframework-id="${id}"]').getBoundingClientRect();
    ...    const slot = document.querySelector('[data-robotframework-id="${id}"]').closest(".slot").getBoundingClientRect();
    ...    return line.left >= slot.left && line.right <= slot.right;
    Should Be True    ${inside}    the place is out of its card
