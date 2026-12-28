*** Settings ***
Documentation       UI: built data damaged after its build. The data is built into the app's
...                 empty data folder by talib-cli build (what the first start does), bytes in the middle of its
...                 content.db are overwritten (a disk error, the size kept), and the app is started: its check at start
...                 finds the damage, says so and builds the data again with the first-start screen, without a restart;
...                 then the screens come back and the settings say «البيانات مطابقة للمصدر» with the upstream sha256
...                 and the time of the check. A normal start then checks the data in the background and says the same.
...                 A header damaged while the app runs is found by the next read, and built again too. Run it apart,
...                 as first-start-ui.robot, with TALIB_PACKED set (run-ui.sh then gives the app an empty data folder):
...                 TALIB_PACKED=<packed dir> e2e/run-ui.sh first-start/ui/damaged-data-ui.robot. Without TALIB_PACKED
...                 it is skipped.
Library             ../../resources/libraries/DamagedFile.py
Resource            ../../resources/content-db.resource
Resource            ../../resources/ui.resource
Suite Setup         Start On Damaged Built Data
Suite Teardown      Close The App
Test Tags           ui    first-start    slow


*** Variables ***
${REBUILD_LIMIT}    5 min
${DAMAGED}          البيانات تالفة، جارٍ إعادة تجهيزها
${MATCHES}          البيانات مطابقة للمصدر
${OPEN_WITH_INDEX}  مفتوحة مع الفهرس


*** Test Cases ***
Damage Found At Start Is Said And Built Again
    [Documentation]    The check at start finds the overwritten bytes: the setup screen with the notice and its
    ...    progress, then the screens of the built data, with no error.
    Wait For    setup-damaged
    Text Should Be    setup-damaged    ${DAMAGED}
    Wait Until Keyword Succeeds    60s    300 ms    Page Should Contain Element    ${{ 'css:[data-robotframework-id="setup-progress"]' }}
    Wait For The Rebuild To End
    Use Latin Digits
    Show    /books
    Wait Until Keyword Succeeds    20s    300 ms    Books Are Shown

The Settings Say The Rebuilt Data Matches Its Source
    Settings Say The Data Matches Its Source

A Normal Start Checks The Data And Says It Matches
    [Documentation]    The app started again on the data it rebuilt: it opens at once (no setup screen) and its check
    ...    in the background says the data matches.
    Close The App
    Open The App
    Use Latin Digits
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="setup-screen"]' }}
    Settings Say The Data Matches Its Source

A Damaged Read While Running Is Built Again
    [Documentation]    The header of content.db overwritten while the app runs (its check over): the next read of
    ...    the content fails as SQLite's «file is not a database», and the data is built again at once, the same way.
    Overwrite Header Of File    ${CONTENT_DIR}/content.db
    Show    /settings
    Execute Javascript    location.hash = "#/books"
    Wait For    setup-damaged
    Text Should Be    setup-damaged    ${DAMAGED}
    Wait For The Rebuild To End
    Show    /books
    Wait Until Keyword Succeeds    20s    300 ms    Books Are Shown
    Settings Say The Data Matches Its Source


*** Keywords ***
Start On Damaged Built Data
    [Documentation]    Skip without packed data; else build it into the app's data folder (TALIB_CONTENT_DIR, set by
    ...    run-ui.sh), overwrite 4 KiB in the middle of its content.db, and start the app.
    ${from: str}=    Get Environment Variable    TALIB_PACKED    ${EMPTY}
    Skip If    not $from    TALIB_PACKED is not set: the built data comes from packed data (talib-cli pack)
    ${dir: str}=    Get Environment Variable    TALIB_CONTENT_DIR
    VAR    ${CONTENT_DIR}=    ${dir}    scope=SUITE    # robocop: off=VAR05
    VAR    ${PACKED}=    ${from}    scope=SUITE    # robocop: off=VAR05
    ${result: object}=    Run Talib    build    --packed    ${from}    --out    ${dir}
    Should Be Equal As Integers    ${result.rc}    0    ${result.stdout}${result.stderr}
    ${at: int}=    Overwrite Middle Of File    ${dir}/content.db
    Log    4096 bytes of content.db overwritten at ${at}
    Open The App

Wait For The Rebuild To End
    [Documentation]    The setup screen is gone (at most \${REBUILD_LIMIT}), with no error on it.
    Wait Until Page Does Not Contain Element    ${{ 'css:[data-robotframework-id="setup-screen"]' }}
    ...    timeout=${REBUILD_LIMIT}    error=the rebuild did not end, or failed
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="setup-error"]' }}

Settings Say The Data Matches Its Source
    [Documentation]    The settings' line: «البيانات مطابقة للمصدر», the sha256 of the upstream content.db as the
    ...    manifest records it, and the date and time of the check (Latin digits under the test hook); the data is
    ...    open with its search index (opened again after a rebuild).
    Show    /settings
    Wait Until Keyword Succeeds    30s    300 ms    Text Should Be    settings-status    ${OPEN_WITH_INDEX}
    Wait Until Keyword Succeeds    30s    300 ms    Element Attribute Value Should Be
    ...    ${{ 'css:[data-robotframework-id="settings-integrity"]' }}    data-state    ok
    Text Should Be    settings-integrity    ${MATCHES}
    ${manifest: dict}=    Read Json    ${PACKED}/manifest.json
    Text Should Be    settings-integrity-sha256    ${manifest}[content][source_sha256]
    ${checked: str}=    Text Of    settings-integrity-checked
    Should Match Regexp    ${checked}    ^آخر تحقق: \\d{4}/\\d\\d/\\d\\d \\d\\d:\\d\\d$

Books Are Shown
    [Documentation]    The books screen shows a number of books above zero.
    ${n: str}=    Number Of    books-count
    Should Be True    int($n) > 0    books-count: ${n}
