*** Settings ***
Documentation       UI: المواضيع is a place of its own in the side menu, the third, and each topic of a
...                 hadith in «الربط الموضوعي» opens it there, with the topics around it. The page itself:
...                 subjects-columns-ui.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/subjects.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Setup          Close The Other Tabs
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    reference    services


*** Variables ***
${LINKS: str}       [data-robotframework-id="services-topic"]


*** Test Cases ***
It Is The Third Of The Side Menu And Its Only Place
    [Documentation]    The tab it had in المعاجم والفهارس is gone, and its old address leads here.
    Show    /books
    ${names: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="nav"] a')].map((a) => a.getAttribute("aria-label"));
    Should Be Equal    ${names}[:3]    ${{ ["كتب المتون", "بحث نصي", "المواضيع"] }}
    Press    nav-subjects
    Wait For    subjects-screen
    Element Attribute Value Should Be    css:[data-robotframework-id="nav-subjects"]    aria-current    page
    Text Should Contain    tab-0-show    المواضيع
    Press    nav-reference
    Wait For    reference-tab-gharib
    Page Should Not Contain Element    css:[data-robotframework-id="reference-tab-subjects"]
    Show    /reference/subjects
    Wait For    subjects-screen
    Location Hash Should Be    \#/subjects

A Topic Is Clicked, And The Place Is Named After It
    [Documentation]    Clickable: its texts are under it, its name on the tab and its number in the address.
    Show Fresh    /subjects
    Open The Card Of    2
    Text Should Be    subjects-title    كتاب العلم
    Texts Should Be Those Of    2
    Text Should Contain    tab-0-show    كتاب العلم
    Location Hash Should Be    \#/subjects/2

The Topics Are Searched From The Top Of The Screen
    [Documentation]    Searchable: the field is in sight as the screen opens; «الايمان» without its hamza and with
    ...    vowels finds the same.
    Show Fresh    /subjects
    Wait For    reference-filter
    ${seen: bool}=    Execute Javascript
    ...    const f = document.querySelector('[data-robotframework-id="reference-filter"]');
    ...    const r = f.getBoundingClientRect();
    ...    return f.placeholder === "ابحث في المواضيع…" && r.top > 0 && r.bottom < window.innerHeight / 2;
    Should Be True    ${seen}
    ${hits: dict}=    Api Get    /v1/trees/subject/search?q=الإيمان
    FOR    ${typed}    IN    الايمان    الْإِيمَانُ
        Enter    reference-filter    ${typed}
        Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    reference-filter-found    ${hits}[total]
    END

Topics Of One Name Are Told Apart By Where They Stand, And Open There
    [Documentation]    «الاستعاذة», typed with a ha, stands in three places, each told; a click opens the columns at it.
    Show Fresh    /subjects
    Enter    reference-filter    الاستعاذه
    Wait For    reference-hit
    ${hits: dict}=    Api Get    /v1/trees/subject/search?q=الاستعاذة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    reference-filter-found    ${hits}[total]
    ${where: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="reference-hit"]')].map((h) => h.innerText);
    Should Be True    len($where) > 1 and len(set($where)) == len($where)    ${where}
    Screenshot In Theme    light    subjects-search.png
    Click Element    xpath:(//*[@data-robotframework-id="reference-hit"])[2]
    The Columns Should Be Open At    ${hits}[hits][1][item][id]
    Texts Should Be Those Of    ${hits}[hits][1][item][id]

A Topic Under A Hadith Opens The Columns At It
    [Documentation]    A hadith's first topic opens in a tab, chosen and in view in the columns, with its texts, and one
    ...    goes on from there to a topic beside it. Back in the tab later, it is in view as it was.
    ${topics: list}=    Show The Topics Of    6
    VAR    ${id: int}=    ${topics}[0][id]
    Screenshot In All Themes    services-topics
    Click Element    css:${LINKS}\[data-id="${id}"]
    Wait For    subjects-screen
    Count Of Tabs Should Be    2
    The Columns Should Be Open At    ${id}
    Texts Should Be Those Of    ${id}
    Screenshot In All Themes    subjects-at-topic
    ${beside: int}=    Go On To The Topic Beside    ${id}
    Press    tab-0-show
    Wait For    viewer-screen
    Press    tab-1-show
    The Columns Should Be Open At    ${beside}

A Topic Over It Opens Too, And The Same By The Keyboard
    [Documentation]    Each level of the way is a link; the second is reached by Tab from the first and opened by Enter.
    Show The Topics Of    6
    ${ids: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('${LINKS}')].slice(0, 2).map((a) => a.dataset.id);
    Execute Javascript    document.querySelector('${LINKS}').focus();
    Press Keys    None    TAB
    Press Keys    None    ENTER
    Wait For    subjects-screen
    The Columns Should Be Open At    ${ids}[1]
    Texts Should Be Those Of    ${ids}[1]

Every Item Of The Menu Is Reached In A Small Window
    [Documentation]    At 1024x600, the interface at 100% and at 150%, the menu open: its last items by a scroll.
    ${width}    ${height}=    Get Window Size
    Set Window Size    1024    600
    FOR    ${percent}    IN    100    150
        Interface At    ${percent}
        Show    /books
        ${open}=    Get Element Attribute    css:[data-robotframework-id="nav-toggle"]    aria-expanded
        IF    "${open}" == "false"    Press    nav-toggle
        FOR    ${name}    IN    subjects    settings
            Press    nav-${name}
            Wait For    ${name}-screen
        END
        Screenshot In Theme    light    menu-small-${percent}.png
    END
    [Teardown]    Run Keywords    Interface At    100
    ...    AND    Set Window Size    ${width}    ${height}


*** Keywords ***
Close The Other Tabs
    [Documentation]    The first tab alone.
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END

Go On To The Topic Beside
    [Documentation]    A click on the topic after it, or before it, in its column: its texts. Gives its number.
    [Arguments]    ${id: int}
    ${beside: int}=    Execute Javascript
    ...    const row = document.querySelector('[data-robotframework-id="subjects-item"][data-id="${id}"]').closest("li");
    ...    const next = row.nextElementSibling ?? row.previousElementSibling;
    ...    return Number(next.querySelector("button").dataset.id);
    Open The Topic    ${beside}
    Texts Should Be Those Of    ${beside}
    RETURN    ${beside}

Show The Topics Of
    [Documentation]    The hadith with its «الربط الموضوعي» open; its topics as the API gives them.
    [Arguments]    ${hadith: int}
    Show Fresh    /node/${hadith}
    Press    services-subjects
    Wait For    services-topic
    ${topics: list}=    Api Get    /v1/nodes/${hadith}/subjects
    Count Should Be    services-item    ${{ len($topics) }}
    RETURN    ${topics}

Screenshot In All Themes
    [Documentation]    A picture of the screen in each theme, then the light one again.
    [Arguments]    ${name: str}
    FOR    ${theme}    IN    dark    calm    sepia    light
        Screenshot In Theme    ${theme}    ${name}-${theme}.png
    END
