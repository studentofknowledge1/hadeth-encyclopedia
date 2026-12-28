*** Settings ***
Documentation       Errors of the /v1 API through `talib-cli get`: an unknown id of each kind, a malformed id, an
...                 unknown route, a missing or damaged content.db. A failure is exit status 1 and the API's
...                 {error, message} on stderr.
Resource            ../resources/module.resource
Test Tags           errors


*** Test Cases ***
Unknown Id Gives A 404 Or An Empty List
    [Documentation]    An id that does not exist: a record is a 404 not_found, a list is empty.
    [Template]    Unknown Id Answers
    /v1/books/999999999    not_found
    /v1/nodes/999999999    not_found
    /v1/narrators/999999999    not_found
    /v1/hadith/999999999/takhreej-groups    []
    /v1/trees/subject/children?parent=999999999    []

Malformed Id Is A Bad Request
    [Documentation]    An id that is not an integer is a 400 bad_request that names it.
    ${db: str}=    Content Db Path
    ${answer: dict}=    Api Fails With    ${db}    /v1/books/x    bad_request
    Should Contain    ${answer}[json][message]    id

Unknown Route Is Reported
    [Documentation]    A route that does not exist is a 404 not_found that names it.
    ${db: str}=    Content Db Path
    ${answer: dict}=    Api Fails With    ${db}    /v1/no-such-route    not_found
    Should Contain    ${answer}[json][message]    /v1/no-such-route

Missing Content Db Is Reported
    [Documentation]    A content.db that does not exist: no content (503 no_content), and why on stderr.
    ${answer: dict}=    Api Fails With    ${OUTPUT DIR}/no-such-file.db    /v1/books/1    no_content
    Should Contain    ${answer}[stderr]    cannot read

Damaged Content Db Is Reported
    [Documentation]    A truncated content.db: no content (503 no_content) and why on stderr, not a crash.
    ${copy: str}=    Truncated Copy Of Content Db
    ${answer: dict}=    Api Fails With    ${copy}    /v1/books/1    no_content
    Should Contain    ${answer}[stderr]    malformed


*** Keywords ***
Unknown Id Answers
    [Documentation]    The route answers the expected list, or fails with the expected error code.
    [Arguments]    ${route: str}    ${expected: str}
    ${answer: dict}=    Api Request    ${route}
    IF    $expected.startswith('[')
        Should Be Equal As Integers    ${answer}[rc]    0    ${answer}[stderr]
        Should Be Equal As Strings    ${answer}[stdout]    ${expected}\n
    ELSE
        Should Be Equal As Integers    ${answer}[rc]    1    ${answer}[stdout]
        Should Be Equal As Strings    ${answer}[json][error]    ${expected}
    END
