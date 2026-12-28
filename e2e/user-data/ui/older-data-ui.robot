*** Settings ***
Documentation       UI: the app on a user.db that version 0.8.1 wrote (crates/talib-api/tests/data, invented data): all of
...                 it is there and usable, nothing is asked or warned of, and each comment now keeps what tells its text.
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On An Older User Db
Suite Teardown      Leave An Empty User Db
# the file is put where the app looks for it before it starts, on this machine
Test Tags           ui    comments    not-windows


*** Variables ***
${OLDER: str}       ${CURDIR}/../../../crates/talib-api/tests/data/user-0.8.1.db


*** Test Cases ***
Nothing Is Said At The Start
    Count Should Be    app-error    0

The Categories Are There One Inside Another
    Press    comments-tab-comments
    Wait For    comments-category-3
    Text Should Contain    comments-categories    فوائد الصلاة
    Text Should Contain    comments-categories    للمراجعة
    Capture Page Screenshot    older-data.png

The Comments Are There
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-screen    وسطر ثان
    Show    /node/10
    Wait For    viewer-notes
    Text Should Contain    viewer-notes    تعليق أول

The Scope Is There
    Show Fresh    /comments
    Press    comments-tab-scopes
    Wait For    comments-scope-1
    Text Should Contain    comments-scopes    الصحيحان

The Comments Keep What Tells Their Text
    [Documentation]    The book, the number and the first words, without vowel signs; none for a text that is not in the
    ...    books, whose comment stays.
    ${data}=    The User Data
    ${texts}=    Evaluate    [c["text"] for c in $data["comments"]]
    Should Be Equal    ${texts}[2]    ${None}
    FOR    ${text}    IN    @{texts}[:2]
        Should Be Equal    ${text}[book_title]    صحيح البخاري
        Should Match Regexp    ${text}[number]    ^\\d+$
        Should Match Regexp    ${text}[start]    ^حدثنا [ء-ي ]{60,94}$
    END

An Older Comment Can Be Changed
    Show Fresh    /comments
    Press    comments-category-2
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    comments-comment    1
    Press    comments-edit
    Enter    comments-body    تعليق غيّرته النسخة الجديدة
    Press    comments-save
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-screen    غيّرته النسخة الجديدة


*** Keywords ***
Open The App On An Older User Db
    [Documentation]    The file of the older version in place of the run's user.db, before the app starts.
    Remove Files    %{TALIB_USER_DB}    %{TALIB_USER_DB}-wal    %{TALIB_USER_DB}-shm
    Copy File    ${OLDER}    %{TALIB_USER_DB}
    Open The App On    /comments
    Wait For    comments-screen

Leave An Empty User Db
    [Documentation]    For the suites after this one, which share the run's user.db.
    Clear The User Data
    Close The App
