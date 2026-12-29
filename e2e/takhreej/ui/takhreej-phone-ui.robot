*** Settings ***
Documentation       UI: التخريج on a phone held upright: no tree, whose columns left the texts a word or two a line,
...                 but the narrations one under another in its order, each with the balls of its whole chain in a row of
...                 their own, then its reference and its matn at the full width. Sideways, and on a tablet, the tree.
Resource            ../../resources/matn-tree.resource
Resource            ../../resources/phone.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Open The App On A Phone    ${360}    ${728}    /takhreej/5
Test Teardown       Put The Phone Away
Test Tags           ui    takhreej    phone


*** Test Cases ***
Each Narration Has Its Whole Chain Over Its Text
    [Documentation]    A row for each end of a chain of talib-cli's tree, and one for each narration without a chain; the balls
    ...    over a text are all the narrators of its chain, from the Companion, in the colours of their grades.
    Wait For    takhreej-matn
    ${tree}=    Api Get    /v1/hadith/5/chain-tree?scope=takhreej
    ${all}=    Api Get    /v1/hadith/5/takhreej
    ${drawn}=    Hadiths Drawn
    Should Be Equal    ${{ sorted($drawn) }}    ${{ sorted({n["id"] for n in $all}) }}
    ${ends}=    Evaluate    sum(len(n["ends"]) for n in $tree["nodes"])
    Count Should Be    takhreej-chain    ${ends}
    ${chains}=    Execute Javascript
    ...    return [...document.querySelectorAll(".chain")].map((c) => [c.dataset.chain, [...c.querySelectorAll(".ball")]
    ...    .map((b) => [Number(b.dataset.i), b.dataset.grade])]).filter((c) => c[1].length > 0)
    Should Be True    len($chains) >= 3    only ${chains} are drawn near the view
    FOR    ${chain}    IN    @{chains}
        # a row's key is the last narrator of its chain and its hadith
        ${expected}=    Chain Of The Data    ${tree}    ${{ int($chain[0].split("-")[0]) }}
        Should Be Equal    ${chain}[1]    ${expected}
    END

The Texts Have The Width And The Differing Words Are Underlined
    [Documentation]    Nothing is to be scrolled sideways, a matn has four fifths of the page beside the side menu's icons,
    ...    and the first of them begins in the upper two thirds; the same with a large interface, but for the height.
    FOR    ${percent}    IN    ${100}    ${130}
        Interface At    ${percent}
        Wait For    takhreej-matn
        ${room}=    Execute Javascript
        ...    const s = document.querySelector('[data-robotframework-id="takhreej-screen"]');
        ...    const matn = document.querySelector('[data-robotframework-id="takhreej-matn"]').getBoundingClientRect();
        ...    return [s.scrollWidth - s.clientWidth, matn.width / s.clientWidth, matn.top / innerHeight];
        Should Be Equal As Integers    ${room}[0]    0
        Should Be True    ${room}[1] >= 0.8    a matn has ${room}[1] of the page at ${percent}%
        IF    $percent == 100    Should Be True    ${room}[2] < 0.66    the first matn begins at ${room}[2] of the height
    END
    ${added}=    Underlined In    ${HUMAYDI}
    Should Be Equal    ${added}    ${{ ["الله ورسوله فهجرته إلى الله ورسوله ، ومن كانت هجرته إلى"] }}
    [Teardown]    Run Keywords    Interface At    100    AND    Put The Phone Away

A Ball Is Hit By A Finger And Leads To The Narrator
    [Documentation]    The place of a ball in a chain of usual length is at least 28 by 40 px, whatever is drawn of it, and is
    ...    its own; a narrator without a grade keeps his «?».
    Wait For    takhreej-ball
    ${missed}=    Execute Javascript
    ...    const wrong = [];
    ...    for (const b of document.querySelectorAll(".chain:first-child .ball")) {
    ...    const r = b.getBoundingClientRect(), x = r.left + r.width / 2, y = r.top + r.height / 2;
    ...    for (const [dx, dy] of [[-14, 0], [14, 0], [0, -19], [0, 19], [13, 18]])
    ...    if (document.elementFromPoint(x + dx, y + dy) !== b) wrong.push([b.dataset.i, dx, dy]);
    ...    }
    ...    return wrong
    Should Be Empty    ${missed}
    ${sign}=    Execute Javascript
    ...    return getComputedStyle(document.querySelector('.chain .ball[data-grade="none"]'), "::after").content
    Should Contain    ${sign}    ?
    ${who}=    Execute Javascript    return document.querySelectorAll(".chain:first-child .ball")[1].hash
    Click Element    css:.chain:first-child .ball:nth-of-type(2)
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    ${who}

A Line Says Where The Chains Meet
    Text Should Contain    takhreej-meet    ملتقى الأسانيد يظهر في «شجرة الأسانيد»
    Text Should Contain    takhreej-meet    أو على شاشة أكبر.
    Press    takhreej-meet-tree
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/chains/5

Sideways And On A Tablet It Is The Tree
    [Documentation]    Turned while a text is read, that text stays at the top.
    ${tree}=    Api Get    /v1/hadith/5/chain-tree?scope=takhreej
    ${nodes}=    Get Length    ${tree}[nodes]
    Wait For    takhreej-matn
    Scroll The Tree To The Text    12
    ${before}=    Text At The Top
    FOR    ${width}    ${height}    IN    ${752}    ${336}    ${600}    ${880}
        Turn The Phone    ${width}    ${height}
        Page Should Not Contain Element    css:.chain
        Page Should Not Contain Element    css:[data-robotframework-id="takhreej-meet"]
        ${balls}=    Get Element Count    css:.mtree .ball
        Should Be Equal As Integers    ${balls}    ${nodes}
        ${now}=    Text At The Top
        Should Be Equal    ${now}[key]    ${before}[key]
    END


*** Keywords ***
Chain Of The Data
    [Documentation]    The narrators of talib-cli's tree from the Companion down to the node given, each with his grade.
    [Arguments]    ${tree: dict}    ${last: int}
    ${grades}=    Evaluate    {n["id"]: n["grade"]["grade"] for n in $tree["narrators"]}
    VAR    ${at}=    ${last}
    VAR    @{chain}=    @{EMPTY}
    WHILE    $at is not None    limit=40
        VAR    ${node}=    ${tree}[nodes][${at}]
        VAR    @{chain}=    ${{ [$at, $grades[$node["narrator"]]] }}    @{chain}
        VAR    ${at}=    ${node}[parent]
    END
    RETURN    ${chain}
