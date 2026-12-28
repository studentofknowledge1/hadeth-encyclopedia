*** Settings ***
Documentation       UI: the place a book is read at («تابع القراءة»): only reading on moves it, a text
...                 looked up does not; it keeps its line, after a restart too; a book being read has one tab.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Start With No Place
Test Tags           ui    books


*** Variables ***
${BUKHARI}      book-1
# صحيح البخاري 3401, a long hadith (its next text is 3402's)
${LONG}         3401
${LONG PLACE}    تابع القراءة: جزء 4، صفحة 154


*** Test Cases ***
The Card Of A Book Goes Back To Its Tab And Its Line
    [Documentation]    The line at the top of the view is the same when the book's card is clicked again, in the same tab.
    ${line}=    Read To A Line In    ${LONG}
    Go To The Books
    The Card Should Say    ${LONG PLACE}
    Press    ${BUKHARI}
    Top Line Should Be    ${line}
    Open Tabs Should Be    2

The Line Is Kept After A Restart At Another Width
    ${line}=    Read To A Line In    ${LONG}
    Close The App
    Open The App On    /books
    Set Window Size    1024    700
    Press    books-recent-item
    Top Line Should Hold    ${line}
    [Teardown]    Set Window Size    1280    800

A Text Looked Up Does Not Move The Place
    [Documentation]    A text opened by its address, as a search's result is, then the next: a second place beside the first.
    Read To A Line In    ${LONG}
    Show    /node/5
    Wait For    viewer-next
    Go To The Books
    The Card Should Say    ${LONG PLACE}
    Wait For Absent    books-recent-also
    Show    /node/5
    Press    viewer-next
    Go To The Books
    The Card Should Say    ${LONG PLACE}
    Wait For    books-recent-also

The Next Text Starts At Its Top
    Read To A Line In    ${LONG}
    Execute Javascript    document.querySelector('[data-robotframework-id="viewer-next"]').click()
    Wait Until Keyword Succeeds    10s    200 ms    Reader Should Be At Its Top


*** Keywords ***
Start With No Place
    [Documentation]    One tab on the books, and nothing read.
    Execute Javascript    localStorage.removeItem("talib.recent"); location.hash = "#/books"; location.reload();
    Wait For Absent    books-recent
    Wait For    ${BUKHARI}

Go To The Books
    [Documentation]    The books, by the side menu: the tab on them, or the tab shown.
    Press    nav-books
    Wait For    ${BUKHARI}

Read To A Line In
    [Documentation]    Opens صحيح البخاري from its card, goes to a hadith by its number and scrolls: the words at the top.
    [Arguments]    ${number: str}
    Press    ${BUKHARI}
    Wait For    viewer-content
    Enter    viewer-jump    ${number}
    Press    viewer-jump-go
    Wait Until Element Contains    css:[data-robotframework-id="viewer-number"]    ${number}    timeout=10s
    Wait Until Keyword Succeeds    10s    200 ms    Reader Should Be At Its Top
    Execute Javascript    document.querySelector(".reader").scrollTop = 700
    Sleep    500 ms    reason=the scroll's event keeps the line
    ${line}=    Top Line
    RETURN    ${line}

The Card Should Say
    [Documentation]    The place on the book's card (the driver gives no text of a line cut with an ellipsis: its content).
    [Arguments]    ${place: str}
    ${said}=    Get Element Attribute    css:[data-robotframework-id="${BUKHARI}-place"]    textContent
    Should Be Equal    ${said}    ${place}

Reader Should Be At Its Top
    [Documentation]    The reader's scroll is at its start.
    ${top: int}=    Execute Javascript    return Math.round(document.querySelector(".reader").scrollTop)
    Should Be Equal As Integers    ${top}    0

Top Line
    [Documentation]    The first letters of the first line seen whole in the reader, joiners and marks left out.
    ${line}=    Execute Javascript
    ...    const top = document.querySelector(".reader").getBoundingClientRect().top;
    ...    const text = document.querySelector('[data-robotframework-id="viewer-content"]');
    ...    const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT); let out = "";
    ...    while (walker.nextNode() && out.length < 60) { const n = walker.currentNode;
    ...    if (n.parentElement.closest(".pg")) continue;
    ...    for (let i = 0; i < n.data.length && out.length < 60; i++) { if (!/\\p{L}/u.test(n.data[i])) continue;
    ...    const r = document.createRange(); r.setStart(n, i); r.setEnd(n, i + 1); const b = r.getBoundingClientRect();
    ...    if ((b.top + b.bottom) / 2 >= top) out += n.data[i]; } } return out;
    RETURN    ${line}

Top Line Should Be
    [Documentation]    The words at the top of the reader become these.
    [Arguments]    ${line: str}
    Wait Until Keyword Succeeds    10s    300 ms    Top Line Is    ${line}

Top Line Is
    [Documentation]    The words at the top of the reader are these now.
    [Arguments]    ${line: str}
    ${now}=    Top Line
    Should Be Equal    ${now}    ${line}

Top Line Should Hold
    [Documentation]    At another width the line at the top holds the first letters of the line that was there.
    [Arguments]    ${line: str}
    Wait Until Keyword Succeeds    10s    300 ms    Top Line Holds    ${line}

Top Line Holds
    [Documentation]    The words at the top of the reader hold the first letters of these now.
    [Arguments]    ${line: str}
    ${now}=    Top Line
    Should Contain    ${now}    ${line}[:8]

Open Tabs Should Be
    [Documentation]    The tabs open, the first included.
    [Arguments]    ${count: int}
    ${tabs: int}=    Get Element Count    css:[data-robotframework-id="tabs"] [role=tab]
    Should Be Equal As Integers    ${tabs}    ${count}
