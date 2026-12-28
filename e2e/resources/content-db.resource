*** Settings ***
Documentation       Keywords for the content.db suites: running talib-cli (check, pack, build).
Library             OperatingSystem
Library             Process
Library             libraries/ContentDb.py
Resource            ../variables/content-db.resource


*** Keywords ***
Run Talib
    [Documentation]    Run talib-cli with the given arguments and return the finished process result.
    [Arguments]    @{args: str}
    ${result: object}=    Run Process    ${TALIB_CLI}    @{args}    timeout=${CLI_TIMEOUT}    on_timeout=kill
    RETURN    ${result}

Empty Folder
    [Documentation]    Precondition: the folder exists and is empty.
    [Arguments]    ${folder: str}
    Remove Directory    ${folder}    recursive=${TRUE}
    Create Directory    ${folder}

Content Db Path
    [Documentation]    The content.db to examine (TALIB_CONTENT_DB or data/content.db); skips if none.
    VAR    ${default: str}=    ${DATA_DIR}/content.db
    ${path: str}=    Env Or    TALIB_CONTENT_DB    ${default}
    Skip If    not os.path.exists($path)    No content.db: put it in data/ (data/SOURCE.md) or set TALIB_CONTENT_DB.
    RETURN    ${path}
