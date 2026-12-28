*** Settings ***
Documentation       UI: the keys that save a trip to the mouse: Ctrl+W closes the tab shown, Ctrl+Tab and Ctrl+Shift+Tab
...                 go along the tabs, Alt+→ and Alt+← step back and forward in the tab (keys.ts); each said in the title
...                 of the button it stands for. A screen opened from the menu puts the cursor in the box typed in next:
...                 بحث نصي's words, قائمة الرواة's names. The mouse's back and forward buttons step as Alt+→ and
...                 Alt+←, once.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Only The Home Tab
Test Tags           ui    shell


*** Test Cases ***
Ctrl+W Closes The Tab Shown And Ctrl+Tab Goes Along The Tabs
    ${books}=    Open Two Books In Tabs
    Press Keys    None    CTRL+w
    Tabs Should Be    2
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[0][title]
    Press Keys    None    CTRL+TAB
    Wait For    books-screen
    Press Keys    None    CTRL+SHIFT+TAB
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[0][title]
    ${title}=    Get Element Attribute    css:[data-robotframework-id="tab-1-close"]    title
    Should Be Equal    ${title}    إغلاق (Ctrl+W)
    # the first tab stays
    Press Keys    None    CTRL+PAGE_UP
    Wait For    books-screen
    Press Keys    None    CTRL+w
    Tabs Should Be    2

Alt And The Arrows Step Back And Forward In The Tab
    Show    /narrators
    Wait For    narrators-table
    Execute Javascript    document.activeElement?.blur()
    Press Keys    None    ALT+ARROW_RIGHT
    Wait For    books-screen
    Press Keys    None    ALT+ARROW_LEFT
    Wait For    narrators-screen
    ${title}=    Get Element Attribute    css:[data-robotframework-id="top-back"]    title
    Should Be Equal    ${title}    رجوع (Alt+→)

The Mouse's Side Buttons Step Back And Forward Once
    [Documentation]    The back button (the DOM's button 3) shows the step before, the forward button (4) the one
    ...    after. WebKitGTK steps in its own history on them too (seen with xdotool's real button 8): that step,
    ...    made here by history.go(-2) at the same moment (to a place the tab's step is not), is not a second one,
    ...    and the address names the tab's place.
    Show    /narrators
    Show    /statistics
    Wait For    statistics-screen
    Mouse Side Button    3    history.go(-2);
    Wait For    narrators-screen
    Sleep    1s    the webview's step has come
    Element Should Be Visible    css:[data-robotframework-id="narrators-screen"]
    Location Hash Should Be    \#/narrators
    Mouse Side Button    4
    Wait For    statistics-screen
    Sleep    0.6s    an address set at once would be taken for the webview's own step

The Webview's Own Keys Do Nothing
    [Documentation]    On Windows Ctrl+F and F3 opened Edge's find bar, F5 and Ctrl+R reloaded the page (the tabs and
    ...    the place in them lost), Ctrl+J showed Edge's downloads, and Alt+← in a box went back in the webview's own
    ...    history. The driver's keys do not reach Edge's own: each is seen taken from it (its default prevented).
    ...    Ctrl+P is left to it, and so are the keys of a text edited.
    Show    /narrators
    Wait For    narrators-table
    Execute Javascript    window.taken = {};
    ...    window.addEventListener("keydown", (e) => { window.taken[e.key.toLowerCase()] = e.defaultPrevented; });
    FOR    ${keys}    IN    CTRL+f    CTRL+r    CTRL+j    CTRL+u    F3    F5    F7
        Press Keys    None    ${keys}
    END
    Execute Javascript    document.querySelector('[data-robotframework-id="narrators-filter"]').focus();
    Press Keys    None    ALT+ARROW_LEFT
    Press Keys    None    CTRL+a
    ${taken}=    Execute Javascript    return window.taken;
    FOR    ${key}    IN    f    r    j    u    f3    f5    f7    arrowleft
        Should Be True    $taken.get($key)    ${key} is the webview's
    END
    Should Not Be True    $taken['a']
    Location Hash Should Be    \#/narrators

A Screen Opened From The Menu Puts The Cursor In Its Box
    Press    nav-search
    Wait For    search-screen
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    search-text
    Press    nav-narrators
    Wait For    narrators-table
    Wait Until Keyword Succeeds    5s    200 ms    Focus Should Be On    narrators-filter
    Press Keys    None    عمر
    Wait Until Keyword Succeeds    5s    200 ms    Text Should Contain    narrators-table    عمر
    Capture Page Screenshot    narrators-focused.png


*** Keywords ***
Only The Home Tab
    [Documentation]    Close every tab but home, which shows the books.
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    IF    ${n} > 2
        Press    tabs-close-all
    ELSE IF    ${n} == 2
        Press    tab-1-close
    END
    Show Fresh    /books
    Wait For    books-screen

Mouse Side Button
    [Documentation]    The mouse's button pressed and let go over the page (as WebKitGTK gives it, the DOM's
    ...    button), then the script given.
    [Arguments]    ${button: int}    ${then: str}=${EMPTY}
    Execute Javascript
    ...    for (const t of ["mousedown", "mouseup", "auxclick"])
    ...    document.body.dispatchEvent(new MouseEvent(t, {button: ${button}, bubbles: true, cancelable: true}));
    ...    ${then}

Open Two Books In Tabs
    [Documentation]    The first two books opened from the books screen, each in a tab of its own: three tabs, the
    ...    second book's shown. Returns the two books (talib-cli's rows).
    ${books}=    Api Get    /v1/book-categories/2/books
    Wait For    books-table
    Press    book-${books}[0][book_id]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[0][title]
    Press    tab-0-show
    Press    book-${books}[1][book_id]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-title    ${books}[1][title]
    Tabs Should Be    3
    RETURN    ${books}

Tabs Should Be
    [Documentation]    The tab bar shows so many tabs.
    [Arguments]    ${expected: int}
    Wait Until Keyword Succeeds    5s    200 ms    Element Count Should Be    ${expected}

Element Count Should Be
    [Documentation]    The tab bar shows so many tabs now.
    [Arguments]    ${expected: int}
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    Should Be Equal As Integers    ${n}    ${expected}

Focus Should Be On
    [Documentation]    The element with the id has the keyboard focus.
    [Arguments]    ${id: str}
    ${focused}=    Execute Javascript    return document.activeElement?.dataset?.robotframeworkId ?? ""
    Should Be Equal    ${focused}    ${id}
