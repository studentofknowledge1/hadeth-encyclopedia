*** Settings ***
Documentation       UI: twenty tabs, more than the bar holds. Two arrows at the bar's ends, there only while the tabs
...                 do not fit, bring the tabs cut at their end whole into view; the tab shown is whole in view, its
...                 close button too; a close button at either end is clicked for real (WebDriver's click, at the button's
...                 place) and closes its tab, the bar staying where it is (it went back to the tab shown at each close,
...                 so the next button was no longer under the pointer). The tests go on from one another: the tabs are
...                 opened once.
Resource            ../../resources/ui.resource
Suite Setup         Open Twenty Tabs
Suite Teardown      Close The App
Test Tags           ui    shell


*** Test Cases ***
The Arrows Are There Only While The Tabs Do Not Fit
    Tabs Should Be    20
    Element Should Be Visible    css:[data-robotframework-id="tabs-later"]
    # the home tab is shown, at the bar's right end: nothing before it
    Id Should Be Disabled    tabs-earlier
    Id Should Be Enabled    tabs-later
    ${title}=    Get Element Attribute    css:[data-robotframework-id="tabs-later"]    title
    Should Be Equal    ${title}    الألسنة التالية

The Tab Shown Is Whole In View With Its Close Button
    Press Keys    None    CTRL+SHIFT+TAB
    Wait Until Keyword Succeeds    5s    200 ms    Close Button Should Be Clickable    19
    Press Keys    None    CTRL+TAB
    Wait Until Keyword Succeeds    5s    200 ms    The Bar Should Be At Its Start
    Wait Until Keyword Succeeds    5s    200 ms    Close Button Should Be Clickable    1

The Later Arrow Goes Along To The Last Tab A Bar At A Time
    [Documentation]    After each press, the tab that was cut at the left end is whole (at the right end, but for the
    ...    last press, which stops at the last tab).
    FOR    ${_}    IN RANGE    10
        ${cut}=    First Tab Cut On The Left
        IF    ${cut} < 0    BREAK
        Click Element    css:[data-robotframework-id="tabs-later"]
        Wait Until Keyword Succeeds    5s    200 ms    Tab Should Be Whole In The Bar    ${cut}
    END
    Wait Until Keyword Succeeds    5s    200 ms    Id Should Be Disabled    tabs-later
    Id Should Be Enabled    tabs-earlier
    Close Button Should Be Clickable    19

A Close Button At The Far End Closes Its Tab And The Bar Stays There
    Click Element    css:[data-robotframework-id="tab-19-close"]
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    19
    Sleep    0.5 s    the bar went back to the tab shown at once, in the same task
    Id Should Be Disabled    tabs-later
    Close Button Should Be Clickable    18
    Click Element    css:[data-robotframework-id="tab-18-close"]
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    18
    Close Button Should Be Clickable    17
    # the home tab is still the one shown
    Element Attribute Value Should Be    css:[data-robotframework-id="tab-0-show"]    aria-selected    true

A Close Button At The Near End Closes Its Tab
    Press Until It Waits    tabs-earlier
    The Bar Should Be At Its Start
    Wait Until Keyword Succeeds    5s    200 ms    Close Button Should Be Clickable    1
    ${name}=    Get Element Attribute    css:[data-robotframework-id="tab-2-show"]    title
    Click Element    css:[data-robotframework-id="tab-1-close"]
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    17
    ${now}=    Get Element Attribute    css:[data-robotframework-id="tab-1-show"]    title
    Should Be Equal    ${now}    ${name}

The Arrows Go When The Tabs Fit Again
    Click Element    css:[data-robotframework-id="tabs-close-all"]
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    1
    Wait For Absent    tabs-later
    Wait For Absent    tabs-earlier


*** Keywords ***
Open Twenty Tabs
    [Documentation]    Open the app on a search and its first nineteen hits, each in a tab of its own, home shown.
    Open The App On    /search/الصلاة
    Wait For    search-hit
    FOR    ${i}    IN RANGE    19
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="search-hit"]')[${i}].click()
        Wait For    viewer-content
        Execute Javascript    document.querySelector('[data-robotframework-id="tab-0-show"]').click()
        Wait For    search-hit
    END

Tabs Should Be
    [Documentation]    The bar has that many tabs.
    [Arguments]    ${expected: int}
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    Should Be Equal As Integers    ${n}    ${expected}

Close Button Should Be Clickable
    [Documentation]    The close button of the tab at the place given is whole inside the bar, and is what a click at
    ...    its middle reaches (nothing over it).
    [Arguments]    ${at: int}
    ${seen}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="tabs"]').getBoundingClientRect();
    ...    const c = document.querySelector('[data-robotframework-id="tab-${at}-close"]');
    ...    const r = c.getBoundingClientRect();
    ...    const hit = document.elementFromPoint((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    ...    return r.left >= b.left - 1 && r.right <= b.right + 1 && c.contains(hit);
    Should Be True    ${seen}    the close button of tab ${at} is cut or covered

First Tab Cut On The Left
    [Documentation]    The place of the first tab that runs past the bar's left edge, -1 when none does.
    ${at}=    Execute Javascript
    ...    const bar = document.querySelector('[data-robotframework-id="tabs"]');
    ...    const b = bar.getBoundingClientRect();
    ...    return [...bar.querySelectorAll('.tab')].findIndex((t) => t.getBoundingClientRect().left < b.left - 1);
    RETURN    ${at}

Tab Should Be Whole In The Bar
    [Documentation]    The tab at the place given is whole in the bar.
    [Arguments]    ${at: int}
    ${seen}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="tabs"]').getBoundingClientRect();
    ...    const r = document.querySelector('[data-robotframework-id="tab-${at}"]').getBoundingClientRect();
    ...    return r.right <= b.right + 1 && r.left >= b.left - 1;
    Should Be True    ${seen}    tab ${at} is not whole in the bar

Press Until It Waits
    [Documentation]    Press the arrow with the id until it is disabled (the bar at its end), at most ten times.
    [Arguments]    ${id: str}
    FOR    ${_}    IN RANGE    10
        ${off}=    Execute Javascript    return document.querySelector('[data-robotframework-id="${id}"]').disabled
        IF    ${off}    RETURN
        Click Element    css:[data-robotframework-id="${id}"]
        Sleep    0.6 s    the smooth scroll
    END
    Id Should Be Disabled    ${id}

The Bar Should Be At Its Start
    [Documentation]    The bar is scrolled to its right end, the home tab's.
    ${left}=    Execute Javascript    return document.querySelector('[data-robotframework-id="tabs"]').scrollLeft
    Should Be True    abs(${left}) <= 1    the bar is at ${left}
