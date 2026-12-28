*** Settings ***
Documentation       DDT: the catalog views of every module give the expected row counts and, where one is kept,
...                 the expected first row (md5): `count` and `first_md5` are frozen.
...                 Where no first row is kept, `current_md5` (scripts/route_goldens.py) pins today's
...                 first row.
Resource            ../resources/module.resource
Library             DataDriver    file=${DDT_DIR}/catalog-views.csv    encoding=utf-8    dialect=excel
Test Template       View Gives The Expected Answer
Test Tags           ddt


*** Test Cases ***
View Case
    ${module}    ${view}    ${p1}    ${table}    ${count}    ${first_md5}    ${current_md5}


*** Keywords ***
View Gives The Expected Answer
    [Documentation]    DataDriver takes the template from the suite itself: see View Equals The Expected.
    [Arguments]    ${module}    ${view}    ${p1}    ${table}    ${count}    ${first_md5}    ${current_md5}    # robocop: off=ANN02,LEN07
    View Equals The Expected    ${module}    ${view}    ${p1}    ${table}    ${count}    ${first_md5}    ${current_md5}
