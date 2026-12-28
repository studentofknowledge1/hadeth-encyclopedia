*** Settings ***
Documentation       UI: the first start, as an installed copy runs it. The app is given only the packed data
...                 (TALIB_PACKED, the output of talib-cli pack) and an empty folder to build it in: it shows the
...                 Setup screen with its steps, builds, opens the built data and its search index. Run it apart, with
...                 TALIB_PACKED set (run-ui.sh then leaves TALIB_CONTENT_DB and TALIB_INDEX_DIR out):
...                 TALIB_PACKED=<packed dir> e2e/run-ui.sh first-start/ui/first-start-ui.robot. Not the whole
...                 folder: damaged-data-ui.robot leaves built data behind it. Without TALIB_PACKED it is skipped.
...
...                 The first-start build is timed and its time logged (``first-start build: N s``) at every run, so a
...                 slowdown shows in the log. The test fails only when it takes longer than \${FIRST_START_LIMIT}
...                 (5 minutes: a generous bound for development, not a budget of the app; the
...                 app itself never limits the build's time, as it may run on a slow or busy machine).
Resource            ../../resources/greeting.resource
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Start From The Packed Data
Suite Teardown      Close The App
Test Tags           ui    first-start    slow


*** Variables ***
${FIRST_START_LIMIT}    5 min


*** Test Cases ***
The Setup Screen Shows Its Steps
    Wait For    setup-screen
    FOR    ${step}    IN    content    indexes    search    check
        Wait For    setup-step-${step}
    END
    # nothing is open yet: the bar of the tabs stood in the middle of the page, under the card
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="tabs"]' }}

The Setup Screen Greets, The Name Of The App Under The Greeting
    [Documentation]    «السلام عليكم ورحمة الله», and «موسوعة طالب الحديث» on a line of its own; in the four themes.
    The Greeting Should Be Over The Name
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    greeting-setup-${theme}.png
    END

The Build Shows Its Progress
    Wait Until Keyword Succeeds    60s    500 ms    Page Should Contain Element    ${{ 'css:[data-robotframework-id="setup-progress"]' }}

The First-Start Build Ends Within The Limit
    [Documentation]    The build's time: from the app's start (the WebDriver session that launches it, in the suite's
    ...    setup) until the setup screen is gone and a screen of the built data is shown. Logged at every run; at most
    ...    \${FIRST_START_LIMIT}. The wait goes on to twice the limit, so a build over it is still measured.
    ${limit: float}=    Convert Time    ${FIRST_START_LIMIT}
    ${state: str}    ${seconds: float}=    Wait For The Build To End    ${{ 2 * $limit }}
    ${s: str}=    Evaluate    "%.1f" % $seconds
    ${max: str}=    Evaluate    "%g" % $limit
    VAR    ${took}=    ${{ {"building": "still building after ", "done": ""}.get($state, "failed after ") }}${s} s
    VAR    ${measure}=
    ...    first-start build: ${took} (the app's start to the first screen of the built data; limit ${max} s)
    Log    ${measure}
    Log To Console    ${measure}
    Set Test Message    ${measure}
    IF    $state == "building"
        Fail    the first-start build was not done after ${s} s, twice the limit of ${max} s (FIRST_START_LIMIT)
    END
    Should Not Start With    ${state}    error:    the first-start build failed after ${s} s: ${state}    values=False
    Should Be True
    ...    $seconds <= $limit
    ...    the first-start build took ${s} s, over the limit of ${max} s (FIRST_START_LIMIT)

The Built Data Opens The Books Screen
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="setup-screen"]' }}
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="setup-error"]' }}
    Use Latin Digits
    Show    /books
    ${books}=    Api Get    /v1/book-categories/2/books
    ${count: int}=    Get Length    ${books}
    Wait Until Keyword Succeeds    20s    300 ms    Number Should Be    books-count    ${count}

The Built Search Index Opens And Answers As talib-cli
    [Documentation]    As many texts as talib-cli finds in the index of this machine, misspellings forgiven in both.
    Show    /search
    Wait For Absent    search-unavailable
    ${expected: int}=    Total Of    exact    الصلاة
    Enter    search-text    الصلاة
    Press    search-run
    Wait Until Keyword Succeeds    60s    500 ms    Number Should Be    search-total    ${expected}
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="app-error"]' }}


*** Keywords ***
Start From The Packed Data
    [Documentation]    Skip without packed data; else start the app, which finds nothing built and builds it. The
    ...    build's clock starts here, as the app is started.
    ${packed: str}=    Get Environment Variable    TALIB_PACKED    ${EMPTY}
    Skip If    not $packed    TALIB_PACKED is not set: the first start needs packed data (talib-cli pack)
    ${started: float}=    Evaluate    time.monotonic()    modules=time
    # the clock starts with the app, in the suite's setup, and is read by a test: so the suite's scope
    VAR    ${BUILD_STARTED}=    ${started}    scope=SUITE    # robocop: off=VAR05
    Open The App

Wait For The Build To End
    [Documentation]    Look at the window every 250 ms, each look a short WebDriver command (none may take a minute),
    ...    until the build is done (``done``: no setup screen, a screen of the built data shown), has failed
    ...    (``error: <its words>``) or \${ceiling} seconds have gone since the app's start (``building``). Returns
    ...    the state and the seconds since the app's start.
    [Arguments]    ${ceiling: float}
    WHILE    True    limit=NONE
        ${state: str}=    Execute Javascript
        ...    const error = document.querySelector('[data-robotframework-id="setup-error"]');
        ...    if (error) return "error: " + error.innerText.trim();
        ...    if (document.querySelector('[data-robotframework-id="setup-screen"]')) return "building";
        ...    const screens = '[data-robotframework-id$="-screen"], [data-robotframework-id$="-page"]';
        ...    return [...document.querySelectorAll(screens)].some((e) => e.offsetParent !== null) ? "done" : "building";
        ${seconds: float}=    Evaluate    time.monotonic() - $BUILD_STARTED    modules=time
        IF    $state != "building" or $seconds > $ceiling    BREAK
        Sleep    250 ms
    END
    RETURN    ${state}    ${seconds}
