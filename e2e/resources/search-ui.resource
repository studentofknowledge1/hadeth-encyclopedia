*** Settings ***
Documentation       Keywords of the UI suites that search: the options of بحث نصي are kept from one suite of a run
...                 to the next, so a suite that is not about the default chooses its own.
Resource            ui.resource


*** Keywords ***
Choose The Search
    [Documentation]    The options of the search screen shown: how words match and combine, the spelling tolerance. The
    ...    notice that the index is still opening stands over the form, which moves up under a click as it goes: it is
    ...    waited for, but by the suite about it (`ready` off).
    [Arguments]    ${mode: str}=exact    ${combine: str}=any    ${misspell: bool}=${False}    ${ready: bool}=${True}
    Open The Search Options
    IF    ${ready}    Wait For Absent    search-unavailable
    Wait For The Fonts
    Click Element    css:[data-robotframework-id="search-mode-${mode}"]
    # the choice just made is drawn in its bold face, loaded at its first use
    Wait For The Fonts
    Click Element    css:[data-robotframework-id="search-combine-${combine}"]
    Wait For The Fonts
    ${on: bool}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-misspell"]').checked;
    IF    ${on} != ${misspell}    Click Element    css:[data-robotframework-id="search-misspell"]
    The Search Should Have    ${mode}    ${combine}    ${misspell}

Open The Search Options
    [Documentation]    «خيارات» of the search screen shown, opened if closed: it stands as it was left in the run.
    Wait For    search-options-toggle
    Wait For The Fonts
    ${open: int}=    Count Of    search-options
    IF    not ${open}    Press    search-options-toggle
    Wait For    search-combine

Close The Search Options
    [Documentation]    «خيارات» closed, if open.
    ${open: int}=    Count Of    search-options
    IF    ${open}    Press    search-options-toggle
    Wait For Absent    search-options

Search Also
    [Documentation]    Another phrase the results must have, typed in its field, and Enter: a chip, and a search.
    [Arguments]    ${text: str}
    Open The Search Options
    Enter    search-also    ${text}
    Press Keys    css:[data-robotframework-id="search-also"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="search-criteria"]    وفيه: ${text}    timeout=10s

Pick By The Mouse And See No Card
    [Documentation]    The option of a list under a field of «خيارات» (its ids' start, and which one) is clicked: the
    ...    hit then under the pointer at rest opens no card, until the pointer moves.
    [Arguments]    ${ids: str}    ${n: int}
    VAR    ${option: str}=    xpath:(//*[@data-robotframework-id="${ids}-option"])[${n}]
    Wait Until Element Is Visible    ${option}    timeout=20s
    Click Element    ${option}
    Wait For    ${ids}
    Wait For Absent    ${ids}-options
    The Pointer Should Rest On A Hit Without Its Card
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    css:[data-robotframework-id="search-hit"]
    Wait For    reference-card

The Pointer Should Rest On A Hit Without Its Card
    [Documentation]    The pointer, not moved, is on a hit, and no card opens (it would after 350 ms).
    VAR    ${under: str}=    css:[data-robotframework-id="search-hit"]:hover
    Wait Until Page Contains Element    ${under}    timeout=10s
    Sleep    1.5s    a card has the time to open    # robocop: off=KW01
    Page Should Contain Element    ${under}    the pointer is on no hit
    Count Should Be    reference-card    0

Search In
    [Documentation]    Where to search, picked by its name in the list the button by the count opens: a scope or a book.
    ...    The button says it: `label`, or the name.
    [Arguments]    ${name: str}    ${label: str}=${name}
    Press    search-books
    Wait For    search-books-find
    Enter    search-books-find    ${name}
    Press Keys    css:[data-robotframework-id="search-books-find"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    ${label}    timeout=10s

The Search Should Have
    [Documentation]    The options chosen are those of the search screen shown: no click fell beside its button.
    [Arguments]    ${mode: str}    ${combine: str}    ${misspell: bool}
    Element Attribute Value Should Be    css:[data-robotframework-id="search-mode-${mode}"]    aria-checked    true
    Element Attribute Value Should Be    css:[data-robotframework-id="search-combine-${combine}"]    aria-checked
    ...    true
    ${on: bool}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-misspell"]').checked;
    Should Be Equal    ${on}    ${misspell}    the spelling's switch did not take the click

Wait For The Fonts
    [Documentation]    The first text drawn in a font not loaded yet is drawn again once it is, and the buttons take
    ...    other widths: a click aimed before that fell beside its button (3 starts of 10, right after a start).
    ${stood: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const by = (id) => document.querySelector('[data-robotframework-id="' + id + '"]');
    ...    const last = by("search-misspell") ?? by("search-options-toggle");
    ...    const at = () => last.getBoundingClientRect().x;
    ...    const next = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    ...    (async () => {
    ...    for (let same = 0, was = at(), n = 0; same < 5 && n < 200; n++) {
    ...    await document.fonts.ready;
    ...    await next();
    ...    same = at() === was ? same + 1 : 0;
    ...    was = at();
    ...    }
    ...    done("ready");
    ...    })();
    Should Be Equal    ${stood}    ready

Text Should Not Be
    [Documentation]    The element's text is no longer the one given.
    [Arguments]    ${id: str}    ${other: str}
    ${now: str}=    Text Of    ${id}
    Should Not Be Equal    ${now}    ${other}

Element Value
    [Documentation]    The number an element holds, whatever the digits it is drawn in.
    [Arguments]    ${id: str}
    ${value: str}=    Get Element Attribute    css:[data-robotframework-id="${id}"]    data-value
    RETURN    ${value}

Forget The Options And Close
    [Documentation]    The options kept and the scope made are forgotten: the next suites of the run start from none.
    Execute Javascript    localStorage.removeItem("talib.searchOptions")
    Clear The User Data
    Close The App

Add A Scope By The API
    [Documentation]    A scope of the books with the given ids, made through the app's own API: its id.
    [Arguments]    ${name: str}    @{books: int}
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const definition = JSON.stringify({ books: arguments[1] });
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/scopes";
    ...    fetch(user, { method: "POST", headers: { "Content-Type": "application/json" },
    ...    body: JSON.stringify({ name: arguments[0], book_kind: 1, definition }) })
    ...    .then(async (r) => done(r.ok ? String((await r.json()).id) : "status " + r.status), (e) => done(String(e)));
    ...    ARGUMENTS    ${name}    ${books}
    Should Match Regexp    ${result}    ^\\d+$
    RETURN    ${{ int($result) }}
