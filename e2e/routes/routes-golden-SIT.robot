*** Settings ***
Documentation       SIT: the /v1 routes the window reads answer as their golden files, through `talib-cli get` (the
...                 API's router in process). The routes, with their queries, are in routes-golden.csv;
...                 scripts/route_goldens.py writes the goldens from the current content.db (snapshots: a change of the
...                 data or of a route shows as their diff).
Resource            ../resources/module.resource
Library             DataDriver    file=${DDT_DIR}/routes-golden.csv    encoding=utf-8    dialect=excel
Test Template       Route Matches Golden
Test Tags           sit


*** Test Cases ***
Golden Route
    ${golden}    ${route}


*** Keywords ***
Route Matches Golden
    [Documentation]    The answer of a GET of the route equals the golden file.
    [Arguments]    ${golden}    ${route}    # robocop: off=ANN02
    ${answer: object}=    Api Get    ${route}
    ${same: bool}=    Answer Matches Golden    ${answer}    ${FILES_DIR}/${golden}
    Should Be True    ${same}    ${route} differs from ${golden} (scripts/route_goldens.py shows the diff)
