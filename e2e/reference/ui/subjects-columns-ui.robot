*** Settings ***
Documentation       UI: المواضيع as a page to go through by eye: it starts with the main topics as
...                 cards; each level opens in a column beside the last, from right to left; the topic's texts stand under
...                 them, and the columns fold to the line of the way while one reads. One comes back to the same place.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/subjects.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Setup          Start Again
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    reference


*** Variables ***
${CONTENT: str}     document.querySelector('[data-robotframework-id="tab-panel"]')
${STRIP: str}       document.querySelector('[data-robotframework-id="subjects-columns"]')
${FAMILY: int}      39468
${MANNERS: int}     39601
${RIGHTS: int}      39708
${BIRR: int}        39709


*** Test Cases ***
The Main Topics Are Cards, With Their Counts And Their First Topics
    [Documentation]    The thirteen under the one root, which is not named; each with as many texts as the API gives, and
    ...    at least eight of the topics under it (or all), in their order. The field is ready to be typed in.
    ${top: list}=    Api Get    /v1/trees/subject/children?parent=1
    Count Should Be    subjects-card    ${{ len($top) }}
    Page Should Not Contain    الحديث الشريف
    ${field: str}=    Execute Javascript    return document.activeElement.dataset.robotframeworkId;
    Should Be Equal    ${field}    reference-filter
    FOR    ${topic}    IN    @{top}
        The Card Should Have Its First Topics    ${topic}[id]
    END
    ${count: dict}=    Api Get    /v1/subjects/${FAMILY}/count
    ${texts: list}=    Api Get    /v1/subjects/${FAMILY}/hits
    Should Be Equal    ${count}[texts]    ${{ len($texts) }}
    Element Attribute Value Should Be
    ...    css:[data-robotframework-id="subjects-card"][data-id="${FAMILY}"] [data-robotframework-id="subjects-card-count"]
    ...    data-value    ${count}[texts]
    Screenshot In All Themes    subjects-cards

By Browsing, «بر الوالدين» Is Four Clicks From The Menu
    [Documentation]    The menu, «آداب الأسرة» on the card of التربية والأسرة, and two topics in the columns.
    Show    /books
    Press    nav-subjects
    Wait Until Element Is Visible    ${UNDER}\[data-id="${MANNERS}"]    10s
    Click Element    ${UNDER}\[data-id="${MANNERS}"]
    The Columns Should Be Open At    ${MANNERS}
    Open The Topic    ${RIGHTS}
    Open The Topic    ${BIRR}
    The Way Should Be    ${FAMILY}    ${MANNERS}    ${RIGHTS}    ${BIRR}
    Texts Should Be Those Of    ${BIRR}

By The Search, It Is One Click From The Menu
    [Documentation]    The menu; then typed, the field having the cursor already, and Enter.
    Show    /books
    Press    nav-subjects
    Wait For    subjects-cards
    Press Keys    None    بر الوالدين
    Wait For    reference-hit
    Press Keys    None    ENTER
    The Columns Should Be Open At    ${BIRR}
    Texts Should Be Those Of    ${BIRR}

Each Level Stands To The Left Of The One Before, The Topics Around In Sight
    [Documentation]    Another topic of an earlier column takes the place of the columns after it.
    Open The Card Of    ${FAMILY}
    Open The Topic    ${MANNERS}
    ${lefts: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="subjects-column"]')].map((c) => c.getBoundingClientRect().left);
    Should Be True    len($lefts) == 3 and $lefts == sorted($lefts, reverse=True)    ${lefts}
    ${under: list}=    Api Get    /v1/trees/subject/children?parent=${FAMILY}
    Count Should Be    subjects-item    ${{ 13 + len($under) + 6 }}
    Open The Topic    68
    The Way Should Be    68
    Count Should Be    subjects-column    2

More Levels Than Fit Show The Newest, And The Earlier Ones Are Reached
    [Documentation]    Sixteen levels, one with no other in sight of the first; none is cut at the side; the button at
    ...    the edge goes back to the first. The page itself does not scroll sideways.
    Show    /subjects/20364
    The Columns Should Be Open At    20364
    Count Should Be    subjects-column    16
    Wait Until Keyword Succeeds    5s    100 ms    No Column Should Be Cut
    The Page Should Not Scroll Sideways
    Id Should Be Disabled    subjects-columns-after
    FOR    ${_}    IN RANGE    16
        ${more: bool}=    Execute Javascript
        ...    return !document.querySelector('[data-robotframework-id="subjects-columns-before"]').disabled;
        IF    not ${more}    BREAK
        Press    subjects-columns-before
        Wait Until The Strip Is Still
    END
    ${first: bool}=    Execute Javascript
    ...    const s = ${STRIP}.getBoundingClientRect();
    ...    return Math.abs(document.querySelector('[data-robotframework-id="subjects-column"]').getBoundingClientRect().right - s.right) <= 1;
    Should Be True    ${first}
    No Column Should Be Cut

While One Reads, The Columns Fold To One Line That Leads Back
    [Documentation]    The line stays at the top of the texts; the button in it brings the columns back, a topic of it
    ...    opens that topic with the columns.
    Show    /subjects/${BIRR}
    The Columns Should Be Open At    ${BIRR}
    Read Down To    1500
    The Line Should Stand At The Top
    Screenshot In All Themes    subjects-reading
    Press Without A Scroll    subjects-columns-show
    Wait Until Keyword Succeeds    5s    100 ms    Scroll Should Be    0
    The Columns Should Be Open At    ${BIRR}
    Read Down To    1500
    Click Element    ${PART}\[data-id="${RIGHTS}"]
    The Columns Should Be Open At    ${RIGHTS}
    Wait Until Keyword Succeeds    5s    100 ms    Scroll Should Be    0
    Texts Should Be Those Of    ${RIGHTS}

One Comes Back To The Same Place
    [Documentation]    A hadith opened from the second page of a topic's texts, deep in it, its column scrolled by hand:
    ...    back in the tab, all of it is as it was left. Then Back, a topic at a time, to the cards.
    Open The Card Of    36927
    Open The Topic    37513
    Open The Topic    37668
    Turn To Page    css:[data-robotframework-id="nodes-pager"]    2
    Execute Javascript    document.querySelector('[data-over="37668"]').scrollTop = 700;
    Read Down To    1100
    ${before: list}=    The Place
    Click Element    xpath:(//*[@data-robotframework-id="nodes-item"])[8]
    Wait For    viewer-screen
    Press    tab-0-show
    Wait Until Keyword Succeeds    10s    200 ms    The Place Should Be    ${before}
    Back Through The Topics To The Cards    37513    36927
    FOR    ${_}    IN RANGE    3
        Press    top-forward
    END
    Wait Until Keyword Succeeds    10s    200 ms    The Place Should Be    ${before}

The Keys Go Along A Column And Between The Columns
    [Documentation]    From the field down to the cards; Enter opens one, the keyboard goes on in the columns: down, left
    ...    into a topic (which opens), right to the one over it; the topic under the keyboard is always seen.
    ${under: list}=    Api Get    /v1/trees/subject/children?parent=68
    The Key Should Go To    ARROW_DOWN    2
    The Key Should Go To    ENTER    2
    The Columns Should Be Open At    2
    The Key Should Go To    ARROW_DOWN    68
    The Key Should Go To    ARROW_LEFT    ${under}[0][id]
    The Columns Should Be Open At    68
    The Key Should Go To    END    ${under}[-1][id]
    The Key Should Go To    ENTER    ${under}[-1][id]
    The Columns Should Be Open At    ${under}[-1][id]
    The Key Should Go To    ARROW_RIGHT    68
    The Key Should Go To    HOME    2
    Screenshot In Theme    light    subjects-keyboard.png

The Longest Level Opens At Once
    [Documentation]    268 topics: painted within 300 ms of the click, the slowest of five; each is there, without pages.
    VAR    @{times: float}=    @{EMPTY}
    FOR    ${_}    IN RANGE    5
        Show    /subjects/37797
        The Columns Should Be Open At    37797
        ${ms: float}=    Opened After    38135
        Append To List    ${times}    ${ms}
    END
    Log    268 topics painted: ${times} ms
    Should Be True    max($times) <= 300    ${times}
    ${n: int}=    Get Element Count    css:[data-over="38135"] [data-robotframework-id="subjects-item"]
    Should Be Equal As Integers    ${n}    268

It Works In A Small Window And In A Wide One
    [Documentation]    At 1024x600 (100% and 150%) and at 1920x1080: no sideways scroll, no column cut, the way in sight,
    ...    and the line of the way in the window, under the columns.
    ${width}    ${height}=    Get Window Size
    FOR    ${w}    ${h}    ${percent}    IN    1024    600    100    1024    600    150    1920    1080    100
        Set Window Size    ${w}    ${h}
        Interface At    ${percent}
        Show    /subjects
        Wait For    subjects-cards
        The Page Should Not Scroll Sideways
        Capture Page Screenshot    subjects-${w}-${percent}-cards.png
        FOR    ${topic}    IN    ${BIRR}    38135
            The Topic Should Be Whole In The Window    ${topic}
            Capture Page Screenshot    subjects-${w}-${percent}-${topic}.png
        END
    END
    [Teardown]    Run Keywords    Interface At    100
    ...    AND    Set Window Size    ${width}    ${height}


*** Keywords ***
Start Again
    [Documentation]    The first tab alone, on the cards, with nothing typed.
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /subjects
    ${typed: int}=    Count Of    reference-filter-clear
    IF    ${typed}    Press    reference-filter-clear
    Wait For    subjects-cards

The Card Should Have Its First Topics
    [Documentation]    The first of the topics under the main topic, in the tree's order: eight at least, or all.
    [Arguments]    ${id: int}
    ${under: list}=    Api Get    /v1/trees/subject/children?parent=${id}
    ${shown: list}=    Execute Javascript
    ...    const card = document.querySelector('[data-robotframework-id="subjects-card"][data-id="${id}"]');
    ...    const links = card.querySelectorAll('[data-robotframework-id="subjects-card-under"]');
    ...    return [...links].map((a) => Number(a.dataset.id));
    Should Be True    len($shown) >= min(8, len($under))    ${id}
    Should Be True    $shown == [t["id"] for t in $under][:len($shown)]    ${id}

Back Through The Topics To The Cards
    [Documentation]    By the back button: each topic in turn, then the cards.
    [Arguments]    @{topics: int}
    FOR    ${topic}    IN    @{topics}
        Press    top-back
        The Columns Should Be Open At    ${topic}
    END
    Press    top-back
    Wait For    subjects-cards

The Topic Should Be Whole In The Window
    [Documentation]    Its way in view, no column cut, the line of the way under the columns in the window.
    [Arguments]    ${topic: int}
    Show    /subjects/${topic}
    Wait For    nodes-item
    The Page Should Not Scroll Sideways
    The Columns Should Be Open At    ${topic}
    Wait Until Keyword Succeeds    5s    100 ms    No Column Should Be Cut
    ${seen: bool}=    Execute Javascript
    ...    const r = document.querySelector('[data-robotframework-id="subjects-path"]').getBoundingClientRect();
    ...    return r.bottom <= window.innerHeight;
    Should Be True    ${seen}

The Key Should Go To
    [Documentation]    A key pressed where the keyboard is brings it to the topic.
    [Arguments]    ${key: str}    ${id: int}
    Press Keys    None    ${key}
    The Keyboard Should Be On    ${id}

Screenshot In All Themes
    [Documentation]    A picture of the screen in each theme, then the light one again.
    [Arguments]    ${name: str}
    FOR    ${theme}    IN    dark    calm    sepia    light
        Screenshot In Theme    ${theme}    ${name}-${theme}.png
    END

Read Down To
    [Documentation]    The content scrolled there, once the texts are drawn.
    [Arguments]    ${top: int}
    Wait For    nodes-item
    Execute Javascript    ${CONTENT}.scrollTop = ${top};
    Scroll Should Be    ${top}
    Wait Until Element Is Enabled    css:[data-robotframework-id="subjects-columns-show"]    5s

Press Without A Scroll
    [Documentation]    A click on what is in sight already (Press brings it to the middle first).
    [Arguments]    ${id: str}
    Click Element    css:[data-robotframework-id="${id}"]

Scroll Should Be
    [Documentation]    The content's scroll.
    [Arguments]    ${top: int}
    ${now: int}=    Execute Javascript    return Math.round(${CONTENT}.scrollTop);
    Should Be True    abs(${now} - ${top}) <= 2    ${now}

The Place
    [Documentation]    What is shown: the way, each column's scroll, the page of the texts, the content's scroll.
    ${place: list}=    Execute Javascript
    ...    const way = [...document.querySelectorAll('[data-robotframework-id="subjects-columns"] .on')].map((e) => e.dataset.id);
    ...    const tops = [...document.querySelectorAll('[data-robotframework-id="subjects-column"]')].map((c) => Math.round(c.scrollTop));
    ...    const page = document.querySelector('[data-robotframework-id="nodes-pager"] [data-robotframework-id="pager-status"]');
    ...    return [way, tops, page.dataset.page, Math.round(${CONTENT}.scrollTop)];
    RETURN    ${place}

The Place Should Be
    [Documentation]    The Place, now.
    [Arguments]    ${expected: list}
    ${place: list}=    The Place
    Should Be Equal    ${place}    ${expected}

The Line Should Stand At The Top
    [Documentation]    One line of the way at the top of the texts, the columns out of sight.
    ${line: list}=    Execute Javascript
    ...    const line = document.querySelector('[data-robotframework-id="subjects-path"]').getBoundingClientRect();
    ...    const c = ${CONTENT}.getBoundingClientRect();
    ...    const box = ${STRIP}.getBoundingClientRect();
    ...    return [Math.round(line.top - c.top), line.height, box.bottom <= c.top, c.top % 1];
    Should Be True    ${line}[0] == 0 and ${line}[1] < 60 and ${line}[2]    ${line}
    # with a part of a pixel a line of the text was drawn above it
    Should Be Equal As Numbers    ${line}[3]    0

The Keyboard Should Be On
    [Documentation]    The topic with the number has the focus, and is seen whole.
    [Arguments]    ${id: int}
    Wait Until Keyword Succeeds    5s    100 ms    The Focus Should Be Seen On    ${id}

The Focus Should Be Seen On
    [Documentation]    As The Keyboard Should Be On, now; its ring is drawn.
    [Arguments]    ${id: int}
    ${on: list}=    Execute Javascript
    ...    const e = document.activeElement;
    ...    const r = e.getBoundingClientRect();
    ...    const box = (e.closest(".column") ?? ${CONTENT}).getBoundingClientRect();
    ...    return [e.dataset.id, e.matches(":focus-visible") && r.top >= box.top - 1 && r.bottom <= box.bottom + 1];
    Should Be Equal    ${on}    ${{ [str($id), True] }}

Wait Until The Strip Is Still
    [Documentation]    The columns have come to rest after a scroll.
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    let [at, still] = [NaN, 0];
    ...    const look = () => {
    ...    const now = ${STRIP}.scrollLeft;
    ...    still = now === at ? still + 1 : 0;
    ...    at = now;
    ...    if (still < 10) requestAnimationFrame(look); else done();
    ...    };
    ...    look();

No Column Should Be Cut
    [Documentation]    Each column is whole in the strip or out of it.
    ${cut: int}=    Execute Javascript
    ...    const s = ${STRIP}.getBoundingClientRect();
    ...    return [...document.querySelectorAll('[data-robotframework-id="subjects-column"]')].filter((c) => {
    ...    const r = c.getBoundingClientRect();
    ...    const seen = Math.min(r.right, s.right) - Math.max(r.left, s.left);
    ...    return seen > 2 && seen < r.width - 2;
    ...    }).length;
    Should Be Equal As Integers    ${cut}    0

Opened After
    [Documentation]    From the click on a topic to its column painted, in ms.
    [Arguments]    ${id: int}
    ${ms: float}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const t0 = performance.now();
    ...    document.querySelector('[data-robotframework-id="subjects-item"][data-id="${id}"]').click();
    ...    const look = () => {
    ...    if (document.querySelector('[data-over="${id}"] button') === null) requestAnimationFrame(look);
    ...    else requestAnimationFrame(() => setTimeout(() => done(performance.now() - t0), 0));
    ...    };
    ...    look();
    RETURN    ${ms}
