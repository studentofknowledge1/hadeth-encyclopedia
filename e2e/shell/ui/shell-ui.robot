*** Settings ***
Documentation       UI: the frame around the screens: each tab's back and forward and the scroll it comes back to,
...                 closing tabs and moving between them with the arrows, the quick search shortcut, the theme button,
...                 and the side list in a narrow window.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Only The Home Tab On    /books
Test Tags           ui    shell


*** Test Cases ***
Back And Forward Step Through The Tab's History
    Show    /narrators
    Wait For    narrators-table
    Id Should Be Disabled    top-forward
    Press    top-back
    Wait For    books-screen
    Location Hash Should Be    \#/books
    Press    top-forward
    Wait For    narrators-screen
    Location Hash Should Be    \#/narrators
    Id Should Be Disabled    top-forward

Going Back Returns To Where The Screen Was Scrolled
    [Documentation]    A new place starts at the top; back shows the place left at the scroll it was left with.
    Wait For    books-table
    ${left}=    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="tab-panel"]');
    ...    e.scrollTop = e.scrollHeight / 2; return e.scrollTop;
    Should Be True    ${left} > 300    the books screen is too short to scroll (${left} px)
    Show    /statistics
    Wait For    statistics-table
    Wait Until Keyword Succeeds    5s    200 ms    Scroll Should Be Near    0
    Press    top-back
    Wait For    books-table
    Wait Until Keyword Succeeds    5s    200 ms    Scroll Should Be Near    ${left}

Closing A Tab Shows The Next One
    [Documentation]    By its button: the focus goes to what the tab shown then holds (tab-arrows-ui.robot).
    ${first}    ${second}=    Open Two Books In Tabs
    Press    tab-1-show
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${first}[title]
    Press    tab-1-close
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    2
    Element Attribute Value Should Be    css:[data-robotframework-id="tab-1-show"]    aria-selected    true
    Focus Should Be On    tab-panel
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${second}[title]

Closing All Tabs Leaves The Home Tab
    Open Two Books In Tabs
    Press    tabs-close-all
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    1
    Wait For Absent    tabs-close-all
    Element Attribute Value Should Be    css:[data-robotframework-id="tab-0-show"]    aria-selected    true
    Focus Should Be On    tab-panel
    Wait For    books-screen

Many Tabs Keep Their Names Whole And The One Shown In View
    [Documentation]    Past the bar's width the tabs scroll: each keeps its whole name (a book and a hadith number), the
    ...    tab opened last and the one reached by the arrows are in view, «إغلاق الكل» beside the tabs.
    Open Twelve Hadiths From A Search
    Tabs Should Be    13
    No Tab Name Should Be Cut
    Execute Javascript    document.querySelector('[data-robotframework-id="tab-0-show"]').focus()
    Press Keys    None    ARROW_RIGHT
    Wait Until Keyword Succeeds    5s    200 ms    The Shown Tab Should Be In View    12
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    5s    200 ms    The Shown Tab Should Be In View    0
    Element Should Be Visible    css:[data-robotframework-id="tabs-close-all"]

The Arrow Keys Move Between The Tabs
    [Documentation]    The bar runs right to left: the right arrow goes to the tab before, the left one to the next. For
    ...    one who came to it by the keyboard (after a click the arrows are the text's, tab-arrows-ui.robot).
    ${first}    ${second}=    Open Two Books In Tabs
    Press    tab-2-show
    Execute Javascript    document.querySelector('[data-robotframework-id="tab-2-show"]').focus()
    Press Keys    None    ARROW_RIGHT
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    tab-1-show
    Element Attribute Value Should Be    css:[data-robotframework-id="tab-1-show"]    aria-selected    true
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${first}[title]
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    tab-2-show
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${second}[title]
    Press Keys    None    ARROW_LEFT
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    tab-0-show
    Wait For    books-screen

A Slash Puts The Cursor In The Quick Search
    Wait For    books-table
    Execute Javascript    document.activeElement?.blur()
    Press Keys    None    /
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    top-search
    ${typed}=    Value Of    top-search
    Should Be Empty    ${typed}

A Slash Typed In A Field Stays In The Field
    Empty The Field    books-filter
    Press Keys    css:[data-robotframework-id="books-filter"]    /
    Focus Should Be On    books-filter
    ${typed}=    Value Of    books-filter
    Should Be Equal    ${typed}    /
    [Teardown]    Empty The Field    books-filter

Ctrl+K Puts The Cursor In The Quick Search From A Field
    Enter    books-filter    بخاري
    Press Keys    css:[data-robotframework-id="books-filter"]    CTRL+k
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    top-search
    ${kept}=    Value Of    books-filter
    Should Be Equal    ${kept}    بخاري
    [Teardown]    Empty The Field    books-filter

The Theme Button Goes Through The Themes And Changes The Colours
    [Documentation]    Light, sepia, the calm dark, dark, then the system's: each named on the button and drawn in its own colours.
    Theme Button Until    فاتح
    ${light}=    Shown Theme And Background
    Press    top-theme
    Theme Button Should Name    ورقي
    ${sepia}=    Shown Theme And Background
    Press    top-theme
    Theme Button Should Name    داكن هادئ
    ${calm}=    Shown Theme And Background
    Press    top-theme
    Theme Button Should Name    داكن
    ${dark}=    Shown Theme And Background
    Should Be True    [$light[0], $sepia[0], $calm[0], $dark[0]] == ["light", "sepia", "calm", "dark"]
    Should Be True    len({$light[1], $sepia[1], $calm[1], $dark[1]}) == 4    one background for two themes
    Press    top-theme
    Theme Button Should Name    حسب النظام
    ${auto}=    Shown Theme And Background
    Should Be True    $auto[0] in ("light", "dark")

A Narrow Window Shows The Side List As Icons
    [Documentation]    Under 62rem the side list keeps its icons only (as it does once work starts, nav-rail-ui.robot);
    ...    the screen fits the window and the list still leads to the screens.
    ${width}    ${height}=    Get Window Size
    Set Window Size    760    ${height}
    Wait Until Element Is Not Visible    css:[data-robotframework-id="nav-books"] span    timeout=5s
    Element Should Be Visible    css:[data-robotframework-id="nav-books"] i
    ${side}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="nav"]').getBoundingClientRect().width
    Should Be True    ${side} < 100    the side list is ${side} px wide
    Wait For    books-table
    ${overflow}=    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="tab-panel"]');
    ...    return e.scrollWidth - e.clientWidth;
    Should Be True    ${overflow} <= 1    the books screen is ${overflow} px wider than the window
    Press    nav-narrators
    Wait For    narrators-screen
    [Teardown]    Restore The Window    ${width}    ${height}


*** Keywords ***
Only The Home Tab On
    [Documentation]    Close every tab but home and show the screen in it, fresh.
    [Arguments]    ${hash: str}
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    IF    ${n} > 2
        Press    tabs-close-all
    ELSE IF    ${n} == 2
        Press    tab-1-close
    END
    Wait Until Keyword Succeeds    5s    200 ms    Tabs Should Be    1
    Show Fresh    ${hash}

Empty The Field
    [Documentation]    Take out all the text of the field with the id.
    [Arguments]    ${id: str}
    Clear Element Text    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}

Tabs Should Be
    [Documentation]    The bar has that many tabs.
    [Arguments]    ${expected: int}
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    Should Be Equal As Integers    ${n}    ${expected}

Open Twelve Hadiths From A Search
    [Documentation]    From a search in the home tab, open its first twelve hits, each in a tab of its own. The home tab
    ...    is clicked at its middle once the tabs scroll past the bar's width: the bar's scrollbar once lay over the
    ...    lower half of the tabs and took that click (ElementNotInteractable; a user's click scrolled the bar).
    Show    /search/الصلاة
    Wait For    search-hit
    FOR    ${i}    IN RANGE    12
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="search-hit"]')[${i}].click()
        Wait For    viewer-content
        Press    tab-0-show
        Wait For    search-hit
    END

No Tab Name Should Be Cut
    [Documentation]    Every tab shows its whole name, and the tabs are wider than the bar (it scrolls).
    ${names}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="tabs"] [role="tab"] span')]
    ...    .filter((s) => s.scrollWidth > s.clientWidth + 1).map((s) => s.innerText)
    Should Be Empty    ${names}    names cut
    ${wider}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="tabs"]'); return b.scrollWidth > b.clientWidth;
    Should Be True    ${wider}    the tabs fit the bar: nothing scrolls

The Shown Tab Should Be In View
    [Documentation]    The tab at the place given is the one shown, and the tab bar shows it whole.
    [Arguments]    ${at: int}
    ${seen}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="tabs"]').getBoundingClientRect();
    ...    const t = document.querySelector('[data-robotframework-id="tab-${at}"]');
    ...    const r = t.getBoundingClientRect();
    ...    return t.classList.contains("on") && r.left >= b.left - 1 && r.right <= b.right + 1;
    Should Be True    ${seen}    tab ${at} is not shown in view

Open Two Books In Tabs
    [Documentation]    From the books screen in the home tab, open the first two books, each in a tab of its own: three
    ...    tabs, the second book's shown. Returns the two books (talib-cli's rows).
    ${books}=    Api Get    /v1/book-categories/2/books
    Wait For    books-table
    Press    book-${books}[0][book_id]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[0][title]
    Press    tab-0-show
    Press    book-${books}[1][book_id]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[1][title]
    Tabs Should Be    3
    RETURN    ${books}[0]    ${books}[1]

Focus Should Be On
    [Documentation]    The element with the id has the keyboard focus.
    [Arguments]    ${id: str}
    ${focused}=    Execute Javascript    return document.activeElement?.dataset?.robotframeworkId ?? ""
    Should Be Equal    ${focused}    ${id}

Scroll Should Be Near
    [Documentation]    The screen is scrolled to within 2 px of the given place.
    [Arguments]    ${expected: int}
    ${top}=    Execute Javascript    return document.querySelector('[data-robotframework-id="tab-panel"]').scrollTop
    Should Be True    abs(${top} - ${expected}) < 2    scrolled to ${top}, not ${expected}

Theme Button Should Name
    [Documentation]    The theme button names the theme shown.
    [Arguments]    ${label: str}
    Element Attribute Value Should Be    css:[data-robotframework-id="top-theme"]    aria-label    المظهر: ${label}

Theme Button Until
    [Documentation]    Press the theme button until it names the theme (at most once round them all).
    [Arguments]    ${label: str}
    FOR    ${_}    IN RANGE    5
        ${now}=    Get Element Attribute    css:[data-robotframework-id="top-theme"]    aria-label
        IF    $now == "المظهر: " + $label    RETURN
        Press    top-theme
    END
    Theme Button Should Name    ${label}

Shown Theme And Background
    [Documentation]    The theme the page is drawn in and the colour of its background.
    ${both}=    Execute Javascript
    ...    return [document.documentElement.dataset.theme, getComputedStyle(document.body).backgroundColor]
    RETURN    ${both}

Restore The Window
    [Documentation]    Give the window back its size.
    [Arguments]    ${width: int}    ${height: int}
    Set Window Size    ${width}    ${height}
    Wait Until Keyword Succeeds    5s    200 ms    Window Width Should Be    ${width}

Window Width Should Be
    [Documentation]    The window is that wide.
    [Arguments]    ${width: int}
    ${now}    ${_}=    Get Window Size
    Should Be Equal As Integers    ${now}    ${width}
