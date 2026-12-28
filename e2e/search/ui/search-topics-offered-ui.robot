*** Settings ***
Documentation       UI: words that name a topic («بر الوالدين») are offered it in one quiet line over the results of بحث نصي,
...                 with its count: the phrase is in 60 texts, the topic holds 1,246, those that say it otherwise too. Who
...                 did not know of the topics was never led to one. A wrong offer is worse than none: the words of a
...                 hadith have no line, nor has the page before a search.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Setup          Show An Empty Form
Test Tags           ui    search


*** Variables ***
${TOPIC: str}       css:[data-robotframework-id="search-topic-offered"]


*** Test Cases ***
The Topic The Words Name Is Offered With Its Count
    [Documentation]    The count is what the click finds: the topic alone, all of it, in a new step. Back finds the
    ...    phrase again with its line.
    Search By Enter    بر الوالدين
    ${phrase: str}=    Text Of    search-total
    Topics Offered Should Be    موضوع:    بر الوالدين (1,246)
    Click Element    ${TOPIC}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    1246
    Text Should Contain    search-topic    بر الوالدين
    Count Should Be    search-topics    0
    ${typed: str}=    Value Of    search-text
    Should Be Empty    ${typed}
    Capture Page Screenshot    search-topics-clicked.png
    Click Element    css:[data-robotframework-id="top-back"]
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    search-total    ${phrase}
    Topics Offered Should Be    موضوع:    بر الوالدين (1,246)

Inside A Topic The Two Sahihs Come First
    [Documentation]    The hits of a topic are in the order of the books: صحيح البخاري, صحيح مسلم, موطأ مالك, then the
    ...    others, over the pages.
    Search By Enter    بر الوالدين
    Click Element    ${TOPIC}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    1246
    VAR    @{books: str}=    @{EMPTY}
    FOR    ${page}    IN RANGE    1    5
        IF    ${page} > 1    Show The Page Of Hits    ${page}
        ${these: list}=    Books Of The Hits
        VAR    @{books: str}=    @{books}    @{these}
    END
    ${books: list}=    Evaluate    list(dict.fromkeys($books))
    Should Be Equal    ${books}[:4]    ${{ ["صحيح البخاري", "صحيح مسلم", "موطأ مالك", "المنتقى"] }}

What People Look For Has Its Topic
    [Template]    Words Should Be Offered
    باب الغيبة    موضوع:    من الأخلاق الذميمة الغيبة (281)
    عذاب القبر    مواضيع:    ثبوت عذاب القبر (842)    التعوذ من عذاب القبر (476)
    صيام رمضان    موضوع:    صوم رمضان (8,009)
    فضل القرآن    موضوع:    فضائل القرآن (1,426)
    الإيمان    موضوع:    الإيمان (39,944)

The Words Of A Hadith And A Word Of Another Sense Have No Line
    [Template]    Words Should Have No Topic
    إنما الأعمال بالنيات
    لا يؤمن أحدكم حتى يحب لأخيه
    الدين النصيحة
    الطهور شطر الإيمان
    كلكم راع
    البر حسن الخلق
    اتق الله حيثما كنت
    لا ضرر ولا ضرار
    الحسن
    الحمى

A Book Alone Has The Texts Of The Topic That Are In It
    [Documentation]    The count is of the books searched, and a search narrowed by another phrase has no line.
    Search By Enter    بر الوالدين
    Search In The Book    صحيح مسلم
    ${muslim: int}=    Total Of    exact    ${EMPTY}    nearest    book_ids=${{ [2] }}    subjects=${{ [{"id": 39709}] }}
    Topics Offered Should Be    موضوع:    بر الوالدين (${muslim})
    Click Element    ${TOPIC}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${muslim}
    Show An Empty Form
    Search By Enter    الصلاة
    Wait For    search-topics
    Search Also    الزكاة
    Wait For Absent    search-topics
    Close The Search Options

It Comes With The Results
    [Documentation]    The line is there when the first result is, never after it, and the page before a search has none.
    Count Should Be    search-topics    0
    Watch For The First Result
    Search By Enter    عذاب القبر
    ${with: bool}=    Execute Javascript    return window.offeredWithTheFirst;
    Should Be True    ${with}    the line came after the results

It Moves The Results By One Line In A Small Window
    [Documentation]    1024x600: one line high whatever the titles. Light and dark.
    [Setup]    Set Window Size    1024    600
    Use Arabic Digits
    Show An Empty Form
    Search By Enter    عذاب القبر
    Wait For    search-topics
    ${line: float}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-topics"]').getBoundingClientRect().height;
    Should Be True    ${line} < 40    the line is ${line} px high
    ${top: float}=    Top Of The First Hit
    Screenshot In Theme    light    search-topics-light.png
    Screenshot In Theme    dark    search-topics-dark.png
    Search By Enter    كلكم راع
    Wait For Absent    search-topics
    ${without: float}=    Top Of The First Hit
    Should Be True    ${top} - ${without} < 50    the results moved by ${{ $top - $without }} px
    [Teardown]    Run Keywords    Set Window Size    1280    800    AND    Light Theme And Latin Digits


*** Keywords ***
Open With The Usual Options
    [Documentation]    بحث نصي as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest    ${True}
    Close The Search Options

Show An Empty Form
    [Documentation]    بحث نصي with nothing in it and no line of topics.
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Press    search-clear
    Wait For Absent    search-topics

Search By Enter
    [Documentation]    The words typed, then Enter, and their hits waited for.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press Keys    css:[data-robotframework-id="search-text"]    RETURN
    Wait Until Element Contains    css:.summary    ${words}    timeout=10s
    Wait For    search-hit

Topics Offered Should Be
    [Documentation]    The line: its label, and each topic with its count, in order.
    [Arguments]    ${label: str}    @{topics: str}
    Wait For    search-topics
    ${said: list}=    Execute Javascript
    ...    const line = document.querySelector('[data-robotframework-id="search-topics"]');
    ...    const text = (e) => e.textContent.replace(/[\\u200c\\u200e\\u200f]/g, "").replace(/\\s+/g, " ").trim();
    ...    return [text(line.querySelector(".muted")), ...[...line.querySelectorAll("button")].map((b) =>
    ...    text(b.querySelector(".name")) + " " + text(b.querySelector(".num")))];
    Should Be Equal    ${said}    ${{ [$label, *$topics] }}

Words Should Be Offered
    [Documentation]    The line a search of the words has.
    [Arguments]    ${words: str}    ${label: str}    @{topics: str}
    Search By Enter    ${words}
    Topics Offered Should Be    ${label}    @{topics}

Words Should Have No Topic
    [Documentation]    A search of the words has no line, its results shown.
    [Arguments]    ${words: str}
    Search By Enter    ${words}
    Count Should Be    search-topics    0

Search In The Book
    [Documentation]    The search shown, in one book alone.
    [Arguments]    ${book: str}
    Press    search-books
    Wait For    search-books-find
    Enter    search-books-find    ${book}
    Press Keys    css:[data-robotframework-id="search-books-find"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    ${book}    timeout=10s

Show The Page Of Hits
    [Documentation]    The page turned to, its hits in place of those shown.
    [Arguments]    ${page: int}
    ${before: str}=    Text Of    search-hit
    Turn To Page    css:[data-robotframework-id="search-pager"]    ${page}
    Wait Until Keyword Succeeds    10s    100 ms    Text Should Not Be    search-hit    ${before}

Books Of The Hits
    [Documentation]    The books of the hits shown, each once, in their order.
    ${books: list}=    Execute Javascript
    ...    return [...new Set([...document.querySelectorAll('[data-robotframework-id="search-hit"] .chip')].map((c) => c.textContent.trim()))];
    RETURN    ${books}

Watch For The First Result
    [Documentation]    From now on, notes whether the line of the topics is there when the first result comes.
    Execute Javascript
    ...    window.offeredWithTheFirst = undefined;
    ...    const at = (id) => document.querySelector('[data-robotframework-id="' + id + '"]');
    ...    new MutationObserver((_, watcher) => { if (at("search-hit") === null) return;
    ...    window.offeredWithTheFirst = at("search-topics") !== null; watcher.disconnect(); })
    ...    .observe(document.body, {childList: true, subtree: true});

Top Of The First Hit
    [Documentation]    Where the first result begins.
    ${top: float}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-hit"]').getBoundingClientRect().top;
    RETURN    ${top}
