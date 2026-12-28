*** Settings ***
Documentation       UI: the app without its content (a copy that came without it) greets the person and says what is
...                 missing. Run it apart, the database named being none:
...                 TALIB_CONTENT_DB=/none.db e2e/run-ui.sh first-start/ui/no-content-ui.robot. Else it is skipped.
Library             OperatingSystem
Resource            ../../resources/greeting.resource
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Start Without The Content
Suite Teardown      Close The App
Test Tags           ui    first-start


*** Test Cases ***
The App Without Its Content Greets, Its Name Under The Greeting
    Wait For    app-no-content
    The Greeting Should Be Over The Name
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    greeting-no-content-${theme}.png
    END


*** Keywords ***
Start Without The Content
    [Documentation]    Skip when there is a content.db; else start the app.
    ${db: str}=    Get Environment Variable    TALIB_CONTENT_DB    ${EMPTY}
    ${there: bool}=    Evaluate    $db == "" or __import__("os").path.exists($db)
    Skip If    ${there}    TALIB_CONTENT_DB is there, or not set: this is the app without its content
    Open The App
