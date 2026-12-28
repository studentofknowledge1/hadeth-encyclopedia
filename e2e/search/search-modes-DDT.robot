*** Settings ***
Documentation       DDT: 200 words in the 4 search modes give the engine's hit count and first rows (800 cases).
Resource            ../resources/search.resource
Library             DataDriver    file=${DDT_DIR}/search-modes.csv    encoding=utf-8    dialect=excel
Test Template       Search Gives The Engine Answer
Test Tags           ddt    slow


*** Test Cases ***
Search Word
    ${word}    ${mode}    ${count}    ${first}


*** Keywords ***
Search Gives The Engine Answer
    [Documentation]    The count and the first rows of the search equal the expected ones.
    [Arguments]    ${word}    ${mode}    ${count}    ${first}    # robocop: off=ANN02
    ${answer: dict}=    Search    ${mode}    ${word}
    Should Be Equal As Integers    ${answer}[count]    ${count}
    ${got: str}=    Evaluate    ' '.join(str(i) for i in $answer['ids'])
    Should Be Equal As Strings    ${got}    ${first}
