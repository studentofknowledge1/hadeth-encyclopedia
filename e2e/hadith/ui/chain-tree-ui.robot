*** Settings ***
Documentation       UI: the chain tree (شجرة الأسانيد) of a hadith shows the chains talib-cli gives (its route), from
...                 the Companion down to the compilers, with the madār marked. Bukhari 1 (node 5): its takhreej's chains
...                 run single from عمر بن الخطاب (4677) to يحيى بن سعيد الأنصاري (6932), the madār, then spread.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /chains/5
Suite Teardown      Close The App
Test Setup          Show Fresh    /chains/5
Test Tags           ui    hadith    chain-tree


*** Variables ***
${HADITH}       5
${COMPANION}    4677
${MADAR}        6932


*** Test Cases ***
The Reader Opens The Tree Of Its Hadith
    Show    /node/${HADITH}
    Press    viewer-chain-tree
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/chains/${HADITH}
    Wait For    chain-tree-node

The Counts Are The Cli's
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    chain-tree-chains    ${tree}[chains]
    Number Should Be    chain-tree-hadiths    ${tree}[hadiths]
    ${books}=    Evaluate    len({e["book"] for e in $tree["ends"]})
    Number Should Be    chain-tree-books    ${books}

The Companion Comes First And Carries Every Chain Of His Branch
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    Wait For    chain-tree-node
    ${first}=    Get Element Attribute    css:[data-robotframework-id="chain-tree-node"]    data-narrator
    Should Be Equal As Strings    ${first}    ${COMPANION}
    ${chains}=    Get Element Attribute    css:[data-robotframework-id="chain-tree-node"]    data-chains
    Should Be Equal As Strings    ${chains}    ${tree}[nodes][0][chains]

The Madar Is Marked Where The Chains Spread
    Wait For    chain-tree-madar
    ${shown}=    Get Element Attribute    css:.pill.madar    data-narrator
    Should Be Equal As Strings    ${shown}    ${MADAR}
    Count Should Be    chain-tree-madar    1

The Hadith's Own Chains Are A Scope Of Their Own
    Press    chain-tree-scope-hadith
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/chains/${HADITH}/hadith
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=hadith
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    chain-tree-chains    ${tree}[chains]
    Press    chain-tree-scope-takhreej
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/chains/${HADITH}/takhreej

A Narrator's Card Shows Ibn Hajar's Grade And His Chains
    ${who}=    Api Get    /v1/narrators/${MADAR}
    Wait For    chain-tree-madar
    Click Element    css:.pill.madar
    Wait For    chain-tree-card
    Text Should Contain    chain-tree-card-ibn-hajar    ${{ $who['rank_ibn_hajar'].strip() }}
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    Text Should Contain    chain-tree-card-chains    ${tree}[chains]

The Card Leads To The Narrator's Page
    Wait For    chain-tree-madar
    Click Element    css:.pill.madar
    Press    chain-tree-card-narrator
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/narrator/${MADAR}

Folding The Madar Hides His Students
    Wait For    chain-tree-madar
    ${before}=    Count Of    chain-tree-node
    Execute Javascript    document.querySelector('.pill.madar ~ [data-robotframework-id="chain-tree-fold"]').click()
    # the Companion, the two links below him and the madar
    Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    chain-tree-node    4
    Should Be True    4 < ${before}

Open All Shows Every Narrator Of Every Chain
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    ${n}=    Get Length    ${tree}[nodes]
    Press    chain-tree-open-all
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    chain-tree-node    ${n}

The Tree Is Kept As Left When Another Tab Is Shown
    [Documentation]    The tree opened from the reader is a tab of its own; «افتح الكل», a zoom and a scroll, then
    ...    another tab shown and this one again: the tree is as it was left (it was drawn again from the madār).
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    ${n}=    Get Length    ${tree}[nodes]
    Show    /node/${HADITH}
    Press    viewer-chain-tree
    Wait For    chain-tree-node
    ${tab}    ${zoom}    ${scroll}=    Open All Then Zoom And Scroll    ${n}
    Press    tab-0-show
    Wait For Absent    chain-tree-viewport
    Press    ${tab}
    Wait For    chain-tree-node
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    chain-tree-node    ${n}
    Text Should Be    chain-tree-zoom    ${zoom}
    ${back}=    Viewport Scroll
    Should Be True    abs(${back} - ${scroll}) <= 2    the scroll was ${scroll}, it is ${back}

An End Opens Its Hadith In The Reader
    Press    chain-tree-open-all
    Wait For    chain-tree-end
    ${hadith}=    Get Element Attribute    css:[data-robotframework-id="chain-tree-end"]    data-hadith
    Press    chain-tree-end
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${hadith}

Resting On A Book At An End Shows Its Hadith In The Card
    [Documentation]    A book at the end of a chain is a reference: the pointer on it
    ...    opens its card with the book, part/page and number the route gives and the hadith's text; a click opens
    ...    it in a new tab.
    ${tree}=    Api Get    /v1/hadith/${HADITH}/chain-tree?scope=takhreej
    Press    chain-tree-open-all
    Wait For    chain-tree-end
    VAR    ${end: str}=    css:[data-robotframework-id="chain-tree-end"]
    ${hadith: str}=    Get Element Attribute    ${end}    data-hadith
    ${by}=    Evaluate    {str(e["hadith"]): e for e in $tree["ends"]}
    VAR    ${e}=    ${by}[${hadith}]
    Reference Card Should Show    ${end}    ${e}[title] ${e}[part]/${e}[page] برقم ${e}[number]
    Element Attribute Value Should Be    css:[data-robotframework-id="reference-card"]    data-node    ${hadith}
    A Click On The Reference Opens A Tab At    ${end}    \#/node/${hadith}

The Card Of An End In Light And Dark
    [Documentation]    The card of Bukhari 1's own end, «صحيح البخاري ١/٦ برقم ١», in the app's Arabic digits
    ...    (screenshots kept, light and dark); the tree's own hadith over it is a reference with the same card.
    [Setup]    Use Arabic Digits
    Show Fresh    /chains/${HADITH}
    Press    chain-tree-open-all
    VAR    ${end: str}=    css:[data-robotframework-id="chain-tree-end"][data-hadith="${HADITH}"]
    Wait Until Page Contains Element    ${end}    timeout=10s
    Reference Card Should Show    ${end}    صحيح البخاري ١/٦ برقم ١
    Screenshot In Theme    light    chain-tree-reference-card-light.png
    Screenshot In Theme    dark    chain-tree-reference-card-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card
    Reference Card Should Show    css:[data-robotframework-id="chain-tree-source"]    صحيح البخاري ١/٦ برقم ١
    [Teardown]    Light Theme And Latin Digits

The Zoom Buttons Change The Size
    Wait For    chain-tree-zoom
    ${before}=    Text Of    chain-tree-zoom
    Press    chain-tree-zoom-out
    ${after}=    Text Of    chain-tree-zoom
    Should Not Be Equal    ${before}    ${after}

A Hadith Without Chains Says So
    Show    /chains/1
    Wait For    chain-tree-empty


*** Keywords ***
Open All Then Zoom And Scroll
    [Documentation]    In the tree's own tab (not the home tab): every branch opened, one step of zoom out, the
    ...    viewport scrolled down. Returns the tab's id, the zoom shown and the scroll.
    [Arguments]    ${n: int}
    ${tab}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="tabs"] [aria-selected="true"]').dataset.robotframeworkId
    Should Not Be Equal    ${tab}    tab-0-show
    Press    chain-tree-open-all
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    chain-tree-node    ${n}
    Press    chain-tree-zoom-out
    ${zoom}=    Text Of    chain-tree-zoom
    Execute Javascript    document.querySelector('[data-robotframework-id="chain-tree-viewport"]').scrollTop = 300;
    Sleep    0.3s    a frame for the scroll to be kept
    ${scroll}=    Viewport Scroll
    RETURN    ${tab}    ${zoom}    ${scroll}

Viewport Scroll
    [Documentation]    How far down the tree's viewport is scrolled, in whole px.
    ${top}=    Execute Javascript
    ...    return Math.round(document.querySelector('[data-robotframework-id="chain-tree-viewport"]').scrollTop);
    RETURN    ${top}
