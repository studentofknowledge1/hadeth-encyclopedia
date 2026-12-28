*** Settings ***
Documentation       UI: «متفق» of مقارنة المصنفات shows each hadith with the same hadith of the other books beside it, as
...                 the takhreej groups of the data give them (the two Sahihs compared showed the
...                 hadiths of البخاري alone); «زوائد» says that nothing is beside them.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /compare
Suite Teardown      Close The App
Test Setup          One Tab On The Comparison
Test Tags           ui    compare


*** Test Cases ***
Each Hadith Of البخاري Has The One Of مسلم Beside It
    [Documentation]    The user's own comparison, from the choice of the books alone: the first page's twenty hadiths, each
    ...    with the nearest one of مسلم on its left, their matns beginning at one height, their references told.
    Compare The Books    صحيح البخاري    صحيح مسلم
    ${agreed}=    Api Get    /v1/books/1/compare?with=2&show=agreed
    ${expected}=    Counterparts Of    ${agreed}[:20]    2
    ${pairs}=    Pairs Shown
    Should Be Equal    ${{ [(p["own"], p["beside"][0]["id"]) for p in $pairs] }}
    ...    ${{ [(e["id"], e["counterparts"][0]["id"]) for e in $expected] }}
    FOR    ${pair}    IN    @{pairs}
        VAR    ${beside}=    ${pair}[beside][0]
        Should Be True    ${beside}[right] <= ${pair}[left]    ${pair}[own]: not on its left
        Should Be True    abs(${beside}[top] - ${pair}[top]) < 2    ${pair}[own]: the matns begin at two heights
        Should Start With    ${pair}[where]    صحيح البخاري 1/
        Should Match Regexp    ${beside}[where]    ^صحيح مسلم \\d/\\d+ برقم \\d+$
        Should Not Be Empty    ${beside}[text]
    END
    Number Should Be    compare-total    ${{ len($agreed) }}

The Words That Differ Are Marked
    [Documentation]    البخاري 1 and مسلم 1907: «بِالنِّيَّاتِ» is marked on one side, «بِالنِّيَّةِ» on the other, «إِنَّمَا
    ...    الْأَعْمَالُ» on neither; the data's word on the two is said.
    Compare The Books    صحيح البخاري    صحيح مسلم
    ${agreed}=    Api Get    /v1/books/1/compare?with=2&show=agreed
    ${first}=    Counterparts Of    ${agreed}[:1]    2
    ${pairs}=    Pairs Shown
    Should Contain    ${{ " ".join($pairs[0]["differs"]) }}    النيات
    Should Contain    ${{ " ".join($pairs[0]["beside"][0]["differs"]) }}    النية
    Should Not Contain    ${{ " ".join($pairs[0]["differs"]) }}    الأعمال
    Should Be Equal    ${{ " ".join($pairs[0]["beside"][0]["note"].split()) }}
    ...    ${{ " ".join($first[0]["counterparts"][0]["note"].split()) }}

Every Other Place Of The Hadith Is One Click Away
    [Documentation]    A hadith that مسلم has more than once shows their count, and each in its place by one click, the
    ...    nearest first; the one chosen is still there when the person comes back.
    Compare The Books    صحيح البخاري    صحيح مسلم
    ${agreed}=    Api Get    /v1/books/1/compare?with=2&show=agreed
    ${expected}=    Counterparts Of    ${agreed}[:20]    2
    ${at}=    Evaluate    next(i for i, e in enumerate($expected) if 3 <= len(e["counterparts"]) <= 9)
    VAR    ${all}=    ${expected}[${at}][counterparts]
    VAR    ${row}=    css:[data-node="${expected}[${at}][id]"][data-robotframework-id="compare-pair"]
    ${n}=    Get Element Attribute    ${row} [data-robotframework-id="compare-places"]    data-value
    Should Be Equal As Integers    ${n}    ${{ len($all) }}
    FOR    ${i}    IN RANGE    ${{ len($all) }}
        Click Element    ${row} [data-robotframework-id="compare-place"]:nth-of-type(${i + 1})
        Wait Until Keyword Succeeds    5s    100 ms    Beside Should Be    ${at}    ${all}[${i}][id]
    END
    Click Element    ${row} [data-robotframework-id="compare-counterpart"] [data-robotframework-id="compare-ref"]
    Wait For    viewer-screen
    Location Hash Should Be    \#/node/${all}[-1][id]
    Press    tab-0-show
    Wait For    compare-matn
    Wait Until Keyword Succeeds    5s    100 ms    Beside Should Be    ${at}    ${all}[-1][id]

The Page And The Text Opened Are Kept
    [Documentation]    The second page, a hadith opened from it, and back: the second page is shown again, the hadith opened
    ...    marked.
    Compare The Books    صحيح البخاري    صحيح مسلم
    ${agreed}=    Api Get    /v1/books/1/compare?with=2&show=agreed
    Turn To Page    css:[data-robotframework-id="compare-pager"]    2
    Wait Until Keyword Succeeds    10s    200 ms    First Pair Should Be    ${agreed}[20]
    Click Element    css:[data-node="${agreed}[21]"][data-robotframework-id="compare-own"] [data-robotframework-id="compare-ref"]
    Wait For    viewer-screen
    Location Hash Should Be    \#/node/${agreed}[21]
    Press    tab-0-show
    Wait For    compare-matn
    First Pair Should Be    ${agreed}[20]
    ${marked}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="compare-pairs"] .opened')].map((e) => +e.dataset.node);
    Should Be Equal    ${marked}    ${{ [$agreed[21]] }}

Resting On A Reference Shows The Whole Text
    Compare The Books    صحيح البخاري    صحيح مسلم
    Mouse Over    css:[data-robotframework-id="compare-counterpart"] [data-robotframework-id="compare-ref"]
    Wait For    reference-card
    ${shown}=    Get Element Attribute    css:[data-robotframework-id="reference-card"]    data-node
    ${beside}=    Get Element Attribute    css:[data-robotframework-id="compare-counterpart"]    data-node
    Should Be Equal    ${shown}    ${beside}
    Text Should Contain    reference-card-title    صحيح مسلم

What Is Only In The First Book Has Nothing Beside It
    [Documentation]    «زوائد» says so in a line, and no empty column is drawn; the texts alone are listed and counted, not
    ...    the titles of the parts and chapters (4,143 of the 5,841 rows before).
    Compare The Books    صحيح البخاري    صحيح مسلم
    Press    compare-mode-additions
    ${only}=    Api Get    /v1/books/1/compare?with=2&show=additions&texts_only=true
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    compare-total    ${{ len($only) }}
    Text Should Contain    compare-summary    ليس لها نظير في صحيح مسلم، فلا شيء بجانبها.
    Wait For    nodes-item
    Page Should Not Contain Element    css:[data-robotframework-id="compare-pair"]

One Under The Other Where Two Do Not Fit
    [Documentation]    1024x600: side by side; the same at 150%: the hadith of مسلم under that of البخاري, no text cut.
    [Setup]    Run Keywords    One Tab On The Comparison    AND    Set Window Size    1024    600
    Compare The Books    صحيح البخاري    صحيح مسلم
    ${wide}=    Pairs Shown
    Should Be True    ${wide}[0][beside][0][right] <= ${wide}[0][left]
    Execute Javascript    document.documentElement.style.setProperty("--ui-scale", "1.5")
    Wait Until Keyword Succeeds    5s    200 ms    The One Of مسلم Should Be Under
    [Teardown]    Run Keywords
    ...    Execute Javascript    document.documentElement.style.removeProperty("--ui-scale")
    ...    AND    Set Window Size    1280    800

Each Of Several Books Has Its Column, Or Is One Click Away
    [Documentation]    مسند أحمد against five books in a window of 1280: two of them beside each hadith, and a row of the
    ...    five; one more click shows another, each with the hadith the data gives.
    [Setup]    Run Keywords    One Tab On The Comparison    AND    Set Window Size    1280    800
    Compare The Books    مسند أحمد    صحيح البخاري    صحيح مسلم    سنن أبي داود    جامع الترمذي    سنن النسائي
    ${agreed}=    Api Get    /v1/books/8/compare?with=1,2,3,4,5&show=agreed
    ${first}=    Counterparts Of    ${agreed}[:1]    1,2,3,4,5
    ${nearest}=    Evaluate    {c["book_id"]: c["id"] for c in reversed($first[0]["counterparts"])}
    # each book checked is compared at once: the pairs of the first ones stand until those of the five come
    Wait Until Keyword Succeeds    15s    200 ms    First Pair Should Have Beside    ${{ [$nearest[1], $nearest[2]] }}
    Press    compare-beside-5
    Wait Until Keyword Succeeds    5s    200 ms    Books Beside Should Be    ${{ [2, 5] }}
    Wait Until Keyword Succeeds    5s    200 ms    First Pair Should Have Beside    ${{ [$nearest[2], $nearest[5]] }}


*** Keywords ***
One Tab On The Comparison
    [Documentation]    The first tab alone, on the comparison before a choice.
    WHILE    True    limit=20
        ${tabs}=    Execute Javascript    return document.querySelectorAll('[role=tab][id^="tab-"]').length
        IF    ${tabs} <= 1    BREAK
        Press    tab-1-close
    END
    Show Fresh    /compare

Compare The Books
    [Documentation]    The hadiths of a book against others, from the choice of the books; a build that has the button
    ...    «قارن» is told to compare.
    [Arguments]    ${book: str}    @{others: str}
    Choose Option    compare-book    ${book}
    Check Books    compare-others    @{others}
    ${button}=    Count Of    compare-run
    IF    ${button} > 0    Press    compare-run
    Wait Until Element Is Visible    css:[data-robotframework-id="compare-matn"]    timeout=10s
    ...    error=no hadith is shown with another beside it

Counterparts Of
    [Documentation]    The hadiths with those of the books the data ties to them, as the API gives them.
    [Arguments]    ${ids: list}    ${books: str}
    ${found}=    Api Get    /v1/hadith/counterparts?ids=${{ ",".join(map(str, $ids)) }}&books=${books}
    RETURN    ${found}

First Pair Should Have Beside
    [Documentation]    The hadiths beside the first one of the page.
    [Arguments]    ${ids: list}
    ${pairs}=    Pairs Shown
    Should Be Equal    ${{ [b["id"] for b in $pairs[0]["beside"]] }}    ${ids}

Pairs Shown
    [Documentation]    The pairs of the page: the hadith and what is beside it, each with its place on the screen, its
    ...    reference, its matn and the words marked in it.
    ${pairs: list}=    Execute Javascript
    ...    const at = (e, id) => e.querySelector('[data-robotframework-id="' + id + '"]');
    ...    const text = (e) => (e === null ? "" : e.textContent.replace(/[\\u200c\\u200e\\u200f]/g, "").trim());
    ...    const bare = (s) => s.replace(/[\\u064b-\\u0652]/g, "");
    ...    const cell = (e) => {
    ...    const box = e.getBoundingClientRect();
    ...    return {
    ...    id: +e.dataset.node, left: Math.round(box.left), right: Math.round(box.right), foot: box.bottom, head: box.top,
    ...    top: at(e, "compare-matn").parentElement.getBoundingClientRect().top,
    ...    where: text(at(e, "compare-ref")), note: text(at(e, "compare-note")), text: text(at(e, "compare-matn")),
    ...    differs: [...e.querySelectorAll('[data-robotframework-id="compare-differs"]')].map((x) => bare(text(x))),
    ...    };
    ...    };
    ...    return [...document.querySelectorAll('[data-robotframework-id="compare-pair"]')].map((p) => ({
    ...    own: +p.dataset.node, ...cell(at(p, "compare-own")),
    ...    beside: [...p.querySelectorAll('[data-robotframework-id="compare-counterpart"]')].map(cell),
    ...    }));
    Should Not Be Empty    ${pairs}
    RETURN    ${pairs}

Beside Should Be
    [Documentation]    The hadith shown beside that of a row (from 0).
    [Arguments]    ${row: int}    ${id: int}
    ${pairs}=    Pairs Shown
    Should Be Equal As Integers    ${pairs}[${row}][beside][0][id]    ${id}

First Pair Should Be
    [Documentation]    The hadith of the first row.
    [Arguments]    ${id: int}
    ${pairs}=    Pairs Shown
    Should Be Equal As Integers    ${pairs}[0][own]    ${id}

Books Beside Should Be
    [Documentation]    The books whose hadiths are beside the first one.
    [Arguments]    ${books: list}
    ${shown}=    Execute Javascript
    ...    const row = document.querySelector('[data-robotframework-id="compare-pair"]');
    ...    return [...row.querySelectorAll('[data-robotframework-id="compare-counterpart"]')].map((e) => +e.dataset.book);
    Should Be Equal    ${shown}    ${books}

The One Of مسلم Should Be Under
    [Documentation]    In each row the second text begins where the first ends, at the same edges.
    ${pairs}=    Pairs Shown
    FOR    ${pair}    IN    @{pairs}
        Should Be True    ${pair}[beside][0][head] >= ${pair}[foot] - 1
        Should Be True    abs(${pair}[beside][0][left] - ${pair}[left]) <= 1
    END
