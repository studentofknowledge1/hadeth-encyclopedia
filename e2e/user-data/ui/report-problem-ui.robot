*** Settings ***
Documentation       UI: «بلّغ عن مشكلة», at the end of the top bar on every page and in the settings: «نسخ البلاغ» copies
...                 the page the person is on and the trail of the last content calls as text for a report (GET
...                 /v1/trail): the version and build, the data's record, each call to make again, a search with its
...                 body. What was opened and searched is in it; nothing of the person's own: no route
...                 of user.db (a category and a scope made, the comments screen shown), not the settings. The
...                 clipboard's writer is recorded, not called: the desktop's clipboard is the user's.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Forget The User Data And Close
Test Tags           ui    settings


*** Variables ***
${HADITH}       5
${SECRET}       تصنيف-خاص-للاختبار


*** Test Cases ***
The Trail Copied Holds What Was Opened And Searched
    Show Fresh    /node/${HADITH}
    Wait For    viewer-content
    Show Fresh    /search/الصلاة
    Wait For    search-hit
    ${text}=    Copy The Trail
    ${status}=    Api Get    /v1/status
    ${build}=    Evaluate    ".".join(x for x in [$status["version"], $status["build"]] if x)
    ${first}=    Evaluate    $text.splitlines()[0]
    Should Be Equal    ${first}    talib-hadith ${build}
    Should Match Regexp    ${text}    (?m)^data: .+$
    Should Match Regexp    ${text}    (?m)^GET /v1/nodes/${HADITH}\\b
    Should Match Regexp    ${text}    (?m)^POST /v1/search \\{.*"text":"الصلاة"
    Text Should Be    settings-report-copy    نُسخ
    ${shown}=    Get Text    css:[data-robotframework-id="settings-report-text"]
    Should Be Equal    ${shown}    ${text}

Nothing Of The Person's Own Is In The Trail
    Make A Category And A Scope    ${SECRET}
    Show Fresh    /comments
    Wait For    comments-screen
    ${text}=    Copy The Trail
    Should Not Contain    ${text}    ${SECRET}
    Should Not Contain    ${text}    /v1/user/
    Should Not Contain    ${text}    /v1/settings
    Should Not Contain    ${text}    /v1/status
    Should Not Contain    ${text}    /v1/trail

The Button Is On Every Page At One Place And Covers Nothing
    [Documentation]    At 1280x820 and 1024x600, the side menu open and folded: the button is whole inside the top bar,
    ...    over the page, nothing over it, at the same place on every page.
    FOR    ${width}    ${height}    IN    1280    820    1024    600
        Set Window Size    ${width}    ${height}
        ${folded}=    One Place On Every Page
        Press    nav-toggle
        ${unfolded}=    Place Of The Button
        Should Be Equal    ${folded}    ${unfolded}
        Capture Page Screenshot    report-button-${width}.png
    END
    ${title}=    Get Element Attribute    css:[data-robotframework-id="top-report"]    title
    Should Be Equal    ${title}    بلّغ عن مشكلة في هذه الصفحة
    [Teardown]    Set Window Size    1280    820

The Report Names The Page The Person Is On
    [Documentation]    The hadith open in a tab beside another, on its service read; then the narrators: each report
    ...    names its own page.
    Show Fresh    /narrators
    Show    /node/${HADITH}
    Wait For    viewer-content
    ${name}=    Tab Name
    ${service}=    Service Read
    Press    top-report
    Text Should Contain    report-page    ${name}
    Capture Page Screenshot    report-dialog.png
    ${text}=    Copy The Report    report-copy
    Should Contain    ${text}    page: \#/node/${HADITH} «${name}», ${service}\n
    Should Match Regexp    ${text}    (?m)^GET /v1/nodes/${HADITH}\\b
    Close The Report
    Element Should Be Visible    css:[data-robotframework-id="viewer-content"]
    Show    /narrators
    Press    top-report
    ${text}=    Copy The Report    report-copy
    Should Contain    ${text}    page: \#/narrators «قائمة الرواة»
    [Teardown]    Close The Report

The Note Says What The Trail Holds
    Show Fresh    /settings
    ${note}=    Get Text    css:[data-robotframework-id="settings-report-note"]
    Should Contain    ${note}    آخر 100 طلب
    Should Contain    ${note}    ما بحثت عنه
    Should Contain    ${note}    ليس فيه شيء من بياناتك الخاصة


*** Keywords ***
Copy The Trail
    [Documentation]    In the settings, «نسخ البلاغ» of «بلّغ عن مشكلة»: the text it put in the (recorded) clipboard.
    Show Fresh    /settings
    ${text}=    Copy The Report    settings-report-copy
    RETURN    ${text}

Copy The Report
    [Documentation]    The button with the id pressed: the text it put in the (recorded) clipboard.
    [Arguments]    ${button: str}
    Execute Javascript
    ...    window.__copied = null;
    ...    Object.defineProperty(navigator, "clipboard", { configurable: true,
    ...    value: { writeText: (t) => { window.__copied = t; return Promise.resolve(); } } });
    Press    ${button}
    Wait Until Keyword Succeeds    5s    200 ms    Something Was Copied
    ${text}=    Execute Javascript    return window.__copied
    RETURN    ${text}

One Place On Every Page
    [Documentation]    The place of the button, the same on each of the app's screens.
    VAR    @{places}=    @{EMPTY}
    FOR    ${page}    IN    /books    /search    /narrators    /takhreej    /compare    /reference    /scholars
    ...    /statistics    /comments    /settings    /node/${HADITH}    /chains/${HADITH}
        Show    ${page}
        ${place}=    Place Of The Button
        Append To List    ${places}    ${place}
    END
    Should Be True    len(set($places)) == 1    the button moves: ${places}
    RETURN    ${places}[0]

Place Of The Button
    [Documentation]    Where «بلّغ عن مشكلة» is, once seen whole in the top bar, with nothing over it and clear of the page.
    ${place}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="top-report"]');
    ...    if (b === null) return "none";
    ...    const [r, bar, page] = [b, b.closest("header"), document.getElementById("tab-panel")].map((e) => e.getBoundingClientRect());
    ...    const seen = b.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2));
    ...    const whole = r.left >= 0 && r.left >= bar.left && r.right <= bar.right && r.top >= bar.top && r.bottom <= bar.bottom;
    ...    if (!seen || !whole || r.bottom > page.top || b.scrollWidth > b.clientWidth) return "covered or cut";
    ...    return [r.left, r.top, r.width, r.height].map(Math.round).join(",");
    Should Match Regexp    ${place}    ^\\d    the button is ${place}
    RETURN    ${place}

Tab Name
    [Documentation]    The name of the tab shown, as its title gives it.
    ${name}=    Execute Javascript
    ...    return document.querySelector('.tabbar [role="tab"][aria-selected="true"]').title.split("\\n")[0]
    RETURN    ${name}

Service Read
    [Documentation]    The service of the hadith shown, as its button names it.
    ${service}=    Execute Javascript
    ...    return document.querySelector('#tab-panel [role="tab"][aria-selected="true"]').firstChild.textContent.trim()
    RETURN    ${service}

Close The Report
    [Documentation]    Escape closes the dialog of the report.
    Press Keys    None    ESCAPE
    Wait For Absent    report-page

Something Was Copied
    [Documentation]    The page put a text in the clipboard.
    ${copied}=    Execute Javascript    return window.__copied !== null
    Should Be True    ${copied}

Make A Category And A Scope
    [Documentation]    A category and a scope of the given name, made through the app's own API, as its screens do.
    [Arguments]    ${name: str}
    ${result}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const base = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const make = (what, body) => fetch(base + what, { method: "POST",
    ...    headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) }).then((r) => r.status);
    ...    Promise.all([make("categories", { name: arguments[0] }), make("scopes", { name: arguments[0], book_kind: 1,
    ...    definition: JSON.stringify({ books: [1] }) })])
    ...    .then(done, (e) => done(String(e)));
    ...    ARGUMENTS    ${name}
    Should Be Equal As Strings    ${result}    [201, 201]    the category and the scope were not made

Forget The User Data And Close
    [Documentation]    The category and scope made are forgotten: the next suites of the run start from none.
    Clear The User Data
    Close The App
