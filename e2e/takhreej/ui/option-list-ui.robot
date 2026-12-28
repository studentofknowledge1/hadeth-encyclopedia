*** Settings ***
Documentation       UI: a list of choices is the app's own (OptionPicker.vue), in its themes and with a field that filters it,
...                 and not the webview's; no screen has a list of the
...                 webview's any more.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /takhreej
Suite Teardown      Close The App
Test Setup          Show Fresh    /takhreej
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    takhreej    user-data


*** Variables ***
${BOOK: str}        css:[data-robotframework-id="takhreej-book"]
${FIND: str}        css:[data-robotframework-id="takhreej-book-find"]
${LIST: str}        css:[data-robotframework-id="takhreej-book-list"]


*** Test Cases ***
The Books Are Listed In The App's Own Colours
    [Documentation]    All the books, the list whole in the window, on the ground of the theme; pictures of each.
    Press    takhreej-book
    Wait For    takhreej-book-find
    ${books: list}=    Api Get    /v1/book-categories/2/books
    Count Should Be    takhreej-book-option    ${{ len($books) }}
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    option-list-${theme}.png
        ${same: bool}=    Execute Javascript
        ...    const pop = document.querySelector('[data-robotframework-id="takhreej-book-list"]').closest("[popover]");
        ...    const probe = document.body.appendChild(document.createElement("i"));
        ...    probe.style.background = "var(--surface)";
        ...    const ground = getComputedStyle(probe).backgroundColor;
        ...    probe.remove();
        ...    return getComputedStyle(pop).backgroundColor === ground;
        Should Be True    ${same}    ${theme}
    END
    The List Should Be Whole In The Window

Typing Filters The Books Without The Hamza
    Press    takhreej-book
    Wait For    takhreej-book-find
    Press Keys    ${FIND}    سنن ابي داود
    Wait Until Keyword Succeeds    5s    100 ms    Text Should Contain    takhreej-book-option    سنن أبي داود
    Press Keys    ${FIND}    ENTER
    Wait Until Element Is Not Visible    ${LIST}
    Text Should Be    takhreej-book    سنن أبي داود
    Enter    takhreej-hadith    1
    Id Should Be Enabled    takhreej-show

The Keyboard Alone Opens, Walks, Leaves And Picks
    [Documentation]    From the button: the arrow opens, Escape leaves the choice as it was, the arrows and Enter pick
    ...    the third.
    ${names: list}=    Options Of    takhreej-book
    Set Focus To Element    ${BOOK}
    Press Keys    None    ARROW_DOWN
    Wait Until Element Is Visible    ${LIST}
    Element Attribute Value Should Be    ${BOOK}    aria-expanded    true
    Press Keys    None    ARROW_DOWN    ESCAPE
    Wait Until Element Is Not Visible    ${LIST}
    Text Should Be    takhreej-book    اختر الكتاب
    Element Should Be Focused    ${BOOK}
    Press Keys    None    ARROW_DOWN
    Wait Until Element Is Visible    ${LIST}
    Press Keys    None    ARROW_DOWN    ARROW_DOWN    ENTER
    Wait Until Element Is Not Visible    ${LIST}
    Text Should Be    takhreej-book    ${names}[2]

Tab Leaves The List For The Field After It
    Set Focus To Element    ${BOOK}
    Press Keys    None    ARROW_DOWN
    Wait Until Element Is Visible    ${LIST}
    Press Keys    None    TAB
    Wait Until Element Is Not Visible    ${LIST}
    Element Should Be Focused    css:[data-robotframework-id="takhreej-hadith"]

The List Is Whole In A Small Window
    [Documentation]    1024x600, the interface at 100% and at 150%: the last book is reached and picked.
    ${width}    ${height}=    Get Window Size
    Set Window Size    1024    600
    FOR    ${percent}    IN    100    150
        Interface At    ${percent}
        Show Fresh    /takhreej
        Press    takhreej-book
        Wait For    takhreej-book-list
        The List Should Be Whole In The Window
        Screenshot In Theme    light    option-list-small-${percent}.png
        Press Keys    None    ARROW_UP    ENTER
        Wait Until Element Is Not Visible    ${LIST}
        ${names: list}=    Options Of    takhreej-book
        Text Should Be    takhreej-book    ${names}[-1]
    END
    [Teardown]    Run Keywords    Interface At    100
    ...    AND    Set Window Size    ${width}    ${height}

In A Dialog Escape Closes The List Alone
    [Documentation]    The category of a comment: a short list has no field; the dialog stays, with what was typed.
    Add A Category
    Show Fresh    /node/6983
    Press    viewer-comment
    Wait For    comments-body
    Enter    comments-body    نص
    Press    comments-category-pick
    Wait For    comments-category-pick-list
    Page Should Not Contain Element    css:[data-robotframework-id="comments-category-pick-find"]
    Press Keys    None    ESCAPE
    Wait Until Element Is Not Visible    css:[data-robotframework-id="comments-category-pick-list"]
    ${typed: str}=    Value Of    comments-body
    Should Be Equal    ${typed}    نص
    Press Keys    None    ESCAPE
    Wait For Absent    comments-body
    [Teardown]    Clear The User Data

No Screen Has A List Of The Webview's
    FOR    ${hash}    IN    /takhreej    /compare    /comments    /subjects/2    /search    /settings    /narrators
        Show Fresh    ${hash}
        Page Should Not Contain Element    css:select
    END


*** Keywords ***
Add A Category
    [Documentation]    A category of comments in user.db, through the app's API (POST /v1/user/categories).
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/categories";
    ...    fetch(user, { method: "POST", headers: { "Content-Type": "application/json" },
    ...    body: JSON.stringify({ parent: null, name: "فوائد" }) })
    ...    .then((r) => done(r.ok ? "ok" : String(r.status)), (e) => done(String(e)));
    Should Be Equal    ${result}    ok

The List Should Be Whole In The Window
    [Documentation]    The box of the list, its field with it, is within the window's four sides.
    ${in: bool}=    Execute Javascript
    ...    const pop = document.querySelector('[data-robotframework-id="takhreej-book-list"]').closest("[popover]");
    ...    const r = pop.getBoundingClientRect();
    ...    return r.top >= 0 && r.left >= 0 && r.bottom <= window.innerHeight && r.right <= window.innerWidth;
    Should Be True    ${in}
