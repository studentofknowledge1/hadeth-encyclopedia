*** Settings ***
Documentation       UI: a result opens at the words searched: the one text with
...                 «اطلبوا العلم ولو بالصين» has it at its end, and once opened at its start, some 80 notches of the wheel
...                 above. The first word marked is in view, with text over it, or, of words found apart, the first where
...                 most of them stand together; what the person scrolled to is kept.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Tags           ui    search


*** Variables ***
${HIT: str}         css:[data-robotframework-id="search-hit"]
${WORDS: str}       اطلبوا العلم ولو بالصين
# مسند البزار 81, 14,000 letters with their marks: the words are in its last lines
${BAZZAR}           book-19
${LONG}             81


*** Test Cases ***
A Long Text Opens At The Words Searched
    Open The First Hit Of    ${WORDS}
    The Words Should Be In View
    ${top}=    Scroll Of The Reader
    Should Be True    ${top} > 2000    the text opened at ${top}, not at its last lines
    Capture Page Screenshot    search-opens-at-words.png

Words Found Apart Open Where They Stand Together
    [Documentation]    «أبو العاتكة لا يدرى»: «أبو» is in the chain at the head of the text too, and it opened there. The
    ...    words stand together near its end, and the first of them there is in view.
    Open The First Hit Of    ابو العاتكة لا يدرى
    Wait Until Keyword Succeeds    10s    200 ms    The Reader Is Far Down
    ${near}=    Execute Javascript
    ...    const box = document.querySelector(".reader").getBoundingClientRect();
    ...    return [...document.querySelectorAll('[data-robotframework-id="viewer-content"] mark')].filter((m) => {
    ...    const r = m.getBoundingClientRect(); return r.top >= box.top && r.bottom <= box.bottom; })
    ...    .map((m) => m.textContent.trim()).join(" ");
    ${near}=    Evaluate    __import__("re").sub("[\u064b-\u0652]", "", $near)
    Should Contain    ${near}    العاتكة
    Should Contain    ${near}    يدرى

A Result Whose Words Are Not In The Hadith Has No Line Of Soundness
    [Documentation]    مسند البزار 81: the words stand in what its compiler says after its hadith, on whose soundness the
    ...    line is. The text itself says it, under the hadith.
    Open The First Hit Of    ${WORDS}
    Wait For    soundness-text
    Press    tab-0
    Wait For    search-hit
    Sleep    1s    the lines come after the results
    ${lines}=    Execute Javascript
    ...    const card = document.querySelector('[data-robotframework-id="search-hit"]').closest("li, .card");
    ...    return card.querySelectorAll('[data-robotframework-id^="soundness-"]').length;
    Should Be Equal As Integers    ${lines}    0

The Place Left Is Kept By The Tab
    [Documentation]    Scrolled to another place, the text is there when its tab is shown again, not at the words.
    Open The First Hit Of    ${WORDS}
    The Words Should Be In View
    ${left}=    Scroll The Reader To    1200
    Press    tab-0
    Wait For Absent    viewer-screen
    Press    tab-1
    The Reader Should Stay At    ${left}
    Press    tab-0
    Wait For Absent    viewer-screen

The Next Result Opens At Its Words And Back Keeps The Place
    Open The First Hit Of    ${WORDS}
    The Words Should Be In View
    ${left}=    Scroll The Reader To    900
    FOR    ${place}    IN RANGE    2    5
        Press    results-next
        The Hit After Should Be Shown    ${place}
        The Words Should Be In View
    END
    FOR    ${_}    IN RANGE    3
        Press    top-back
    END
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-number    ${LONG}
    The Reader Should Stay At    ${left}

A Text Whose Words Are In View Does Not Move
    Open The First Hit Of    إنما الأعمال بالنيات
    The Words Should Be In View
    The Reader Should Stay At    ${0}

The Next Text Of The Book Starts At Its Top
    [Documentation]    «التالي» reads on: it is no result, though its words are marked too.
    Open The First Hit Of    ${WORDS}
    The Words Should Be In View
    Press    viewer-previous
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-number    79
    The Reader Should Stay At    ${0}

The Place The Book Is Read At Is Not Moved
    [Documentation]    The text found is the one the book is read at, its tab still open: it opens at the words, and
    ...    «تابع القراءة» goes back to the line it was left at.
    Read The Book At The Text
    ${left}=    Scroll The Reader To    700
    ${kept}=    Execute Javascript    return localStorage.getItem("talib.recent")
    Open The First Hit Of    ${WORDS}    fresh=${False}
    The Words Should Be In View
    Scroll The Reader To    1500
    ${now}=    Execute Javascript    return localStorage.getItem("talib.recent")
    Should Be Equal    ${now}    ${kept}
    Press    nav-books
    Wait For    books-recent-item
    Press    books-recent-item
    Wait For    viewer-content
    The Reader Should Stay At    ${left}


*** Keywords ***
Open The First Hit Of
    [Documentation]    Searches in its own tab, the others closed (`fresh`) or not, and opens the first hit.
    [Arguments]    ${text: str}    ${fresh: bool}=${True}
    IF    ${fresh}
        ${tabs}=    Count Of Tabs
        FOR    ${_}    IN RANGE    ${tabs - 1}
            Press    tab-1-close
        END
        Show Fresh    /search
    ELSE
        Press    nav-search
    END
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Element Is Visible    ${HIT}    timeout=20s
    Wait For Condition    return !document.querySelector('[data-robotframework-id="search-run"][aria-busy="true"]')
    Click Element    ${HIT}
    Wait For    viewer-content

The Reader Is Far Down
    [Documentation]    Its scroll, over 1000.
    ${top: int}=    Scroll Of The Reader
    Should Be True    ${top} > 1000    the text opened at ${top}

Read The Book At The Text
    [Documentation]    The book opened from its card, with no place kept in any, and the text by its number.
    Execute Javascript    localStorage.removeItem("talib.recent"); location.hash = "#/books"; location.reload();
    Wait For    ${BAZZAR}
    Press    ${BAZZAR}
    Wait For    viewer-content
    Enter    viewer-jump    ${LONG}
    Press    viewer-jump-go
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-number    ${LONG}
    The Reader Should Stay At    ${0}

The Hit After Should Be Shown
    [Documentation]    The result bar says a place, or the first ones of the next tier: another text than before is shown.
    [Arguments]    ${place: int}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    results-position    ${place - 1}
    Sleep    300 ms    the text itself comes after the bar's number

The Words Should Be In View
    [Documentation]    A word marked is seen whole in the reader, and once the text is at rest still is; over it there is
    ...    text, or the head of the page when nothing moved.
    Wait Until Keyword Succeeds    10s    200 ms    A Word Marked Is In View
    Sleep    1s    the grades and the contents come later and may move the text
    A Word Marked Is In View

A Word Marked Is In View
    [Documentation]    Where they are now, each from the top of the reader and from its foot.
    ${at}=    Execute Javascript
    ...    const box = document.querySelector(".reader").getBoundingClientRect();
    ...    return [...document.querySelectorAll('[data-robotframework-id="viewer-content"] mark')].map((m) => {
    ...    const w = m.getBoundingClientRect(); return [w.top - box.top, box.bottom - w.bottom]; });
    Should Be True    any(a >= 30 and b >= 0 for a, b in $at)    the words are at ${at}

Scroll Of The Reader
    [Documentation]    Its scroll now, in whole pixels.
    ${top: int}=    Execute Javascript    return Math.round(document.querySelector(".reader").scrollTop)
    RETURN    ${top}

Scroll The Reader To
    [Documentation]    As the person does; gives where it is.
    [Arguments]    ${to: int}
    Execute Javascript    document.querySelector(".reader").scrollTop = ${to}
    Sleep    500 ms    the scroll's event keeps the line
    ${top: int}=    Scroll Of The Reader
    RETURN    ${top}

The Reader Should Stay At
    [Documentation]    The reader comes to a scroll, give or take a line (a line is kept, not a pixel), and stays there.
    [Arguments]    ${at: int}
    Wait Until Keyword Succeeds    10s    200 ms    The Reader Is At    ${at}
    Sleep    1s    the words marked and the contents come later
    The Reader Is At    ${at}

The Reader Is At
    [Documentation]    The scroll now; the top itself has no give.
    [Arguments]    ${at: int}
    ${top}=    Scroll Of The Reader
    ${give}=    Evaluate    70 if ${at} else 0
    Should Be True    abs(${top} - ${at}) <= ${give}    the reader is at ${top}, not at ${at}
