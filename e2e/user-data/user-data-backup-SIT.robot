*** Settings ***
Documentation       SIT: the backup of the user's data through talib-cli: one of an earlier version (without what the
...                 window adds, with the log of that version's imports) restored and exported again, into another
...                 user.db too; the copy kept in the folder of user.db; a file that is no backup changes nothing.
Resource            ../resources/module.resource
Library             OperatingSystem
Suite Setup         An Empty Folder For User Db
Test Tags           sit


*** Variables ***
${FOLDER: str}      ${OUTPUT DIR}/user-data
${USER_DB: str}     ${OUTPUT DIR}/user-data/user.db
${OLDER: str}       ${FILES_DIR}/user-data/export.json


*** Test Cases ***
An Older Backup Restores Whole
    [Documentation]    6 categories, 4 comments and 2 scopes of version 0.8.2: the export is the same again.
    ${answer: dict}=    User Request    ${TALIB_CLI}    ${USER_DB}    /v1/user/restore    @${OLDER}
    Should Be Equal As Integers    ${answer}[rc]    0    ${answer}[stderr]
    ${export: dict}=    Export User Data    ${TALIB_CLI}    ${USER_DB}
    ${same: bool}=    Export Equals File    ${export}[json]    ${OLDER}
    Should Be True    ${same}

The Export Restores Into Another User Db
    [Documentation]    The backup, kept in a file, posted to the restore route of an empty user.db (`@<file>`, the
    ...    body read from the file): its export is the same backup.
    ${backup: dict}=    Export User Data    ${TALIB_CLI}    ${USER_DB}
    Create File    ${FOLDER}/backup.json    ${backup}[stdout]
    VAR    ${other: str}=    ${FOLDER}/restored.db
    ${answer: dict}=    User Request    ${TALIB_CLI}    ${other}    /v1/user/restore    @${FOLDER}/backup.json
    Should Be Equal As Integers    ${answer}[rc]    0    ${answer}[stderr]
    ${export: dict}=    Export User Data    ${TALIB_CLI}    ${other}
    Should Be Equal    ${export}[json]    ${backup}[json]

A Backup Is Kept Beside User Db
    [Documentation]    The route the window calls before a restore: a file of the folder `backups`, which restores.
    ${answer: dict}=    User Request    ${TALIB_CLI}    ${USER_DB}    /v1/user/keep    @${OLDER}
    Should Be Equal As Integers    ${answer}[rc]    0    ${answer}[stderr]
    Should Start With    ${answer}[json][path]    ${FOLDER}/backups/before-restore-
    ${again: dict}=    User Request    ${TALIB_CLI}    ${USER_DB}    /v1/user/restore    @${answer}[json][path]
    Should Be Equal As Integers    ${again}[rc]    0    ${again}[stderr]

A File That Is No Backup Changes Nothing
    [Documentation]    Cut short, of another program, or with a comment in a category it does not have: exit status 1,
    ...    and what user.db holds stays.
    [Template]    Refused Backup Changes Nothing
    {"categories": [{"id": 1,    bad_request
    {"name": "x"}    bad_request
    {"categories": [], "comments": [{"id": 1, "category_id": 9, "node_id": 5, "label": "", "body": "x"}], "scopes": []}
    ...    conflict


*** Keywords ***
An Empty Folder For User Db
    [Documentation]    A folder without the databases of an earlier run.
    Remove Directory    ${FOLDER}    recursive=True
    Create Directory    ${FOLDER}

Refused Backup Changes Nothing
    [Documentation]    The text posted to the restore route is refused with the code, and the export is as before.
    [Arguments]    ${text: str}    ${code: str}
    ${before: dict}=    Export User Data    ${TALIB_CLI}    ${USER_DB}
    Create File    ${FOLDER}/refused.json    ${text}
    ${answer: dict}=    User Request    ${TALIB_CLI}    ${USER_DB}    /v1/user/restore    @${FOLDER}/refused.json
    Should Be Equal As Integers    ${answer}[rc]    1
    Should Contain    ${answer}[stderr]    ${code}
    ${after: dict}=    Export User Data    ${TALIB_CLI}    ${USER_DB}
    Should Be Equal    ${after}[json]    ${before}[json]
