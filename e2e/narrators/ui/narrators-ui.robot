*** Settings ***
Documentation       UI: the narrators screen lists and filters the names and shows the panel of a narrator as talib-cli does.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Setup          Show Fresh    /narrators
Test Tags           ui    narrators


*** Test Cases ***
The List Shows A Page Of Fifty Names And The Total
    [Documentation]    The 30,087 names come 50 a page, every one reachable through the numbered pages under them.
    ${all}=    Api Get    /v1/views/RwahAbsName?limit=100000
    Wait For    narrators-table
    Wait Until Keyword Succeeds    10s    500 ms    Number Should Be    narrators-count    ${all}[total]
    Wait Until Keyword Succeeds    10s    500 ms    Count Should Be    narrators-row    50
    Element Attribute Value Should Be    css:[data-robotframework-id="narrators-pager"] [data-robotframework-id="pager-status"]
    ...    data-total    ${all}[total]

A Long List Of Teachers Is Read A Page At A Time
    [Documentation]    Every long list reads 50 rows a page through one
    ...    pager. The 1,494 teachers of 13901, in the app's Arabic digits: 50 rows and «الصفحة ١ من ٣٠ | ١–٥٠ من
    ...    ١٬٤٩٤», السابق waiting on the first page; page 2 shows rows 51-100 of talib-cli's list (the most hadiths
    ...    first) at the top of the list; a letter typed in the filter goes back to page 1.
    [Setup]    Use Arabic Digits
    ${rows}=    Api Get    /v1/views/RawiShyoukhSP?p1=13901&limit=2000
    Show    /narrator/13901
    Press    narrator-tab-teachers
    Wait Until Keyword Succeeds    10s    300 ms    Items Inside Should Be    narrator-teachers    50
    VAR    ${pager: str}=    css:[data-robotframework-id="narrator-people-pager"]
    Wait Until Keyword Succeeds    10s    300 ms    Pager Should Say    ${pager}    الصفحة ١ من ٣٠ | ١–٥٠ من ١٬٤٩٤
    Element Should Be Disabled    ${pager} [data-robotframework-id="pager-prev"]
    ${first: list}=    Row Ids    narrator-teachers
    Wait Until Keyword Succeeds    10s    500 ms    Turn To Page    ${pager}    2
    Pager Should Say    ${pager}    الصفحة ٢ من ٣٠ | ٥١–١٠٠ من ١٬٤٩٤
    Page Two Should Hold Rows 51 To 100    ${rows}[rows]    ${first}
    Enter    narrator-people-filter    ع
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be
    ...    ${pager} [data-robotframework-id="pager-status"]    data-page    1
    [Teardown]    Use Latin Digits

The Filter Narrows The List
    [Documentation]    The narrators holding every word typed in one of their names (the lineage, the name each is known
    ...    by, his kunya, nisbas and the forms the chains call him by).
    ${all}=    Api Get    /v1/narrators
    ${expected}=    Evaluate
    ...    len([n for n in $all if all(w in ' '.join([n['name'] or '', n['short_name'] or '', *n['called']]).replace('ة', 'ه') for w in 'عقبه بن خالد'.split())])
    Enter    narrators-filter    عقبة بن خالد
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    narrators-count    ${expected}

A Filter Without A Match Empties The List
    Enter    narrators-filter    xyz-no-such-narrator
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    narrators-count    0

Choosing A Name Opens The Panel
    ${all}=    Api Get    /v1/views/RwahAbsName?limit=100000
    ${name}=    Evaluate    next(r[1] for r in $all['rows'] if r[0] == 4424)
    Enter    narrators-filter    ${name}
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element
    ...    css:a[data-robotframework-id="narrators-row"][href="#/narrator/4424"]
    Click Element    css:a[data-robotframework-id="narrators-row"][href="#/narrator/4424"]
    Wait For    narrator-panel
    Location Hash Should Be    \#/narrator/4424

A Long Date Of Death Stays Inside The Header
    [Documentation]    The words on al-Sha'bi's death (413 letters) once ran out of his card and of the
    ...    window. Every line of the header is inside it, his date's too, and the page does not scroll sideways.
    Show    /narrator/3071
    Wait For    narrator-panel
    ${out: list}=    Execute Javascript
    ...    const card = document.querySelector('.who').getBoundingClientRect();
    ...    return [...document.querySelectorAll('.who *')].map((e) => [e, e.getBoundingClientRect()]).filter(([, r]) => r.left < card.left - 1 || r.right > card.right + 1).map(([e]) => e.textContent.trim().slice(0, 40));
    Should Be Empty    ${out}
    ${sideways}=    Execute Javascript
    ...    return document.documentElement.scrollWidth - document.documentElement.clientWidth
    Should Be Equal As Integers    ${sideways}    0
    Text Should Contain    narrator-panel    علي بن عبد الله التميمي
    Capture Page Screenshot    narrator-long-death.png

The Panel Shows The Short Name
    Show    /narrator/4424
    ${n}=    Api Get    /v1/narrators/4424
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    narrator-name    ${n}[short_name]

The Data Tab Lists The Death Year
    Show    /narrator/4424
    ${n}=    Api Get    /v1/narrators/4424
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    narrator-fields    ${n}[death_year]

The Tabs Are Eight
    Show    /narrator/4424
    Wait For    narrator-panel
    ${n}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id^="narrator-tab-"]').length
    Should Be Equal As Integers    ${n}    8

Clicking A Teacher Opens That Narrator
    [Documentation]    The first teacher's link opens his panel: the address and the name are his (talib-cli).
    ...    The tabs' rows themselves are compared with talib-cli in narrators-DDT.robot.
    Show    /narrator/4424
    Press    narrator-tab-teachers
    Wait For    narrator-teachers
    ${href}=    Get Element Attribute    css:[data-robotframework-id="narrator-teachers"] li a    href
    ${id}=    Evaluate    $href.rstrip("/").split("/")[-1]
    Should Not Be Equal    ${id}    4424
    ${teacher}=    Api Get    /v1/narrators/${id}
    Click Element    css:[data-robotframework-id="narrator-teachers"] li a
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/narrator/${id}
    # the panel's heading is the short name (the full name is the line below it)
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    narrator-name
    ...    ${{ $teacher["short_name"] or $teacher["name"] }}

The Teachers And Students Show Ibn Hajar's Words
    [Documentation]    Beside each name of both lists, Ibn Hajar's words on that narrator in the Taqrib as talib-cli
    ...    gives them with the grades (the whole words on hover; none where the Taqrib has none).
    Show    /narrator/4424
    FOR    ${list}    IN    teachers    students
        Press    narrator-tab-${list}
        Wait For    narrator-${list}
        Wait Until Keyword Succeeds    10s    300 ms    Words Should Be Talib Cli's    narrator-${list}
    END

The Narrations Tab Opens A Book On His Hadiths
    [Documentation]    «الروايات» counts his hadiths in all the books (the books' counts of talib-cli added up); a book
    ...    opened lists his hadiths in it as talib-cli gives them, and a hadith clicked opens in the reader.
    Show    /narrator/4424
    ${books}=    Api Get    /v1/narrators/4424/books
    ${total}=    Evaluate    sum(b["hadith_count"] for b in $books)
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-books    الروايات    ${total}
    Press    narrator-tab-books
    Wait Until Keyword Succeeds    10s    300 ms    Items Inside Should Be    narrator-books    ${{ len($books) }}
    ${hadiths}=    Api Get    /v1/narrators/4424/books/2/hadiths
    VAR    ${book: str}=    css:[data-robotframework-id="narrator-book"][data-id="2"]
    Click Element    ${book} [data-robotframework-id="narrator-book-toggle"]
    Wait Until Keyword Succeeds    10s    300 ms    Book Should List    ${book}    ${hadiths}
    ${text}=    Api Get    /v1/nodes/texts?ids=${hadiths}[0]
    Click Element    ${book} [data-robotframework-id="nodes-item"]
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${hadiths}[0]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-number    ${{ $text[0]["number"].strip() }}

A Count Of The Teachers Or Students Opens The Hadiths Of The Pair
    [Documentation]    The count beside a teacher opens, under his row, the narrator's hadiths from him; beside a
    ...    student, the student's from the narrator: as many as the count, as talib-cli gives them, each with its book;
    ...    a hadith clicked opens in the reader (the second: the edition gives the first no number).
    Show    /narrator/2526
    Press    narrator-tab-teachers
    Wait For    narrator-teachers
    ${from}=    Api Get    /v1/narrators/2526/teachers/1442/hadiths
    Should Be Equal As Integers    ${{ len($from) }}    68
    Pair Should List    narrator-teachers    1442    ${from}
    Press    narrator-tab-students
    Wait For    narrator-students
    ${to}=    Api Get    /v1/narrators/6116/teachers/2526/hadiths
    Pair Should List    narrator-students    6116    ${to}
    ${text}=    Api Get    /v1/nodes/texts?ids=${to}[1]
    Click Element    css:[data-robotframework-id="narrator-person-hadiths"] [href$="/node/${to}[1]"]
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${to}[1]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-number    ${{ $text[0]["number"].strip() }}

The Teachers And Students Line Up In Columns
    [Documentation]    In both lists every row's name, Ibn Hajar's words and death year start at one edge each and the
    ...    counts end at one edge, whatever each row holds (long words, a death year with its variants, none).
    Show    /narrator/2526
    FOR    ${list}    IN    teachers    students
        Press    narrator-tab-${list}
        Wait For    narrator-${list}
        Wait Until Keyword Succeeds    10s    300 ms    Columns Should Line Up    narrator-${list}
    END

The Teachers And Students Come Most Hadiths First Or By Name
    [Documentation]    Both lists open with the most hadiths of the pair first, and say what the numbers are; «الاسم»
    ...    orders them on the alphabet (the window's Arabic collation), the same rows.
    Show    /narrator/2526
    FOR    ${list}    IN    teachers    students
        Press    narrator-tab-${list}
        Wait For    narrator-${list}
        Wait Until Keyword Succeeds    10s    300 ms    Rows Should Be In Order    narrator-${list}    count
        Text Should Contain    narrator-people-what    سلمة بن شبيب
    END
    Click Element    css:[data-robotframework-id="narrator-people-sort-name"]
    FOR    ${list}    IN    students    teachers
        Press    narrator-tab-${list}
        Wait Until Keyword Succeeds    10s    300 ms    Rows Should Be In Order    narrator-${list}    name
    END
    Click Element    css:[data-robotframework-id="narrator-people-sort-count"]

His Hadiths Are Those Of His Chains, Counted In The Header And «الروايات»
    [Documentation]    The count in the narrator's header and «الروايات» count the
    ...    hadiths whose chains hold him, the source of the teachers' and students' counts: أبو هريرة's books in
    ...    talib-cli add up to 25,515 (his name is in the texts of 25,576). The hadiths that only mention him are a tab
    ...    of their own after «الروايات», «ذُكر في المتن» with their count, not added to it: 17 of the 62 whose text
    ...    alone names him, the other 45 being further chains, follow-ups and remarks.
    Show    /narrator/3320
    ${books}=    Api Get    /v1/narrators/3320/books
    ${total}=    Evaluate    sum(b["hadith_count"] for b in $books)
    Should Be Equal As Integers    ${total}    25515    his chains in the content.db of December 2026
    ${n}=    Api Get    /v1/narrators/3320
    Should Be Equal As Integers    ${n}[hadiths_count]    ${total}
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-books    الروايات    ${total}
    Wait Until Keyword Succeeds    10s    300 ms    Header Should Count    ${total}
    ${mentions}=    Api Get    /v1/narrators/3320/mentions
    Should Be Equal As Integers    ${{ len($mentions["mentioned"]) }}    17
    Should Be Equal As Integers    ${{ len($mentions["others"]) }}    45
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-mentions    ذُكر في المتن    17
    ${order}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id^="narrator-tab-"]')].map((t) => t.dataset.robotframeworkId);
    Should Be Equal As Integers    ${{ $order.index("narrator-tab-mentions") }}    ${{ $order.index("narrator-tab-books") + 1 }}

A Hadith That Only Mentions Him Is Under «ذُكر في المتن», Not «الروايات»
    [Documentation]    ابن أدهم (25) is named in the story of البيهقي 14651 («زرنا يحيى… أنا وابن قرير وابن أدهم»,
    ...    node 136583), not in its chain: the hadith is listed under «ذُكر في المتن», with its book and number, and
    ...    not in his book of البيهقي under «الروايات», which lists talib-cli's hadiths of his chains there.
    Show    /narrator/25
    Press    narrator-tab-mentions
    Wait Until Keyword Succeeds    10s    300 ms    Links Should Be    narrator-mentions    136583
    ${item}=    Text Of    narrator-mentions
    Should Contain    ${item}    سنن البيهقي الكبرى
    Should Contain    ${item}    14651
    Text Should Contain    narrator-mentions-what    وليس في أسانيدها
    Press    narrator-tab-books
    ${hadiths}=    Api Get    /v1/narrators/25/books/17/hadiths
    Should Not Contain    ${hadiths}    ${136583}
    VAR    ${book: str}=    css:[data-robotframework-id="narrator-book"][data-id="17"]
    Wait Until Element Is Visible    ${book}    timeout=10s
    Click Element    ${book} [data-robotframework-id="narrator-book-toggle"]
    Wait Until Keyword Succeeds    10s    300 ms    Book Should List    ${book}    ${hadiths}

A Hadith On The Chain Before It Is Under «الروايات»
    [Documentation]    مسند أحمد 16547 (node 167104) begins «قال:» and takes the chain of the hadith before it, which
    ...    holds علي بن طلق (4554): his name is not in its text, and it is one of his narrations, in his book of مسند
    ...    أحمد under «الروايات» as talib-cli lists it; he has no tab «ذُكر في المتن» (nothing only mentions him).
    Show    /narrator/4554
    Press    narrator-tab-books
    ${hadiths}=    Api Get    /v1/narrators/4554/books/8/hadiths
    Should Contain    ${hadiths}    ${167104}
    VAR    ${book: str}=    css:[data-robotframework-id="narrator-book"][data-id="8"]
    Wait Until Element Is Visible    ${book}    timeout=10s
    Click Element    ${book} [data-robotframework-id="narrator-book-toggle"]
    Wait Until Keyword Succeeds    10s    300 ms    Book Should List    ${book}    ${hadiths}
    Element Should Contain    ${book}    16547
    Page Should Not Contain Element    css:[data-robotframework-id="narrator-tab-mentions"]


*** Keywords ***
Pager Should Say
    [Documentation]    The line under the pager's pages (ZWNJ left out) is the expected one.
    [Arguments]    ${pager: str}    ${expected: str}
    ${text: str}=    Get Text    ${pager} [data-robotframework-id="pager-status"]
    Should Be Equal    ${{ $text.replace("\u200c", "").strip() }}    ${expected}

Page Two Should Hold Rows 51 To 100
    [Documentation]    The teachers shown are 50 others than the first page's, rows 51-100 of talib-cli's list in its
    ...    order (the most hadiths first: their counts; rows of one count may come in any order of names), and the
    ...    top of the list is in view.
    [Arguments]    ${rows: list}    ${first: list}
    Should Be Equal As Integers    ${{ len($rows) }}    1494
    Element Attribute Value Should Be    css:[data-robotframework-id="narrator-people-pager"] [aria-current="page"]
    ...    data-page    2
    ${second: list}=    Row Ids    narrator-teachers
    Length Should Be    ${second}    50
    Should Be True    not set($first) & set($second)
    ${counts}=    Evaluate    sorted((int(r[6] or 0) for r in $rows), reverse=True)[50:100]
    ${shown: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-teachers"] > li')].map((li) =>
    ...    Number(li.querySelector('[data-robotframework-id="narrator-person-count"]').textContent.trim()
    ...    .replace(/[٠-٩]/g, (d) => d.charCodeAt(0) - 0x660)));
    Lists Should Be Equal    ${shown}    ${counts}
    ${top: bool}=    Execute Javascript
    ...    const at = document.querySelector('[data-robotframework-id="narrator-teachers"]').getBoundingClientRect().top;
    ...    return at >= 0 && at < window.innerHeight;
    Should Be True    ${top}    the top of the list is not in view after the page was turned

Row Ids
    [Documentation]    The narrator ids of the rows of a narrator's list shown.
    [Arguments]    ${list: str}
    ${ids: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${list}"] > li')].map((li) => li.dataset.id);
    RETURN    ${ids}

Rows Should Be In Order
    [Documentation]    The rows of the list by their counts, the most first, or by name on the window's collation.
    [Arguments]    ${list: str}    ${by: str}
    ${rows: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${list}"] > li')].map((li) => [
    ...    li.querySelector('.pname-line > a').textContent,
    ...    li.querySelector('[data-robotframework-id="narrator-person-count"]').textContent.trim()]);
    Should Be True    len($rows) > 10
    IF    $by == "count"
        ${counts}=    Evaluate    [int("".join(str(int(c)) for c in r[1] if c.isdigit())) for r in $rows]
        Lists Should Be Equal    ${counts}    ${{ sorted($counts, reverse=True) }}
    ELSE
        ${ordered: bool}=    Execute Javascript
        ...    const names = [...document.querySelectorAll('[data-robotframework-id="${list}"] > li .pname-line > a')]
        ...    .map((a) => a.textContent);
        ...    return names.every((n, i) => i === 0 || new Intl.Collator('ar').compare(names[i - 1], n) <= 0);
        Should Be True    ${ordered}
    END

Pair Should List
    [Documentation]    The row of the other narrator in the list: its count clicked opens the pair's hadiths, the
    ...    total as many as the count says, the first page's links those of talib-cli in their order.
    [Arguments]    ${list: str}    ${other: int}    ${hadiths: list}
    VAR    ${row: str}=    [data-robotframework-id="${list}"] [data-robotframework-id="narrator-person"][data-id="${other}"]
    ${count: str}=    Get Text    css:${row} [data-robotframework-id="narrator-person-count"]
    Should Be Equal As Integers    ${{ "".join(str(int(c)) for c in $count if c.isdigit()) }}    ${{ len($hadiths) }}
    Click Element    css:${row} [data-robotframework-id="narrator-person-count"]
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be
    ...    css:${row} [data-robotframework-id="nodes-total"]    data-value    ${{ len($hadiths) }}
    ${links: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('${row} [data-robotframework-id="nodes-item"]')]
    ...    .map((a) => a.getAttribute('href'));
    ${expected}=    Evaluate    [f"#/node/{h}" for h in $hadiths[:20]]
    Lists Should Be Equal    ${links}    ${expected}

Columns Should Line Up
    [Documentation]    The start (right) edge of each row's name, words, طبقة and death year, and the end (left) edge
    ...    of its count, are one per column over the rows of the list.
    [Arguments]    ${list: str}
    ${edges: list}=    Execute Javascript
    ...    const rows = [...document.querySelectorAll('[data-robotframework-id="${list}"] > li')];
    ...    const at = (li, css, side) => Math.round(li.querySelector(css).getBoundingClientRect()[side]);
    ...    return rows.map((li) => [at(li, '.person > .pname', 'right'), at(li, '.words', 'right'),
    ...    at(li, '.tabaqa', 'right'), at(li, '.died', 'right'), at(li, '.count', 'left')]);
    Should Be True    len($edges) > 10
    FOR    ${column}    IN RANGE    5
        ${seen}=    Evaluate    sorted({e[${column}] for e in $edges})
        Length Should Be    ${seen}    1    column ${column}: edges ${seen}
    END

Tab Should Count
    [Documentation]    The tab has the label and shows the number (its digits, the separators of thousands left out).
    [Arguments]    ${id: str}    ${label: str}    ${expected: int}
    ${text: str}=    Text Of    ${id}
    Should Start With    ${text}    ${label}
    Should Be Equal As Strings    ${{ "".join(c for c in $text if c.isdigit()) }}    ${expected}

Book Should List
    [Documentation]    The book's group links to each of the hadiths, in their order (all of them: fewer than a page).
    [Arguments]    ${book: str}    ${hadiths: list}
    ${css}=    Evaluate    $book.removeprefix("css:")
    ${links: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('${css} [data-robotframework-id="nodes-item"]')]
    ...    .map((a) => a.getAttribute('href'));
    ${expected}=    Evaluate    [f"#/node/{h}" for h in $hadiths]
    Lists Should Be Equal    ${links}    ${expected}

Words Should Be Talib Cli's
    [Documentation]    Each row's narrator id and the words on hover, against /v1/narrators/grades for those ids.
    [Arguments]    ${list: str}
    ${rows: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${list}"] li')].map((li) => [
    ...    li.querySelector('a').getAttribute('href').split('/').pop(),
    ...    li.querySelector('[data-robotframework-id="narrator-person-words"]').getAttribute('title')]);
    Should Not Be Empty    ${rows}
    ${ids}=    Evaluate    ",".join(r[0] for r in $rows)
    ${grades}=    Api Get    /v1/narrators/grades?ids=${ids}
    ${expected}=    Evaluate    [[str(g["id"]), g["rank_ibn_hajar"]] for g in $grades]
    Lists Should Be Equal    ${rows}    ${expected}
    Should Be True    any(r[1] for r in $rows)    no row of ${list} has Ibn Hajar's words

Header Should Count
    [Documentation]    The chip of the narrator's header that gives his hadiths («… حديث») shows the number.
    [Arguments]    ${expected: int}
    ${text: str}=    Execute Javascript
    ...    return [...document.querySelectorAll('header.who .chip')].map((c) => c.textContent.trim())
    ...    .find((t) => t.endsWith('حديث')) ?? '';
    Should Be Equal As Strings    ${{ "".join(c for c in $text if c.isdigit()) }}    ${expected}

Links Should Be
    [Documentation]    The texts listed in the element link to these nodes, in this order.
    [Arguments]    ${id: str}    @{nodes: str}
    ${links: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${id}"] [data-robotframework-id="nodes-item"]')]
    ...    .map((a) => a.getAttribute('href'));
    ${expected}=    Evaluate    [f"#/node/{n}" for n in $nodes]
    Lists Should Be Equal    ${links}    ${expected}
