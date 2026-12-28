*** Settings ***
Documentation       UI: the app on a user.db that a newer version wrote (a filled one of the tests, its version raised). It says
...                 in plain words that the data are safe and that the app is to be updated, no screen looks empty as if they were
...                 lost, and the file stays as it was.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On A Newer User Db
Suite Teardown      Leave An Empty User Db
# the file is put where the app looks for it before it starts, on this machine
Test Tags           ui    comments    not-windows


*** Variables ***
${FILLED: str}      ${CURDIR}/../../../crates/talib-api/tests/data/user-0.8.1.db
${NEWER: str}       ${99}


*** Test Cases ***
The Start Says It In Plain Words
    Text Should Contain    app-notice    كتبها إصدار أحدث من هذا البرنامج
    Text Should Contain    app-notice    حدّث البرنامج لتراها
    ${text}=    Text Of    app-notice
    Should Not Match Regexp    ${text}    [A-Za-z]    it holds a technical reason

The Comments Page Is Not Empty
    Text Should Contain    comments-newer    محفوظة لم ينقص منها شيء
    ${page}=    Text Of    comments-screen
    Should Not Contain    ${page}    لا تعليقات هنا بعد
    FOR    ${theme}    IN    light    dark    sepia
        Screenshot In Theme    ${theme}    newer-data-${theme}.png
    END

The Notice Closed Does Not Come Back On Every Page
    [Documentation]    A text, the search and the settings read the user's data too.
    Click Element    css:[data-robotframework-id="app-notice"] button
    Wait For Absent    app-notice
    Show    /node/10
    Wait For    viewer-content
    Show    /search
    Wait For    search-screen
    Show    /settings
    Wait For    settings-about
    Count Should Be    app-error    0

The File Is As It Was
    ${version}=    The Version Of The File
    Should Be Equal As Integers    ${version}    ${NEWER}


*** Keywords ***
Open The App On A Newer User Db
    [Documentation]    A copy of a filled file, its version raised, in place of the run's user.db, before the app starts.
    Remove Files    %{TALIB_USER_DB}    %{TALIB_USER_DB}-wal    %{TALIB_USER_DB}-shm
    Copy File    ${FILLED}    %{TALIB_USER_DB}
    In The File    PRAGMA user_version = ${NEWER}
    Open The App On    /comments
    Wait For    comments-screen

The Version Of The File
    [Documentation]    The version the file says it has.
    ${row}=    In The File    PRAGMA user_version
    RETURN    ${row}[0]

In The File
    [Documentation]    One statement on the run's user.db: its first row, if any.
    [Arguments]    ${sql: str}
    ${row}=    Evaluate    sqlite3.connect(os.environ["TALIB_USER_DB"], isolation_level=None).execute($sql).fetchone()
    ...    modules=sqlite3,os
    RETURN    ${row}

Leave An Empty User Db
    [Documentation]    For the suites after this one, which share the run's user.db.
    Close The App
    Remove Files    %{TALIB_USER_DB}    %{TALIB_USER_DB}-wal    %{TALIB_USER_DB}-shm
