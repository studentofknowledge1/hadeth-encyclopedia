*** Settings ***
Documentation       UI: «الشرح» lists the hadith's own commentaries and those of the other hadiths
...                 of its takhreej groups, by book, its own the first of theirs. What is expected for Sahih
...                 al-Bukhari 1 and Sahih Muslim 1218 is kept in files-to-compare/expected: the books and their
...                 texts by part and page, in order. Each is a closed line; a
...                 click opens its text in its place.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/paragraphs.resource
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    services


*** Test Cases ***
The Commentaries Are The Expected Ones, By Book In Order
    [Documentation]    Sahih al-Bukhari 1: 23 texts of 9 books, where only its own two were shown.
    ${json}=    Get File    ${FILES_DIR}/expected/commentaries-bukhari-1.json
    Show Commentaries    5
    ${shown}=    Shown Commentaries
    Should Be Equal    ${shown}    ${{ json.loads($json) }}

A Long List Comes A Page At A Time, The Book Named On Each
    [Documentation]    Sahih Muslim 1218: 131 texts of 13 books, over three pages.
    ${json}=    Get File    ${FILES_DIR}/expected/commentaries-muslim-1218.json
    Show Commentaries    15048
    VAR    @{pages}=    @{EMPTY}
    FOR    ${page}    IN    1    2    3
        IF    ${page} > 1
            Turn To Page    css:[data-robotframework-id="services-pager"]    ${page}
        END
        Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    services-commentary
        ...    ${{ 50 if int($page) < 3 else 31 }}
        ${shown}=    Shown Commentaries
        Should Not Be Equal    ${shown}[0][0]    ${None}    page ${page} does not name its first book
        Append To List    ${pages}    ${shown}
    END
    ${texts}=    Evaluate    [[b, t] for p in $pages for b, ts in p for t in ts]
    ${expected}=    Evaluate    [[b, t] for b, ts in json.loads($json) for t in ts]
    Should Be Equal    ${texts}    ${expected}

A Click Opens A Text In Its Place, And Closes It
    [Documentation]    The second text of فتح الباري, on البخاري 54: whole, under its line, the others still closed. From
    ...    far down in it its line is at the top, and closing it leaves the line in sight.
    ${texts}=    Api Get    /v1/nodes/texts?ids=344955
    Show Commentaries    5
    Count Should Be    services-text    0
    Click Element    xpath:(//*[@data-robotframework-id="services-commentary"])[2]
    Wait For    services-text
    Count Should Be    services-text    1
    ${shown}=    Paragraphs Copied From    [data-robotframework-id="services-text"] .text
    ${source}=    Paragraphs Of The Source    ${texts}[0][content]
    Lists Should Be Equal    ${shown}    ${source}
    Scroll To The End Of The Text Open
    ${open}=    Place Of The Second Line
    Should Be True    0 <= ${open} < 20    the line of the text open is ${open} px under the top
    Click Element    xpath:(//*[@data-robotframework-id="services-commentary"])[2]
    Wait For Absent    services-text
    ${closed}=    Place Of The Second Line
    Should Be True    0 <= ${closed} < 600    the line closed is ${closed} px under the top

A Line's Reference Is One As Everywhere
    [Documentation]    Its card on hover; a click opens the book there.
    Show Commentaries    5
    VAR    ${ref: str}=    css:[data-robotframework-id="services-text-ref"][data-node="358852"]
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-text-ref"][data-node="358852"]').scrollIntoView({block: "center"});
    Sleep    500 ms    reason=a card closes on a scroll: it ends before the pointer comes
    Reference Card Should Show    ${ref}    المنهاج في شرح صحيح مسلم بن الحجاج 13/47
    Press Keys    None    ESCAPE

An Only Commentary Is Open
    [Documentation]    Jami al-Tirmidhi 1427 (1439 of its first numbering): one text there too, nothing to choose from.
    Show Fresh    /node/98609
    Press    services-sharh
    Wait For    services-text
    Count Should Be    services-text    1
    Count Should Be    services-commentary    0
    ${place: str}=    Text Of    services-text-ref
    Should Start With    ${place}    تحفة الأحوذي شرح سنن الترمذي

The Commentaries Read In The Three Themes
    [Documentation]    Screenshots of the list, light, dark and calm, one text open, in the app's Arabic digits.
    [Setup]    Use Arabic Digits
    Show Commentaries    5
    Element Should Contain    css:[data-robotframework-id="services-text-ref"]    ١/٥١٨
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    commentaries-light.png
    Screenshot In Theme    dark    commentaries-dark.png
    Screenshot In Theme    calm    commentaries-calm.png
    Click Element    xpath:(//*[@data-robotframework-id="services-commentary"])[2]
    Wait For    services-text
    Screenshot In Theme    light    commentaries-open.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Commentaries
    [Documentation]    The hadith with «الشرح» open in the panel, its lines shown.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-sharh
    Wait For    services-commentary

Shown Commentaries
    [Documentation]    The books of the page in their order, each [title, [part/page, …]].
    ${rows}=    Execute Javascript
    ...    const one = (e, id) => e.querySelector('[data-robotframework-id="' + id + '"]')?.textContent ?? null;
    ...    const plain = (t) => t && t.replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim();
    ...    const books = [];
    ...    for (const row of document.querySelectorAll('[data-robotframework-id="services-content"] .links > li')) {
    ...    const book = plain(one(row, "services-commentary-book"));
    ...    if (book !== null || books.length === 0) books.push([book, []]);
    ...    books[books.length - 1][1].push(plain(one(row, "services-text-ref")));
    ...    }
    ...    return books;
    RETURN    ${rows}

Scroll To The End Of The Text Open
    [Documentation]    Its last line at the bottom of the window.
    Execute Javascript
    ...    const text = document.querySelector('[data-robotframework-id="services-text"]');
    ...    const box = document.querySelector(".reader");
    ...    box.scrollTop += text.getBoundingClientRect().bottom - box.getBoundingClientRect().bottom;

Place Of The Second Line
    [Documentation]    How far the line of the second text is under the top of the page's part shown.
    ${top}=    Execute Javascript
    ...    const line = document.querySelectorAll('[data-robotframework-id="services-commentary"]')[1];
    ...    return line.getBoundingClientRect().top - document.querySelector(".reader").getBoundingClientRect().top;
    RETURN    ${top}
