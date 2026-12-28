*** Settings ***
Documentation       DDT: the row count of every table of content.db equals the expected count.
Resource            ../resources/content-db.resource
Library             DataDriver    file=${DDT_DIR}/content-db-row-counts.csv    encoding=utf-8    dialect=excel
Test Template       Table Has The Expected Rows
Test Tags           ddt


*** Test Cases ***
Rows Of Table
    ${table}    ${rows}


*** Keywords ***
Table Has The Expected Rows
    [Documentation]    The table of content.db has the given number of rows.
    [Arguments]    ${table}    ${rows}    # robocop: off=ANN02
    ${db: str}=    Content Db Path
    ${count: int}=    Row Count    ${db}    ${table}
    Should Be Equal As Integers    ${count}    ${rows}
