*** Settings ***
Documentation       Performance through the real window: start to the first screen, a hadith's text and then its
...                 services painted, a search painted, and the memory of the app over a soak of scripted navigation. The limits
...                 are scaled by \${PERF_FACTOR} (3 for a slow machine). With 15 and 5 samples the nearest-rank p95 is
...                 the slowest sample: the checks say so. The soak (\${SOAK_MINUTES}, 30 by default) is tagged slow.
Resource            ../../resources/ui.resource
Library             ../../resources/libraries/Perf.py
Test Tags           performance    ui


*** Variables ***
${PERF_FACTOR: float}       1.0
${SOAK_MINUTES: float}      30.0
@{HADITH: str}              194    11931    20758    33950    47336
@{WORDS: str}               الصلاة    الله    رسول    قال    الجنة


*** Test Cases ***
Cold Start Reaches The First Screen
    [Documentation]    From asking tauri-driver for a session (which starts the app) to the books screen shown: at
    ...    most 2 s. It includes the WebDriver session, and the OS file cache is warm from earlier runs: a start, not a
    ...    cold boot.
    ${t0: float}=    Now Ms
    Open The App
    Wait For    books-screen
    ${t1: float}=    Now Ms
    ${elapsed: float}=    Evaluate    $t1 - $t0
    Log    cold start ${elapsed} ms
    Should Be True    $elapsed <= ${{ 2000 * $PERF_FACTOR }}    cold start ${elapsed} ms
    [Teardown]    Close The App

A Hadith Is Painted Quickly And Its Services Follow
    [Documentation]    Show a hadith until its text is painted, and until its services panel (the kinds, the first
    ...    service opened, no loading left) is painted too: of 15 openings, the slowest text at most 150 ms, the
    ...    slowest settled panel at most 300 ms. The text is read first; the services come after it.
    Open The App On    /settings
    ${text}    ${settled}=    Hadith Openings Ms    3
    ${text_slowest: float}=    Evaluate    max($text)
    ${text_median: float}=    Percentile    ${text}    0.5
    ${settled_slowest: float}=    Evaluate    max($settled)
    ${settled_median: float}=    Percentile    ${settled}    0.5
    Log    text painted: slowest ${text_slowest} ms, median ${text_median} ms: ${text}
    Log    services settled: slowest ${settled_slowest} ms, median ${settled_median} ms: ${settled}
    Run Keyword And Continue On Failure    Should Be True    ${text_slowest} <= ${{ 150 * $PERF_FACTOR }}
    ...    text: slowest ${text_slowest} ms
    Should Be True    ${settled_slowest} <= ${{ 300 * $PERF_FACTOR }}    services: slowest ${settled_slowest} ms
    [Teardown]    Close The App

A Search Is Painted Quickly
    [Documentation]    Run a one-word search until the total is shown: the slowest of 5 words at most 300 ms (the
    ...    search itself is held to 100 ms in search-performance.robot).
    Open The App On    /search
    Wait For Absent    search-unavailable
    VAR    @{times: float}=    @{EMPTY}
    FOR    ${word: str}    IN    @{WORDS}
        Enter    search-text    ${word}
        ${ms: float}=    Painted After Click    search-run    search-total
        Append To List    ${times}    ${ms}
        Show Fresh    /search
    END
    ${slowest: float}=    Evaluate    max($times)
    Log    search painted: slowest ${slowest} ms of ${times}
    Should Be True    ${slowest} <= ${{ 300 * $PERF_FACTOR }}    slowest ${slowest} ms
    [Teardown]    Close The App

A Narrator's Longest Lists Are Drawn Quickly
    [Documentation]    Show the teachers of the narrator with the most (1,494) and the students of the one with the most
    ...    (1,037), each from his first tab, until the list is painted: the slowest of 6 at most 300 ms. The whole list
    ...    drawn at once held the window 435 ms; it is read 50 rows a page.
    Open The App On    /settings
    VAR    @{times: float}=    @{EMPTY}
    FOR    ${_}    IN RANGE    3
        FOR    ${narrator: str}    ${list: str}    IN    13901    teachers    4677    students
            Show    /narrator/${narrator}
            Wait Until Keyword Succeeds    10s    50 ms    Tab Shows Its Count    narrator-tab-${list}
            ${ms: float}=    Painted After Click    narrator-tab-${list}    narrator-${list}
            Append To List    ${times}    ${ms}
            Show    /settings
        END
    END
    ${slowest: float}=    Evaluate    max($times)
    Log    narrator lists painted: slowest ${slowest} ms of ${times}
    Should Be True    ${slowest} <= ${{ 300 * $PERF_FACTOR }}    slowest ${slowest} ms
    [Teardown]    Close The App

Typing In The Narrators' Filter Is Painted Quickly
    [Documentation]    Type a name into the filter of the 30,087 narrators a letter at a time, each until the list is
    ...    painted: the slowest of its 15 keystrokes at most 50 ms. Once 78-154 ms; the rows out
    ...    of view are laid out when they come into view.
    Open The App On    /narrators
    Wait Until Keyword Succeeds    10s    50 ms    Count Is Shown    narrators-count
    ${times: list}=    Keystrokes Painted Ms    narrators-filter    عبد الله بن عمر
    ${slowest: float}=    Evaluate    max($times)
    Log    narrators' filter: slowest ${slowest} ms of ${times}
    Should Be True    ${slowest} <= ${{ 50 * $PERF_FACTOR }}    slowest ${slowest} ms
    [Teardown]    Close The App

Typing In A Long List's Filter Is Painted Quickly    # robocop: off=LEN04
    [Documentation]    A keystroke that replaces a whole page of a long
    ...    list (its first letter, the filter emptied) at most 75 ms until painted, one that narrows it at most 50 ms.
    ...    The terms of criticism and the 1,494 teachers of 13901, each word typed a letter at a time and then emptied,
    ...    3 times. With 300 rows a page the first letter took 45-56 ms and 34-64 ms, the filter emptied 18-59 ms; the
    ...    lists are read 50 rows a page now.
    VAR    @{replace: float}=    @{EMPTY}
    VAR    @{narrow: float}=    @{EMPTY}
    Open The App On    /scholars/terms
    Wait Until Keyword Succeeds    10s    50 ms    Element Should Be Visible    css:[data-robotframework-id="scholars-row"]
    FOR    ${_}    IN RANGE    3
        Type And Empty    scholars-filter    صدوق يهم    ${replace}    ${narrow}
    END
    Show    /narrator/13901
    Press    narrator-tab-teachers
    Wait Until Keyword Succeeds    10s    50 ms    Element Should Be Visible
    ...    css:[data-robotframework-id="narrator-teachers"] [data-robotframework-id="narrator-person"]
    FOR    ${_}    IN RANGE    3
        Type And Empty    narrator-people-filter    عبد الله    ${replace}    ${narrow}
    END
    Keystrokes Should Be Within    ${replace}    ${narrow}
    [Teardown]    Close The App

Memory Stays Flat Over A Soak    # robocop: off=LEN04
    [Documentation]    Scripted navigation for \${SOAK_MINUTES} minutes, the memory measured settled (after 15 s idle:
    ...    WebKit has collected its garbage) at minute 5 and at the end: PSS of all the app's processes at most
    ...    1200 MB, of the app process at most 400 MB; the page's elements no more at the end than at minute 5 (no
    ...    screen left behind); growth at most 0.15 MB a round. WebKit's web process keeps about 0.1 MB a round,
    ...    settled too (30 min: 721 -> 1044 MB, the app process flat at 361 MB): bounded here, so that a leak of ours on
    ...    top of it shows.
    [Tags]    slow
    Open The App On    /search
    Wait For Absent    search-unavailable
    ${start: float}=    Now Ms
    ${end: float}=      Evaluate    $start + ${SOAK_MINUTES} * 60000
    ${mark5: float}=    Evaluate    $start + min(5.0, ${SOAK_MINUTES} / 3) * 60000
    VAR    ${pss5: float}=    ${-1}
    VAR    ${dom5: int}=    ${-1}
    VAR    ${n5: int}=    ${0}
    VAR    ${n: int}=    ${0}
    WHILE    True    limit=NONE
        ${now: float}=    Now Ms
        IF    ${now} >= ${end}    BREAK
        Soak Round    ${n}
        ${n}=    Evaluate    $n + 1
        ${now}=    Now Ms
        IF    ${pss5} < 0 and ${now} >= ${mark5}
            ${pss5}    ${dom5}=    Settled Memory
            VAR    ${n5}=    ${n}
        END
    END
    Should Be True    ${pss5} >= 0    no sample after minute 5
    ${rounds: int}=    Evaluate    $n - $n5
    Soak Memory Is Within Limits    ${pss5}    ${dom5}    ${rounds}
    [Teardown]    Close The App


*** Keywords ***
Soak Round
    [Documentation]    One round of the soak: the round's hadith, a search for its word, the books, the narrators.
    [Arguments]    ${n: int}
    ${id}=    Evaluate    $HADITH[$n % len($HADITH)]
    ${word}=    Evaluate    $WORDS[$n % len($WORDS)]
    Show    /node/${id}
    Wait For    viewer-content
    Show Fresh    /search
    Enter    search-text    ${word}
    Press    search-run
    Wait Until Keyword Succeeds    10s    50 ms    Text Should Not Be Empty    search-total
    Show Fresh    /books
    Show Fresh    /narrators

Soak Memory Is Within Limits
    [Documentation]    The settled memory at the end against the limits, from the minute-5 sample (\${pss5} MB PSS,
    ...    \${dom5} elements) and the rounds run since.
    [Arguments]    ${pss5: float}    ${dom5: int}    ${rounds: int}
    ${final}    ${dom}=    Settled Memory
    ${app_only: float}=    App Only Pss Mb
    ${detail}=    App Memory Breakdown
    ${per_round: float}=    Evaluate    ($final - $pss5) / max(1, $rounds)
    Log    settled PSS at minute 5 ${pss5} MB (${dom5} elements), at the end ${final} MB (${dom} elements), ${rounds} rounds between, ${per_round} MB a round; the app alone ${app_only} MB; ${detail}
    Run Keyword And Continue On Failure    Should Be True    ${final} <= ${{ 1200 * $PERF_FACTOR }}
    ...    all processes ${final} MB PSS
    Run Keyword And Continue On Failure    Should Be True    ${app_only} <= ${{ 400 * $PERF_FACTOR }}
    ...    the app process alone ${app_only} MB PSS
    Run Keyword And Continue On Failure    Should Be True    ${dom} <= ${dom5}
    ...    ${dom} elements at the end, ${dom5} at minute 5
    Should Be True    ${per_round} <= 0.15    grew ${per_round} MB a round, ${pss5} to ${final} MB PSS

Settled Memory
    [Documentation]    After 15 s idle (WebKit collects its garbage): the PSS of all the app's processes in MB, and
    ...    the number of the page's elements.
    Sleep    15s
    ${pss: float}=    App Pss Mb
    ${dom: int}=    Execute Javascript    return document.getElementsByTagName("*").length;
    RETURN    ${pss}    ${dom}

Count Is Shown
    [Documentation]    The element shows a number: its list has arrived.
    [Arguments]    ${id: str}
    ${text: str}=    Text Of    ${id}
    Should Match Regexp    ${text}    [0-9]

Keystrokes Painted Ms
    [Documentation]    Type the text into the input a letter at a time (its value set and an input event sent, as a
    ...    keystroke does): the milliseconds of each until the browser has painted once after it.
    ...    With clear=True, the field emptied at once instead (one input event).
    [Arguments]    ${id: str}    ${text: str}    ${clear: bool}=${False}
    VAR    @{times: float}=    @{EMPTY}
    VAR    @{values: str}=    @{{ [""] if $clear else [$text[:i] for i in range(1, len($text) + 1)] }}
    FOR    ${value}    IN    @{values}
        ${ms: float}=    Execute Async Javascript
        ...    const done = arguments[arguments.length - 1];
        ...    const input = document.querySelector('[data-robotframework-id="${id}"]');
        ...    const t0 = performance.now();
        ...    input.value = arguments[0];
        ...    input.dispatchEvent(new Event("input", { bubbles: true }));
        ...    requestAnimationFrame(() => setTimeout(() => done(performance.now() - t0), 0));
        ...    ARGUMENTS    ${value}
        Append To List    ${times}    ${ms}
    END
    RETURN    ${times}

Keystrokes Should Be Within
    [Documentation]    The slowest keystroke that replaced a page at most 75 ms, the slowest that narrowed at most 50.
    [Arguments]    ${replace: list}    ${narrow: list}
    ${slowest_replace: float}=    Evaluate    max($replace)
    ${slowest_narrow: float}=    Evaluate    max($narrow)
    Log    a page replaced: slowest ${slowest_replace} ms of ${replace}; narrowed: slowest ${slowest_narrow} ms of ${narrow}
    Should Be True    ${slowest_replace} <= ${{ 75 * $PERF_FACTOR }}    a page replaced: slowest ${slowest_replace} ms
    Should Be True    ${slowest_narrow} <= ${{ 50 * $PERF_FACTOR }}    narrowed: slowest ${slowest_narrow} ms

Type And Empty
    [Documentation]    Type the text into the filter a letter at a time, then empty it: the first keystroke's and the
    ...    emptying's milliseconds go to the list of those that replace a page, the others' to those that narrow it.
    [Arguments]    ${id: str}    ${text: str}    ${replace: list}    ${narrow: list}
    ${times: list}=    Keystrokes Painted Ms    ${id}    ${text}
    Append To List    ${replace}    ${times}[0]
    Append To List    ${narrow}    @{times}[1:]
    ${emptied: list}=    Keystrokes Painted Ms    ${id}    ${EMPTY}    clear=${True}
    Append To List    ${replace}    ${emptied}[0]

Tab Shows Its Count
    [Documentation]    The tab shows the number of its list: the list has arrived.
    [Arguments]    ${id: str}
    ${shown: bool}=    Execute Javascript
    ...    return /[0-9]/.test(document.querySelector('[data-robotframework-id="${id}"]')?.innerText ?? "");
    Should Be True    ${shown}    no count on ${id}

Text Should Not Be Empty
    [Documentation]    The element with the id shows some text.
    [Arguments]    ${id: str}
    ${text: str}=    Text Of    ${id}
    Should Not Be Empty    ${text}

Hadith Openings Ms
    [Documentation]    Open every hadith of \${HADITH} the given number of times, each from the settings screen: the
    ...    milliseconds until its text is painted, and until its services settle, as two lists.
    [Arguments]    ${rounds: int}
    VAR    @{text: float}=    @{EMPTY}
    VAR    @{settled: float}=    @{EMPTY}
    FOR    ${_}    IN RANGE    ${rounds}
        FOR    ${id: str}    IN    @{HADITH}
            Show    /settings
            ${ms: list}=    Hadith Painted Ms    /node/${id}
            Append To List    ${text}    ${ms}[0]
            Append To List    ${settled}    ${ms}[1]
        END
    END
    RETURN    ${text}    ${settled}

Hadith Painted Ms
    [Documentation]    Milliseconds from setting the hash of a hadith until its text is painted, and until its
    ...    services panel lists the kinds with the first one open (or says there are none), nothing is loading, and
    ...    the browser has painted once: the two as a list.
    [Arguments]    ${hash: str}
    ${ms: list}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const q = (name) => document.querySelector('[data-robotframework-id="' + name + '"]');
    ...    const t0 = performance.now(); window.location.hash = "${hash}";
    ...    const text = () => q("viewer-content")?.innerText.trim();
    ...    const ready = () => text() && !q("services-loading")
    ...    && (q("services-kinds") && q("services-content") || q("services-empty"));
    ...    const t = {};
    ...    const mark = (k) => { t[k] = 0; requestAnimationFrame(() => setTimeout(() => {
    ...    t[k] = performance.now() - t0; if (t.text && t.settled) done([t.text, t.settled]); }, 0)); };
    ...    const check = () => { if (!("text" in t) && text()) mark("text");
    ...    if (!("settled" in t) && ready()) mark("settled"); if (!("settled" in t)) requestAnimationFrame(check); };
    ...    check();
    RETURN    ${ms}

Painted After Click
    [Documentation]    Milliseconds from clicking the element until the other element shows new text, painted once.
    [Arguments]    ${click_id: str}    ${id: str}
    ${ms: float}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const sel = '[data-robotframework-id="${id}"]';
    ...    const before = (document.querySelector(sel) || {}).innerText || "";
    ...    const t0 = performance.now();
    ...    document.querySelector('[data-robotframework-id="${click_id}"]').click();
    ...    const check = () => { const e = document.querySelector(sel);
    ...    if (e && e.innerText.trim() && e.innerText !== before) { requestAnimationFrame(() => setTimeout(() => done(performance.now() - t0), 0)); }
    ...    else { requestAnimationFrame(check); } };
    ...    check();
    RETURN    ${ms}
