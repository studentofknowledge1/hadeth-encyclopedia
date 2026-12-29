*** Settings ***
Documentation       UI: the viewer shows a hadith, its place in the book and its neighbours as talib-cli gives them.
Resource            ../../resources/phone.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/6983
Suite Teardown      Close The App
Test Setup          Show Fresh    /node/6983
Test Tags           ui    hadith


*** Test Cases ***
The Title Is The Book Of The Hadith
    ${node}=    Api Get    /v1/nodes/6983
    Show The Contents
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${node}[book_title]

The Number Is The Printed Number
    ${node}=    Api Get    /v1/nodes/6983
    ${expected}=    Evaluate    $node['hadith']['numbering_print1'].strip()
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-number    ${expected}

The Text Is The Content Of The Node Without Its Markup
    ${node}=    Api Get    /v1/nodes/6983
    ${plain}=    Evaluate    __import__('re').sub(r'<[^>]*>', '', $node['content'])[:25]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-content    ${plain}

The Page And Part Are Shown
    ${node}=    Api Get    /v1/nodes/6983
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-page    صفحة ${node}[page_num]

The Trail Names The Headings Above The Hadith
    ${ancestors}=    Api Get    /v1/nodes/6983/ancestors
    VAR    ${last}=    ${ancestors}[-1][tarf]
    Wait For    viewer-trail
    Wait Until Keyword Succeeds    10s    300 ms    Trail Should Contain    ${last}

The Tree Starts With The Roots Of The Book
    ${roots}=    Api Get    /v1/books/1/nodes/0/headings
    Show The Contents
    Wait For    viewer-tree
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Stored Text    ${roots}[0][tarf]

Next Goes To The Next Paragraph
    ${node}=    Api Get    /v1/nodes/6983
    Press    viewer-next
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${node}[next_paragraph]

Previous Goes To The Previous Paragraph
    ${node}=    Api Get    /v1/nodes/6983
    Press    viewer-previous
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${node}[prev_paragraph]

Opening A Book Shows Its First Paragraph
    Show Fresh    /book/1
    ${book}=    Api Get    /v1/books/1
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${book}[title]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-content    اللهِ

A Narrator In The Text Opens The Narrator Panel
    Show Fresh    /node/6985
    Wait For    viewer-content
    ${links}=    Get Element Count    css:[data-robotframework-id^="text-narrator-"]
    Should Be True    ${links} >= 1
    Click Element    css:[data-robotframework-id^="text-narrator-"]
    Wait For    narrators-screen
    Wait For    narrator-panel

A Narrator In The Text Opens In A New Tab And The Hadith's Tab Brings It Back
    Show Fresh    /node/6985
    Wait For    viewer-content
    ${tabs}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    ${hadith_tab}=    Execute Javascript
    ...    return document.querySelector('.tabbar [role="tab"][aria-selected="true"]').dataset.robotframeworkId
    Click Element    css:[data-robotframework-id^="text-narrator-"]
    Wait For    narrator-panel
    ${opened}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    Should Be Equal As Integers    ${opened}    ${tabs + 1}
    Element Attribute Value Should Be    css:[data-robotframework-id="${hadith_tab}"]    aria-selected    false
    Press    ${hadith_tab}
    Wait For    viewer-content
    Location Hash Should Be    \#/node/6985
    Element Attribute Value Should Be    css:[data-robotframework-id="${hadith_tab}"]    aria-selected    true

The Service Picked In A Hadith's Tab Is Still Picked When The Tab Is Shown Again
    [Documentation]    A tab's screen is built anew when the tab is shown: what was chosen in it comes back.
    Show Fresh    /node/6985
    Wait For    services-kinds
    ${hadith_tab}=    Execute Javascript
    ...    return document.querySelector('.tabbar [role="tab"][aria-selected="true"]').dataset.robotframeworkId
    ${last}=    Execute Javascript
    ...    const p = [...document.querySelectorAll('[data-robotframework-id="services-kinds"] [role="tab"]')];
    ...    p[p.length - 1].click(); return p[p.length - 1].textContent.trim();
    Wait Until Keyword Succeeds    10s    300 ms    Element Should Contain
    ...    css:[data-robotframework-id="services-kinds"] .pill.on    ${last}
    Click Element    css:[data-robotframework-id^="text-narrator-"]
    Wait For    narrator-panel
    Press    ${hadith_tab}
    Wait For    services-kinds
    Wait Until Keyword Succeeds    10s    300 ms    Element Should Contain
    ...    css:[data-robotframework-id="services-kinds"] .pill.on    ${last}

Resting On A Narrator In The Text Shows His Card With Ibn Hajar's Grade
    Show Fresh    /node/6985
    Wait For    viewer-content
    ${id}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id^="text-narrator-"]').dataset.robotframeworkId.split('-').pop()
    ${who}=    Api Get    /v1/narrators/${id}
    Mouse Over    css:[data-robotframework-id^="text-narrator-"]
    Wait For    narrator-card
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be
    ...    css:[data-robotframework-id="narrator-card"] .gdot    data-grade    ${who}[grade][grade]
    Text Should Contain    narrator-card-name    ${{ ($who['short_name'] or $who['name']).strip() }}

The Services Of A Hadith Are The Flags Of Its Mask
    ${services}=    Api Get    /v1/hadith/6983/services
    ${expected}=    Get Length    ${services}
    Wait For    services-kinds
    ${n}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id="services-kinds"] button').length
    Should Be Equal As Integers    ${n}    ${expected}

A Heading Has No Services Panel
    Show Fresh    /node/2
    Wait For    viewer-content
    Wait For Absent    services-panel

Arrow Keys Move Between Paragraphs
    [Documentation]    The left arrow goes to the next paragraph (the page is right to left).
    ${node}=    Api Get    /v1/nodes/6983
    Wait For    viewer-content
    Click Element    css:[data-robotframework-id="viewer-number"]
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${node}[next_paragraph]

The Text Shows The Chain Apart From The Text Of The Hadith
    Wait For    viewer-content
    Wait Until Page Contains Element    css:[data-robotframework-id="viewer-content"] .isnad
    Wait Until Page Contains Element    css:[data-robotframework-id="viewer-content"] .matn

A Rare Word Opens Its Explanation
    Show Fresh    /node/6
    Wait For    viewer-content
    Click Element    css:[data-robotframework-id="viewer-content"] .term
    Wait Until Page Contains Element    css:.term-pop .term-body

A Name In The Text Opens At Once And The Next Hadith Too
    [Documentation]    A click on «الحارث بن هشام» in Bukhari 2 once stayed «جارٍ التحميل…»
    ...    for 20 s and held every screen. The places he is mentioned are said within 2 s, and the next hadith within 2 s.
    Show Fresh    /node/6
    Wait For    viewer-content
    Execute Javascript
    ...    [...document.querySelectorAll('[data-robotframework-id="viewer-content"] .term')].find((t) => t.textContent.normalize("NFD").replace(/[\u064b-\u065f\u200c\u200d]/g, "").includes("حارث بن هشام")).click();
    Wait Until Page Contains Element
    ...    xpath://*[contains(@class, "term-pop")]//*[contains(., "يرد في") and contains(., "موضع")]    timeout=2s
    Press Keys    None    ESCAPE
    Press    viewer-next
    Wait Until Keyword Succeeds    2s    50 ms    Location Hash Should Be    \#/node/7

The Text Can Be Made Bigger
    Wait For    viewer-content
    ${before}=    Execute Javascript    return parseFloat(getComputedStyle(document.querySelector('[data-robotframework-id="viewer-content"]')).fontSize)
    Press    viewer-bigger
    ${after}=    Execute Javascript    return parseFloat(getComputedStyle(document.querySelector('[data-robotframework-id="viewer-content"]')).fontSize)
    Should Be True    ${after} > ${before}
    Press    viewer-smaller

The Dots Of The Narrators Are Printed In Their Colours
    [Documentation]    The printed page had every narrator's dot white, a Companion's: a webview prints no ground unless
    ...    the element asks for its colours (seen in Edge's print preview on Windows). The driver prints nothing: that
    ...    each dot asks for it is what is seen here.
    Wait For    viewer-content
    ${dots}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="viewer-content"] .gdot')]
    ...    .map((d) => getComputedStyle(d).getPropertyValue("print-color-adjust"));
    Should Not Be Empty    ${dots}
    Should Be Equal    ${{ set($dots) }}    ${{ {"exact"} }}

A Hadith Can Be Reached By Its Number
    Show Fresh    /book/1
    Wait For    viewer-jump
    Enter    viewer-jump    ٢
    Press Keys    css:[data-robotframework-id="viewer-jump"]    RETURN
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-number    2

A Page Can Be Reached By Part And Page
    Show Fresh    /book/1
    ${nodes}=    Api Get    /v1/books/1/pages/6/nodes?part=1
    Wait For    viewer-jump
    Press    viewer-jump-page
    Enter    viewer-jump-part    1
    Enter    viewer-jump    6
    Press Keys    css:[data-robotframework-id="viewer-jump"]    RETURN
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${nodes}[0]

The Book Has An Information Card
    ${book}=    Api Get    /v1/books/1
    Show The Contents
    Press    viewer-about
    Wait Until Page Contains Element    css:dialog[open]
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain    اسم المؤلف
    Should Contain    ${book}[card_info]    اسم المؤلف

The Contents Tree Is Walked With The Arrow Keys
    [Documentation]    The tree reads right to left: the left arrow opens a heading, then goes into it; the right
    ...    arrow goes up to the heading, then closes it; the down arrow goes to the next row.
    ${id}=    Focus The First Closed Heading
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    10s    200 ms    Heading Should Be Open    ${id}    true
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    5s    200 ms    Focused Row Should Be Under    ${id}
    Press Keys    None    ARROW_RIGHT
    Wait Until Keyword Succeeds    5s    200 ms    Focused Row Should Be    ${id}
    Press Keys    None    ARROW_RIGHT
    Wait Until Keyword Succeeds    5s    200 ms    Heading Should Be Open    ${id}    false
    ${next}=    Row After    ${id}
    Press Keys    None    ARROW_DOWN
    Wait Until Keyword Succeeds    5s    200 ms    Focused Row Should Be    ${next}
    Location Hash Should Be    \#/node/6983

The Contents Show The Path To A Text Deep In The Book, Each Level On The Page Of Its Row
    [Documentation]    A level of the contents is read 50 rows a page. Bukhari 5185 (node 8032): its kitab is row 67
    ...    of the book's 97 and its bab row 81 of the kitab's 125, so both levels show their page 2, the path is open
    ...    and the hadith's row is marked and in the contents' view. A level turned by hand stays where it was put
    ...    until another text is opened.
    Show Fresh    /node/8032
    Wait Until Keyword Succeeds    10s    300 ms    Chosen Row Should Be In View    8032
    Each Level Should Show The Page Of Its Row On The Path To    8032
    VAR    ${kitabs}=    css:[data-robotframework-id="viewer-tree"] [role="tree"] > li > ul > li.more [data-robotframework-id="viewer-tree-pager"]
    # the kitabs' pager is under the opened kitab's 50 babs: the contents are scrolled to it as a reader's wheel
    # does (a row out of view is not laid out, content-visibility: WebKit's scrollIntoView passes it by, and the rows
    # brought into view take their own heights, so the pager moves on as they come)
    Wait Until Keyword Succeeds    5s    300 ms    Scroll The Contents To    ${kitabs}
    Turn To Page    ${kitabs}    1
    Sleep    1s    a level turned by hand is not turned back
    Element Attribute Value Should Be    ${kitabs} [data-robotframework-id="pager-status"]    data-page    1
    Page Should Not Contain Element    css:[data-robotframework-id="viewer-tree"] .tree-label[data-id="8032"]

On A Phone Held Sideways The Height Is The Text's
    [Documentation]    The bar and the tabs in one line, the tools in one line that goes up with the text, and of a window
    ...    336 px high more than 70% for the page read; two lines of the text are whole in it at once, and scrolled it has all
    ...    of that height. A tablet keeps the bar, the tabs and the tools as in the program's window.
    Open The App On A Phone    ${752}    ${336}    /node/5
    Wait For    viewer-content
    ${top}=    Box Of    .top
    ${tabs}=    Box Of    .tabbar
    Should Be Equal    ${tabs}[0]    ${top}[0]
    ${page}=    Box Of    .reader
    Should Be True    $page[1] > 0.7 * 336    the page read has ${page}[1] of 336
    The Tools Should Be In One Row
    ${text}=    Box Of    [data-robotframework-id="viewer-content"]
    ${line}=    Execute Javascript
    ...    return parseFloat(getComputedStyle(document.querySelector('[data-robotframework-id="viewer-content"]')).lineHeight)
    Should Be True    336 - $text[0] > 2 * $line    the text begins at ${text}[0], a line is ${line} high
    Turn The Phone    ${600}    ${880}
    ${top}=    Box Of    .top
    ${tabs}=    Box Of    .tabbar
    Should Be Equal    ${tabs}[0]    ${{ $top[0] + $top[1] }}
    [Teardown]    Put The Phone Away


*** Keywords ***
The Tools Should Be In One Row
    [Documentation]    The buttons over the text.
    ${rows}=    Execute Javascript
    ...    return new Set([...document.querySelectorAll(".page > .head .btn")]
    ...    .map((b) => { const r = b.getBoundingClientRect(); return Math.round((r.top + r.bottom) / 2); })).size
    Should Be Equal As Integers    ${rows}    1    the tools are in ${rows} rows

Each Level Should Show The Page Of Its Row On The Path To
    [Documentation]    Every level of the contents on the path to the node (its ancestors, as talib-cli gives them)
    ...    shows the page that holds the path's row there (no pager for a level of 50 rows or fewer).
    [Arguments]    ${node: int}
    ${trail}=    Api Get    /v1/nodes/${node}/ancestors
    VAR    ${parent: int}=    0
    FOR    ${heading}    IN    @{trail}
        ${level}=    Api Get    /v1/books/1/nodes/${parent}/headings
        ${at}=    Evaluate    [h['id'] for h in $level].index($heading['id'])
        ${page}=    Evaluate    $at // 50 + 1 if len($level) > 50 else 0
        ${shown}=    Page Of The Level Of Row    ${heading}[id]
        Should Be Equal As Integers    ${shown}    ${page}    the level of ${heading}[id] (row ${at} of ${{ len($level) }})
        VAR    ${parent}=    ${heading}[id]
    END

Scroll The Contents To
    [Documentation]    Scroll the contents so that the element (a locator) is in the middle of their view, and see it
    ...    within the view.
    [Arguments]    ${locator: str}
    ${state}=    Execute Javascript
    ...    const box = document.querySelector('[data-robotframework-id="viewer-tree"]');
    ...    const el = document.querySelector(arguments[0].slice(4));
    ...    const b = box.getBoundingClientRect(), r = el.getBoundingClientRect();
    ...    if (r.top >= b.top && r.bottom <= b.bottom) return "in view";
    ...    box.scrollTop += r.top - b.top - (box.clientHeight - r.height) / 2;
    ...    return "scrolled";
    ...    ARGUMENTS    ${locator}
    Should Be Equal    ${state}    in view

Chosen Row Should Be In View
    [Documentation]    The row of the contents with the node id is drawn, marked as the text shown, and within the
    ...    contents' view.
    [Arguments]    ${id: str}
    ${state}=    Execute Javascript
    ...    const box = document.querySelector('[data-robotframework-id="viewer-tree"]');
    ...    const row = box.querySelector('.tree-label[data-id="' + arguments[0] + '"]');
    ...    if (!row) return "not drawn";
    ...    if (!row.closest(".row").classList.contains("chosen")) return "not marked";
    ...    const b = box.getBoundingClientRect(), r = row.getBoundingClientRect();
    ...    return r.top >= b.top && r.bottom <= b.bottom ? "in view" : "out of view: " + [r.top, r.bottom, b.top, b.bottom].join(" ");
    ...    ARGUMENTS    ${id}
    Should Be Equal    ${state}    in view

Page Of The Level Of Row
    [Documentation]    The page shown of the level of the contents holding the row with the node id (0: no pager,
    ...    the level fits in one page).
    [Arguments]    ${id: str}
    ${page}=    Execute Javascript
    ...    const row = document.querySelector('[data-robotframework-id="viewer-tree"] .tree-label[data-id="' + arguments[0] + '"]');
    ...    if (!row) return -1;
    ...    const status = row.closest("ul").querySelector(':scope > li.more [data-robotframework-id="pager-status"]');
    ...    return status ? Number(status.dataset.page) : 0;
    ...    ARGUMENTS    ${id}
    RETURN    ${page}

Trail Should Contain
    [Documentation]    The trail names the heading (long titles are cut on the screen but are all in the page).
    [Arguments]    ${heading: str}
    ${all}=    Execute Javascript    return document.querySelector('[data-robotframework-id="viewer-trail"]').textContent
    ${all}=    Stored    ${all}
    ${heading}=    Stored    ${heading}
    Should Contain    ${all}    ${heading}

Focus The First Closed Heading
    [Documentation]    Put the keyboard focus on the first closed heading of the contents tree; return its node id.
    Wait For    viewer-tree-item
    ${id}=    Execute Javascript
    ...    const tree = document.querySelector('[data-robotframework-id="viewer-tree"] [role="tree"]');
    ...    return tree.querySelector('li[aria-expanded="false"] .tree-label').dataset.id;
    Set Focus To Element    css:[data-robotframework-id="viewer-tree"] .tree-label[data-id="${id}"]
    RETURN    ${id}

Row After
    [Documentation]    The node id of the row of the contents tree drawn after the one with the given id.
    [Arguments]    ${id: str}
    ${next}=    Execute Javascript
    ...    const rows = [...document.querySelectorAll('[data-robotframework-id="viewer-tree"] .tree-label')];
    ...    return rows[rows.findIndex((r) => r.dataset.id === arguments[0]) + 1].dataset.id;
    ...    ARGUMENTS    ${id}
    RETURN    ${next}

Focused Row Should Be
    [Documentation]    The row of the contents tree with the node id has the keyboard focus.
    [Arguments]    ${id: str}
    ${focused}=    Execute Javascript    return document.activeElement?.dataset?.id ?? ""
    Should Be Equal    ${focused}    ${id}

Focused Row Should Be Under
    [Documentation]    The row that has the keyboard focus is the first row under the heading with the node id.
    [Arguments]    ${id: str}
    ${parent}=    Execute Javascript
    ...    const row = document.activeElement;
    ...    if (!row?.classList.contains("tree-label")) return "";
    ...    const ul = row.closest("ul"); const first = ul.querySelector(".tree-label") === row;
    ...    return first ? (ul.closest("li")?.querySelector(":scope > .row .tree-label")?.dataset.id ?? "") : "";
    Should Be Equal    ${parent}    ${id}

Heading Should Be Open
    [Documentation]    The heading of the contents tree with the node id is open (true) or closed (false).
    [Arguments]    ${id: str}    ${open: str}
    ${expanded}=    Execute Javascript
    ...    const row = document.querySelector(`[data-robotframework-id="viewer-tree"] .tree-label[data-id="${id}"]`);
    ...    return row.closest("li").getAttribute("aria-expanded");
    Should Be Equal    ${expanded}    ${open}
