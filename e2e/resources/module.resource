*** Settings ***
Documentation       Keywords shared by the route suites (e2e/routes) and the UI suites: requests of the /v1 API through
...                 talib-cli on content.db and the check of a catalog view against the expected answer.
Library             OperatingSystem
Library             String
Library             libraries/TalibApi.py
Resource            content-db.resource


*** Keywords ***
Api Request
    [Documentation]    One request through `talib-cli get` on content.db (`talib-cli post` when a JSON body is given);
    ...    return the dictionary (rc, json, stdout, stderr), json the answer or the API's {error, message}.
    [Arguments]    ${route: str}    ${body: str}=${EMPTY}
    ${db: str}=    Content Db Path
    ${answer: dict}=    Api Request On    ${db}    ${route}    ${body}
    RETURN    ${answer}

Api Request On
    [Documentation]    As Api Request, on the given content.db.
    [Arguments]    ${db: str}    ${route: str}    ${body: str}=${EMPTY}
    ${answer: dict}=    Run Api    ${TALIB_CLI}    ${db}    ${route}    ${body}
    RETURN    ${answer}

Api Get
    [Documentation]    The answer of a GET of the route (its path and query), which must succeed.
    [Arguments]    ${route: str}
    ${answer: dict}=    Api Request    ${route}
    Should Be Equal As Integers    ${answer}[rc]    0    ${route}: ${answer}[stderr]
    RETURN    ${answer}[json]

View Equals The Expected
    [Documentation]    A catalog view of a module gives the expected number of rows and, where kept, first row;
    ...    where none is kept, the first row of today's snapshot (current_md5).
    [Arguments]    ${module}    ${view}    ${p1}    ${table}    ${count}    ${first_md5}    ${current_md5}    # robocop: off=ANN02,LEN07
    VAR    ${query: str}=    limit=1${{ f'&p1={$p1}' if $p1 else '' }}${{ f'&table={$table}' if $table else '' }}
    ${answer: dict}=    Api Get    /v1/views/${view}?${query}
    Should Be Equal As Integers    ${answer}[total]    ${count}    ${module} ${view}
    VAR    ${expected: str}=    ${{ $first_md5 or $current_md5 }}
    IF    $expected != ''
        ${got: str}=    Md5 Of Row    ${answer}[rows][0]
        Should Be Equal As Strings    ${got}    ${expected}    ${module} ${view}: first row
    END

Api Fails With
    [Documentation]    A request on the given content.db fails: exit status 1, the API's error code and a message.
    [Arguments]    ${db: str}    ${route: str}    ${code: str}
    ${answer: dict}=    Api Request On    ${db}    ${route}
    Should Be Equal As Integers    ${answer}[rc]    1    ${answer}[stdout]
    Should Be Equal As Strings    ${answer}[json][error]    ${code}    ${answer}[stderr]
    Should Not Be Empty    ${answer}[json][message]
    RETURN    ${answer}

Truncated Copy Of Content Db
    [Documentation]    A damaged copy: the first 100 kB of content.db in the output folder.
    ${db: str}=    Content Db Path
    VAR    ${copy: str}=    ${OUTPUT DIR}/truncated.db
    Copy Part Of File    ${db}    ${copy}    100000
    RETURN    ${copy}
