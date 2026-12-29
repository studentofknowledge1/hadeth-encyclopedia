*** Settings ***
Documentation       UI: شجرة الأسانيد has the screen for its tree (a fifth of it once went to the
...                 title, the legend and a few options): all of them are in one line at every size of the window and of the
...                 interface, and the colours are explained by the button «الألوان», here and over شجرة المتون.
Resource            ../../resources/phone.resource
Suite Setup         Open The App On    /chains/5
Suite Teardown      Close The App
Test Setup          Show Fresh    /chains/5
Test Tags           ui    hadith    chain-tree


*** Variables ***
${TOGGLE}       css:[data-robotframework-id="nav-toggle"]
${LEGEND}       css:[data-robotframework-id="tree-legend-list"]
@{SIZES}        ${{ (1280, 800) }}    ${{ (1920, 1080) }}    ${{ (1024, 600) }}


*** Test Cases ***
One Line Over The Tree At Every Size And The Rest Is The Tree's
    [Documentation]    At 100% and 150%, with the side menu open and folded: every control of the line stands whole in
    ...    the window and in one row, the screen has no scroll of its own, and the tree reaches its three edges.
    ${width}    ${height}=    Get Window Size
    FOR    ${size}    IN    @{SIZES}
        Set Window Size    ${size}[0]    ${size}[1]
        FOR    ${percent}    IN    ${100}    ${150}
            Interface At    ${percent}
            Show Fresh    /chains/5
            Wait For    chain-tree-node
            FOR    ${menu}    IN    true    false
                The Side Menu Open Is    ${menu}
                The Line Should Hold All    ${size} at ${percent}%, the menu open: ${menu}
            END
        END
    END
    [Teardown]    Run Keywords    Interface At    100    AND    Set Window Size    ${width}    ${height}

The Colours Are Explained By One Button
    [Documentation]    The twelve signs (nine grades, the hadith's own chain, the madār, a cut link); Escape, a click
    ...    outside and the button itself close them.
    FOR    ${hash}    IN    /chains/5    /takhreej/5
        Show Fresh    ${hash}
        Press    tree-legend
        Wait Until Element Is Visible    ${LEGEND}
        ${signs}=    Get Element Count    ${LEGEND} li
        Should Be Equal As Integers    ${signs}    12
        Element Should Contain    ${LEGEND}    سند هذا الحديث
        Press Keys    None    ESCAPE
        Wait Until Element Is Not Visible    ${LEGEND}
        Press    tree-legend
        Wait Until Element Is Visible    ${LEGEND}
        Press    tree-legend
        Wait Until Element Is Not Visible    ${LEGEND}
        Press    tree-legend
        Wait Until Element Is Visible    ${LEGEND}
        Click Element    css:.content h2
        Wait Until Element Is Not Visible    ${LEGEND}
    END

A Narrow Line Has Its Counts Under The Colours
    ${width}    ${height}=    Get Window Size
    ${tree}=    Api Get    /v1/hadith/5/chain-tree?scope=takhreej
    Wait For    chain-tree-chains
    Set Window Size    1024    600
    Interface At    150
    Wait Until Element Is Not Visible    css:[data-robotframework-id="chain-tree-chains"]    timeout=5s
    Press    tree-legend
    Wait For    chain-tree-counts-below
    Text Should Contain    chain-tree-counts-below    ${tree}[chains] سندًا
    Text Should Contain    chain-tree-counts-below    ${tree}[hadiths] حديثًا
    [Teardown]    Run Keywords    Interface At    100    AND    Set Window Size    ${width}    ${height}

The Short Scopes Say Their Full Names
    FOR    ${scope}    ${label}    ${name}    IN    takhreej    كل الكتب    طرق الحديث في جميع كتب الموسوعة
    ...    hadith    هذا الحديث    أسانيد هذا الحديث
        VAR    ${button: str}=    css:[data-robotframework-id="chain-tree-scope-${scope}"]
        Wait Until Element Is Visible    ${button}
        Element Text Should Be    ${button}    ${label}
        Element Attribute Value Should Be    ${button}    title    ${name}
        Element Attribute Value Should Be    ${button}    aria-label    ${name}
    END

Open All Shows The Start Of A Tree Much Larger Than The Window
    [Documentation]    2,135 narrators drawn to the left and down: the Companion the tree starts from is in the window
    ...    after it, in the middle; the view was left at the far end.
    ${tree}=    Api Get    /v1/hadith/148001/chain-tree?scope=takhreej
    ${n}=    Get Length    ${tree}[nodes]
    Show Fresh    /chains/148001
    Wait For    chain-tree-node
    Press    chain-tree-open-all
    Wait Until Keyword Succeeds    20s    300 ms    Count Should Be    chain-tree-node    ${n}
    Wait Until Keyword Succeeds    5s    200 ms    The Start Should Be In The Middle
    Capture Page Screenshot    chain-tree-all-open.png

On A Phone A Note Says A Larger Screen Is Better Until It Is Closed
    [Documentation]    Upright and sideways: at most two lines over the tree, which keeps its room and is dragged as before.
    ...    Closed, it is gone for good; a tablet and the program's window never have it.
    Page Should Not Contain Element    css:[data-robotframework-id="chain-tree-note"]
    Open The App On A Phone    ${600}    ${880}    /chains/5
    Wait For    chain-tree-node
    Page Should Not Contain Element    css:[data-robotframework-id="chain-tree-note"]
    FOR    ${width}    ${height}    ${most}    ${least}    IN    ${360}    ${728}    ${50}    ${450}
    ...    ${752}    ${336}    ${40}    ${200}
        Turn The Phone    ${width}    ${height}
        The Note Should Leave The Tree Its Room    ${most}    ${least}
    END
    Press    chain-tree-note-close
    Wait For Absent    chain-tree-note
    # as at the next start: the page is read anew
    Open The App On A Phone    ${360}    ${728}    /chains/5
    Wait For    chain-tree-node
    Page Should Not Contain Element    css:[data-robotframework-id="chain-tree-note"]
    [Teardown]    Put The Phone Away


*** Keywords ***
The Note Should Leave The Tree Its Room
    [Documentation]    The note is there, no higher than the first number, and the tree no lower than the second (px).
    [Arguments]    ${most: int}    ${least: int}
    Text Should Contain    chain-tree-note    وعلى الهاتف اسحبها بإصبعك لترى بقيتها.
    ${note}=    Box Of    [data-robotframework-id="chain-tree-note"]
    ${tree}=    Box Of    [data-robotframework-id="chain-tree-viewport"]
    Should Be True    $note[1] <= $most    the note is ${note}[1] high
    Should Be True    $tree[1] >= $least    the tree is ${tree}[1] high

The Side Menu Open Is
    [Documentation]    The side menu open (true) or folded to its icons (false), by its toggle.
    [Arguments]    ${open: str}
    ${now}=    Get Element Attribute    ${TOGGLE}    aria-expanded
    IF    $now != $open    Click Element    ${TOGGLE}
    Sleep    0.5 s    the menu folds or opens in a moment

The Line Should Hold All
    [Documentation]    What stands wrong, as words: none.
    [Arguments]    ${case: str}
    ${wrong}=    Execute Javascript
    ...    const by = (id) => document.querySelector('[data-robotframework-id="' + id + '"]').getBoundingClientRect();
    ...    const line = by("chain-tree-bar"), view = by("chain-tree-viewport"), page = document.querySelector(".content");
    ...    const at = page.getBoundingClientRect(), wrong = [];
    ...    for (const e of document.querySelector('[data-robotframework-id="chain-tree-bar"]').children) {
    ...    const r = e.getBoundingClientRect();
    ...    if (r.width === 0 || r.height === 0) continue;
    ...    if (r.left < line.left - 1 || r.right > line.right + 1) wrong.push(e.textContent.trim() + " is out of the line");
    ...    if (r.top > line.top + line.height / 2 || r.bottom < line.top + line.height / 2) wrong.push(e.textContent.trim() + " is in another row");
    ...    }
    ...    if (by("chain-tree-source").width < 40) wrong.push("no room for the hadith");
    ...    if (line.height > 2.6 * parseFloat(getComputedStyle(document.documentElement).fontSize)) wrong.push("the line is " + line.height + " high");
    ...    if (page.scrollHeight > page.clientHeight + 1) wrong.push("the screen scrolls");
    ...    if (Math.abs(view.bottom - at.bottom) > 1 || Math.abs(view.left - at.left) > 1 || Math.abs(view.right - at.right) > 1) wrong.push("a margin round the tree");
    ...    if (view.height < 0.85 * at.height) wrong.push("the tree has " + view.height + " of " + at.height);
    ...    return wrong;
    Should Be Empty    ${wrong}    ${case}: ${wrong}

The Start Should Be In The Middle
    [Documentation]    The first narrator of the first chain is whole in the view, at half of its height unless the
    ...    tree's top is nearer; the tree is larger than the view both ways.
    ${wrong}=    Execute Javascript
    ...    const v = document.querySelector('[data-robotframework-id="chain-tree-viewport"]'), b = v.getBoundingClientRect();
    ...    const r = v.querySelector('.node[data-i="0"] [data-robotframework-id="chain-tree-node"]').getBoundingClientRect(), wrong = [];
    ...    if (v.scrollWidth < 2 * v.clientWidth || v.scrollHeight < 2 * v.clientHeight) wrong.push("the tree is small");
    ...    if (r.left < b.left || r.right > b.right || r.top < b.top || r.bottom > b.bottom) wrong.push("the start is out of view");
    ...    if (v.scrollTop > 0 && Math.abs((r.top + r.bottom - b.top - b.bottom) / 2) > 40) wrong.push("the start is not in the middle");
    ...    return wrong;
    Should Be Empty    ${wrong}    ${wrong}
