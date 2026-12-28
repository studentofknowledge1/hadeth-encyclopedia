*** Settings ***
Documentation       UI: بحث نصي's options and scope kept from one start of the app to the next; a scope kept is said
...                 beside the hits' count, cleared by a click.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Forget The Options And Close
Test Tags           ui    search


*** Test Cases ***
The Options And The Scope Are Kept From One Start To The Next
    [Documentation]    «الجذر» and a scope of صحيح البخاري chosen, the app closed and started again: both are chosen,
    ...    and the search's count says the scope; its × searches all the books, to more hits.
    Choose The Root And A Scope, Then Start Again    مجال الاختبار
    Element Attribute Value Should Be    css:[data-robotframework-id="search-mode-root"]    aria-checked    true
    Wait Until Element Contains    css:[data-robotframework-id="search-books"]    مجال الاختبار    timeout=10s
    Enter    search-text    الصلاة
    Press    search-run
    Wait For    search-total
    Element Should Contain    css:[data-robotframework-id="search-books"]    مجال الاختبار
    ${in_scope}=    Number Of    search-total
    Capture Page Screenshot    search-scope-chip.png
    Press    search-books-clear
    Wait For Absent    search-books-clear
    Wait Until Keyword Succeeds    10s    200 ms    Total Should Be Over    ${in_scope}


*** Keywords ***
Choose The Root And A Scope, Then Start Again
    [Documentation]    A scope of صحيح البخاري made, «الجذر» and the scope chosen, the app closed and started again.
    [Arguments]    ${name: str}
    Add A Scope By The API    ${name}    1
    Show Fresh    /search
    Wait For Absent    search-unavailable
    Open The Search Options
    Press    search-mode-root
    Enter    search-text    السواك
    Press    search-run
    Search In    ${name}
    Close The App
    Open The App On    /search
    Wait For Absent    search-unavailable

Total Should Be Over
    [Documentation]    The hits' count is over the given number.
    [Arguments]    ${than: str}
    ${n}=    Number Of    search-total
    Should Be True    ${n} > ${than}
