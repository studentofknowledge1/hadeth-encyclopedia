*** Settings ***
Documentation       DDT: 200 words outside the corpus in root and stem modes.
...                 Through talib-cli the hits equal what the word analyser gives (count and first rows).
Resource            ../resources/search.resource
Library             DataDriver    file=${DDT_DIR}/outside-corpus.csv    encoding=utf-8    dialect=excel
Test Template       Search Gives The Analyser Answer
Test Tags           ddt    slow


*** Test Cases ***
Search Word
    ${word}    ${mode}    ${count}    ${first}


*** Keywords ***
Search Gives The Analyser Answer
    [Documentation]    The count and the first rows of the search equal those of the analyser's rows.
    [Arguments]    ${word}    ${mode}    ${count}    ${first}    # robocop: off=ANN02
    ${answer: dict}=    Search    ${mode}    ${word}
    Should Be Equal As Integers    ${answer}[count]    ${count}
    ${got: str}=    Evaluate    ' '.join(str(i) for i in $answer['ids'])
    Should Be Equal As Strings    ${got}    ${first}
