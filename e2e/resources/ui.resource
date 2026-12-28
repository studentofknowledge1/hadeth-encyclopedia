*** Settings ***
Documentation       Keywords of the UI suites: the elements are found by their data-robotframework-id, the screens by
...                 their hash, and what a screen shows is compared with talib-cli on the same content.db.
Library             Collections
Library             OperatingSystem
Library             String
Resource            app.resource
Resource            module.resource


*** Keywords ***
Open The App On
    [Documentation]    Start the app and show the screen with the given hash (for example /books).
    [Arguments]    ${hash: str}
    Open The App
    Use Latin Digits
    Show    ${hash}

Use Latin Digits
    [Documentation]    The suites compare numbers with talib-cli, which writes digits 0-9: the app is told to show those
    ...    (its default is the Arabic ٠١٢٣, checked in settings-ui.robot: The Default Digits Are Arabic).
    Execute Javascript
    ...    localStorage.setItem("talib.test.digits", "latin"); window.talibOld = true; location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Latin Digits

Page Is Reloaded With Latin Digits
    [Documentation]    The page after the reload (`talibOld` marks the one that goes): its root is drawn and it reads
    ...    the Latin digits.
    ${ready: bool}=    Execute Javascript
    ...    return !window.talibOld && document.readyState === "complete"
    ...    && localStorage.getItem("talib.test.digits") === "latin"
    ...    && document.querySelector('[data-robotframework-id="app-shell-root"]') !== null
    Should Be True    ${ready}

Show
    [Documentation]    Go to a screen by its hash and wait until the router has drawn it: the address has changed (a
    ...    route may name its place again, as /book/N becomes the hash of its first text), two frames are painted,
    ...    and a screen (an element whose id ends in -screen or -page) is shown.
    [Arguments]    ${hash: str}
    ${old: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const old = location.hash;
    ...    window.location.hash = "${hash}";
    ...    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(() => done(old), 0)));
    Wait Until Keyword Succeeds    20s    100 ms    A Screen Is Shown After    ${old}    ${hash}

A Screen Is Shown After
    [Documentation]    The address is no longer the old one (unless the hash asked for was the old one) and a screen is
    ...    visible.
    [Arguments]    ${old: str}    ${hash: str}
    ${shown: bool}=    Execute Javascript
    ...    const same = (a, b) => decodeURIComponent(a) === decodeURIComponent(b);
    ...    if (!same("${old}", "#${hash}") && same(location.hash, "${old}")) return false;
    ...    const screens = '[data-robotframework-id$="-screen"], [data-robotframework-id$="-page"]';
    ...    return [...document.querySelectorAll(screens)].some((e) => e.offsetParent !== null);
    Should Be True    ${shown}    no screen shown for ${hash}

Show The Contents
    [Documentation]    The contents of the book beside the text shown («إظهار الفهرس»), if folded: they are for a text
    ...    reached from elsewhere, as by its hash.
    Wait For    viewer-content
    ${label: str}=    Get Element Attribute    css:[data-robotframework-id="viewer-toggle-tree"]    aria-label
    IF    $label == "إظهار الفهرس"
        Click Element    css:[data-robotframework-id="viewer-toggle-tree"]
    END
    Wait For    viewer-title

Clear The User Data
    [Documentation]    Delete every category (their comments go with them) and scope of user.db through the app's own
    ...    API (POST /v1/user/…/delete): user.db is shared by a whole run-ui.sh run, so a suite that counts comments
    ...    starts from nothing. One already gone (404) is no error.
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const json = (r) => {
    ...    if (r.ok || r.status === 404) return r.json();
    ...    throw new Error(r.url + ": " + r.status);
    ...    };
    ...    const remove = (what, id) => fetch(user + what + "/delete", {
    ...    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ id }),
    ...    }).then(json);
    ...    (async () => {
    ...    const data = await fetch(user + "export").then(json);
    ...    const top = data.categories.filter((c) => c.parent_id === null);
    ...    for (const c of top) await remove("categories", c.id);
    ...    for (const s of data.scopes) await remove("scopes", s.id);
    ...    })().then(() => done("ok"), (e) => done(String(e)));
    Should Be Equal    ${result}    ok

The User Data
    [Documentation]    What user.db holds (its categories, comments and scopes) as the app's API gives it: GET
    ...    /v1/user/export through the talib scheme, at the base the UI uses (talib://localhost/ on Linux).
    ${data: dict}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const api = window.__TAURI_INTERNALS__.convertFileSrc("", "talib");
    ...    fetch(api + "v1/user/export").then((r) => (r.ok ? r.json() : { error: r.status }))
    ...    .then(done, (e) => done({ error: String(e) }));
    Should Not Contain    ${data}    error    GET /v1/user/export failed: ${data}
    RETURN    ${data}

Show Fresh
    [Documentation]    Show a screen from scratch: leave it first, so that its state (filters, selections) is new.
    [Arguments]    ${hash: str}
    Show    /settings
    Show    ${hash}

Element
    [Documentation]    The css locator of an element tagged with the given id.
    [Arguments]    ${id: str}
    RETURN    css:[data-robotframework-id="${id}"]

Wait For
    [Documentation]    Wait until the element is visible.
    [Arguments]    ${id: str}
    Wait Until Element Is Visible    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}    timeout=20s

Wait For Absent
    [Documentation]    Wait until the element is gone.
    [Arguments]    ${id: str}
    Wait Until Page Does Not Contain Element    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}    timeout=20s

Press
    [Documentation]    Click the element with the given id; found again if the page drew it anew before the click.
    [Arguments]    ${id: str}
    TRY
        Press Once    ${id}
    EXCEPT    StaleElementReferenceException*    type=GLOB
        Press Once    ${id}
    END

Press Once
    [Documentation]    Bring the element with the given id into view and click it.
    [Arguments]    ${id: str}
    Wait For    ${id}
    Execute Javascript    document.querySelector('[data-robotframework-id="${id}"]').scrollIntoView({block: "center"});
    Click Element    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}

Bring Into View And Wait
    [Documentation]    The element in the middle of the page, and the scroll over: a list opened before the event of the
    ...    scroll that brought its button would be closed by it.
    [Arguments]    ${id: str}
    Wait For    ${id}
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    document.querySelector('[data-robotframework-id="${id}"]').scrollIntoView({block: "center"});
    ...    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done, 50)));

Choose Option
    [Documentation]    Open the list (OptionPicker.vue) with the id and pick the first option that contains the text.
    [Arguments]    ${id: str}    ${text: str}
    VAR    ${named: str}=    contains(translate(., "\u200c", ""), "${text}")
    VAR    ${option: str}=    //*[@data-robotframework-id="${id}-option"][${named}]
    Wait Until Page Contains Element    xpath:${option}    timeout=20s
    Bring Into View And Wait    ${id}
    Press    ${id}
    Wait For    ${id}-list
    Click Element    xpath:(${option})[1]
    Wait Until Element Is Not Visible    css:[data-robotframework-id="${id}-list"]    timeout=5s

Options Of
    [Documentation]    The options of the list with the id, as they are written.
    [Arguments]    ${id: str}
    ${texts: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${id}-option"]')]
    ...    .map((o) => o.textContent.replace(/\u200c/g, "").trim());
    RETURN    ${texts}

Check Books
    [Documentation]    Open the book picker with the given id, check the books whose titles are given, and close it.
    [Arguments]    ${id: str}    @{titles: str}
    Press    ${id}
    FOR    ${title: str}    IN    @{titles}
        VAR    ${book: str}=    xpath://*[@data-robotframework-id="${id}"]//label[contains(., "${title}")]
        Wait Until Element Is Visible    ${book}
        Click Element    ${book}
    END
    Press Keys    None    ESCAPE

Enter
    [Documentation]    Replace the text of the field with the given id.
    [Arguments]    ${id: str}    ${text: str}
    Wait For    ${id}
    Clear Element Text    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}
    Input Text    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}    ${text}

Text Of
    [Documentation]    The visible text of the element with the given id, as stored (app/ui/src/text.ts draws a joiner
    ...    after each word-final mark and leaves the data's direction marks out: both taken out here).
    [Arguments]    ${id: str}
    Wait For    ${id}
    ${text: str}=    Get Text    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}
    RETURN    ${{ __import__("re").sub("[\u200c\u200e\u200f]", "", $text) }}

Stored
    [Documentation]    A text of the data as the screen compares it: without the joiner and the direction marks.
    [Arguments]    ${text: str}
    RETURN    ${{ __import__("re").sub("[\u200c\u200e\u200f]", "", $text) }}

Page Should Contain Stored Text
    [Documentation]    The page shows the text of the data (both compared as stored: see Text Of).
    [Arguments]    ${text: str}
    ${shown: str}=    Execute Javascript    return document.body.innerText
    ${shown: str}=    Stored    ${shown}
    ${expected: str}=    Stored    ${text}
    Should Contain    ${shown}    ${expected}

Count Of
    [Documentation]    How many elements carry the given id.
    [Arguments]    ${id: str}
    ${n: int}=    Get Element Count    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}
    RETURN    ${n}

Count Should Be
    [Documentation]    As many elements carry the id as expected.
    [Arguments]    ${id: str}    ${expected: str}
    ${n: int}=    Count Of    ${id}
    Should Be Equal As Integers    ${n}    ${expected}    ${id}

Items Inside
    [Documentation]    How many list items (li) the element with the given id holds.
    [Arguments]    ${id: str}
    ${n: int}=    Execute Javascript
    ...    return document.querySelectorAll('[data-robotframework-id="${id}"] li').length
    RETURN    ${n}

Items Inside Should Be
    [Documentation]    The element with the id holds as many list items (li) as expected.
    [Arguments]    ${id: str}    ${expected: str}
    ${n: int}=    Items Inside    ${id}
    Should Be Equal As Integers    ${n}    ${expected}    ${id}

Paged List Should Hold
    [Documentation]    A list read a page at a time (ListPager.vue, 50 rows a page) holds the expected rows: all of
    ...    them when they fit in one page and no pager, else a full page and the pager under it counting them all.
    [Arguments]    ${id: str}    ${pager: str}    ${expected: int}
    Items Inside Should Be    ${id}    ${{ min($expected, 50) }}
    IF    ${expected} > 50
        VAR    ${status: str}=    css:[data-robotframework-id="${pager}"] [data-robotframework-id="pager-status"]
        Element Attribute Value Should Be    ${status}    data-total    ${expected}
    ELSE
        Page Should Not Contain Element    css:[data-robotframework-id="${pager}"]
    END

Bring To Rest
    [Documentation]    Scroll the element to the middle of the window, until it stands there for ten frames.
    [Arguments]    ${locator: str}
    ${element: object}=    Get WebElement    ${locator}
    Execute Async Javascript
    ...    const [el, done] = [arguments[0], arguments[arguments.length - 1]];
    ...    let [top, still] = [NaN, 0];
    ...    const look = () => {
    ...    el.scrollIntoView({ block: "center" });
    ...    const now = el.getBoundingClientRect().top;
    ...    still = now === top ? still + 1 : 0;
    ...    top = now;
    ...    if (still < 10) requestAnimationFrame(look); else done();
    ...    };
    ...    look();
    ...    ARGUMENTS    ${element}

Turn To Page
    [Documentation]    Click the page's number in the pager (a locator) unless it is the page shown, and see it
    ...    shown. The rows brought into view with the pager are laid out only then (content-visibility) and move it:
    ...    the click waits until it stands still, or it would land on a row.
    [Arguments]    ${pager: str}    ${page: int}
    ${at: str}=    Get Element Attribute    ${pager} [data-robotframework-id="pager-status"]    data-page
    IF    ${at} != ${page}
        Bring To Rest    ${pager} [data-robotframework-id="pager-page"][data-page="${page}"]
        Click Element    ${pager} [data-robotframework-id="pager-page"][data-page="${page}"]
    END
    Element Attribute Value Should Be    ${pager} [data-robotframework-id="pager-status"]    data-page    ${page}

Use Arabic Digits
    [Documentation]    The app's own default, the Arabic digits ٠١٢٣ (Use Latin Digits gives the suites' 0-9 back).
    Execute Javascript
    ...    localStorage.removeItem("talib.test.digits"); window.talibOld = true; location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Arabic Digits

Page Is Reloaded With Arabic Digits
    [Documentation]    The page after the reload: its root is drawn and the test's Latin digits are gone.
    ${ready: bool}=    Execute Javascript
    ...    return !window.talibOld && document.readyState === "complete"
    ...    && localStorage.getItem("talib.test.digits") === null
    ...    && document.querySelector('[data-robotframework-id="app-shell-root"]') !== null
    Should Be True    ${ready}

Text Should Be
    [Documentation]    The visible text of the element equals the expected text (both as stored).
    [Arguments]    ${id: str}    ${expected: str}
    ${text: str}=    Text Of    ${id}
    ${expected: str}=    Stored    ${expected}
    Should Be Equal As Strings    ${text}    ${expected}

Text Should Contain
    [Documentation]    The visible text of the element contains the expected text (both as stored).
    [Arguments]    ${id: str}    ${expected: str}
    ${text: str}=    Text Of    ${id}
    ${expected: str}=    Stored    ${expected}
    Should Contain    ${text}    ${expected}

Number Should Be
    [Documentation]    The number shown by the element (its data-value, free of digits of any language and of
    ...    separators) equals the expected one.
    [Arguments]    ${id: str}    ${expected: str}
    Wait For    ${id}
    ${value: str}=    Get Element Attribute    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}    data-value
    Should Be Equal As Strings    ${value}    ${expected}

Number Of
    [Documentation]    The number shown by the element (its data-value).
    [Arguments]    ${id: str}
    Wait For    ${id}
    ${value: str}=    Get Element Attribute    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}    data-value
    RETURN    ${value}

Id Should Be Disabled
    [Documentation]    The element with the id is disabled.
    [Arguments]    ${id: str}
    Wait For    ${id}
    Element Should Be Disabled    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}

Id Should Be Enabled
    [Documentation]    The element with the id is enabled.
    [Arguments]    ${id: str}
    Wait For    ${id}
    Element Should Be Enabled    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}

Value Of
    [Documentation]    The value of the input with the given id.
    [Arguments]    ${id: str}
    Wait For    ${id}
    ${v: str}=    Get Value    ${{ 'css:[data-robotframework-id="' + $id + '"]' }}
    RETURN    ${v}

Location Hash Should Be
    [Documentation]    The hash of the address equals the expected one.
    [Arguments]    ${expected: str}
    ${hash: str}=    Execute Javascript    return window.location.hash
    Should Be Equal As Strings    ${hash}    ${expected}

Interface At
    [Documentation]    The interface at the size given (percent), by Ctrl+0 and the keypad's Ctrl++ or Ctrl+- (the
    ...    screen stays).
    [Arguments]    ${percent: int}
    Press Keys    None    CTRL+0
    ${steps: int}=    Evaluate    ($percent - 100) // 10
    FOR    ${_}    IN RANGE    ${{ abs($steps) }}
        Press Keys    None    ${{ "CTRL+ADD" if $steps > 0 else "CTRL+SUBTRACT" }}
    END
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    ${{ 16 * ${percent} / 100 }}

Root Size Should Be
    [Documentation]    The root's font size, in px (16 at 100%).
    [Arguments]    ${px: float}
    ${now: float}=    Execute Javascript    return parseFloat(getComputedStyle(document.documentElement).fontSize)
    Should Be True    abs(${now} - ${px}) < 0.05    the root is ${now} px, not ${px}

Addresses Opened
    [Documentation]    The addresses given to the system's browser or mail program, a line each (run-ui.sh).
    ${any: bool}=    Run Keyword And Return Status    File Should Exist    %{TALIB_OPENED}
    IF    not ${any}    RETURN    ${EMPTY}
    ${opened: str}=    Get File    %{TALIB_OPENED}
    RETURN    ${opened}

Forget The Addresses
    [Documentation]    The next addresses given to the system are written down from none.
    Remove File    %{TALIB_OPENED}
