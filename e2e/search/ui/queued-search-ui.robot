*** Settings ***
Documentation       UI: a search asked while the search index is still opening waits and runs by itself once the index
...                 is ready. The app is started on a copy of the index without its prepared dictionary, which opens in
...                 seconds instead of 60 ms (SlowIndex.py), so the search is asked while the screen says the index is
...                 being made ready.
Library             ../../resources/libraries/SlowIndex.py
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Suite Teardown      Close And Clean Up
Test Tags           ui    search    not-windows


*** Variables ***
${WORK: str}        ${OUTPUT_DIR}/slow-index-start


*** Test Cases ***
A Search Asked While The Index Opens Runs When It Is Ready
    [Documentation]    The engine's total and the slow start are made ready first: the app is started last, so its
    ...    index is still opening when the search is asked.
    ${answer}=    Search    exact    الصلاة
    ${index}=    Index Path
    ${start}=    Slow Index Start    ${APP_BINARY}    ${index}    ${WORK}
    Open The App    ${start}
    Show    /search
    Wait For    search-unavailable
    Choose The Search    ready=${False}
    Enter    search-text    الصلاة
    Press    search-run
    ${shown}=    Execute Javascript
    ...    const has = (id) => document.querySelector('[data-robotframework-id="' + id + '"]') !== null;
    ...    return { waiting: has("search-unavailable"), total: has("search-total") };
    Should Be True    $shown["waiting"]    the index was ready before the search was asked: nothing was queued
    Should Not Be True    $shown["total"]    a total was shown before the index was ready
    Wait Until Keyword Succeeds    30s    300 ms    Number Should Be    search-total    ${answer}[count]
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="search-unavailable"]' }}
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="app-error"]' }}


*** Keywords ***
Close And Clean Up
    [Documentation]    Close the app and remove the linked index and the script.
    Close The App
    Remove Slow Index Start    ${WORK}
