*** Settings ***
Documentation       UI DDT: for each service of a hadith the panel shows as many texts, links or items as talib-cli
...                 gives (cases drawn once from the data, frozen).
Resource            ../../resources/ui.resource
Library             DataDriver    file=${DDT_DIR}/services-ui.csv    encoding=utf-8    dialect=excel
Suite Setup         Open The App On    /node/6983
Suite Teardown      Close The App
Test Template       Service Shows The Expected Entries
Test Tags           ui    services    ddt


*** Test Cases ***
Service Case
    ${hadith}    ${code}    ${kind}    ${count}


*** Keywords ***
Service Shows The Expected Entries
    [Documentation]    Open the hadith, choose the service, count what the panel lists.
    [Arguments]    ${hadith: str}    ${code: str}    ${kind: str}    ${count: str}
    Show Fresh    /node/${hadith}
    Press    services-${code}
    Wait For    services-content
    VAR    &{ids}    text=services-text    link=services-link    item=services-item    commentary=services-commentary
    Wait Until Keyword Succeeds    15s    300 ms    Count Should Be    ${ids}[${kind}]    ${count}
