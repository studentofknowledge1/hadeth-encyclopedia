*** Settings ***
Documentation       UI DDT: words in the four modes give the engine's hit count (a sample of the 800 cases).
Resource            ../../resources/search-ui.resource
Library             DataDriver    file=${DDT_DIR}/search-ui.csv    encoding=utf-8    dialect=excel
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Template       Search Gives The Engine Total
Test Tags           ui    search    ddt


*** Test Cases ***
Search Case
    ${word}    ${mode}    ${count}


*** Keywords ***
Search Gives The Engine Total
    [Documentation]    Search Gives The Engine Total.
    [Arguments]    ${word: str}    ${mode: str}    ${count: str}
    Show Fresh    /search
    Choose The Search    mode=${mode}
    Enter    search-text    ${word}
    Press    search-run
    Wait Until Keyword Succeeds    60s    500 ms    Number Should Be    search-total    ${count}
