*** Settings ***
Documentation       UI DDT: the tabs of a narrator have as many rows as talib-cli says (cases drawn once from the data,
...                 frozen).
Resource            ../../resources/ui.resource
Library             DataDriver    file=${DDT_DIR}/narrators-ui.csv    encoding=utf-8    dialect=excel
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Template       Narrator Panel Has The Expected Sizes
Test Tags           ui    narrators    ddt


*** Test Cases ***
Narrator Case
    ${id}    ${name}    ${teachers}    ${students}    ${books}    ${forms}    ${sayings}    ${biography}


*** Keywords ***
Narrator Panel Has The Expected Sizes
    [Documentation]    Name, teachers, students, books, forms, sayings and biographies of a narrator. The sayings are
    ...    the texts shown: a critic's same words quoted by several books are one text (4424 19 to
    ...    17, 51 25 to 23, 1611 50 to 49, 902 41 to 38; /v1/narrators/{id}/sayings/by-critic). The forms are one row per
    ...    form, its counts summed (4424 11 to 9, 51 14 to 11, 1611 19 to 12, 902 26 to 22, 3080 34 to
    ...    21, 3856 32 to 17; /v1/narrators/{id}/name-forms/summed).
    [Arguments]    ${id: str}    ${name: str}    ${teachers: str}    ${students: str}    ${books: str}    ${forms: str}
    ...    ${sayings: str}    ${biography: str}
    Show Fresh    /narrator/${id}
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    narrator-name    ${name}
    Press    narrator-tab-teachers
    Wait Until Keyword Succeeds    10s    300 ms    Paged List Should Hold    narrator-teachers    narrator-people-pager
    ...    ${teachers}
    Press    narrator-tab-students
    Wait Until Keyword Succeeds    10s    300 ms    Paged List Should Hold    narrator-students    narrator-people-pager
    ...    ${students}
    Press    narrator-tab-books
    Wait Until Keyword Succeeds    10s    300 ms    Items Inside Should Be    narrator-books    ${books}
    Press    narrator-tab-forms
    Wait Until Keyword Succeeds    10s    300 ms    Items Inside Should Be    narrator-forms    ${forms}
    Press    narrator-tab-sayings
    Wait Until Keyword Succeeds    20s    500 ms    Count Should Be    narrator-saying    ${sayings}
    Press    narrator-tab-biography
    Wait Until Keyword Succeeds    20s    500 ms    Count Should Be    narrator-biography    ${biography}
