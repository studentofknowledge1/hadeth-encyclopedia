*** Settings ***
Documentation       UI: what بحث نصي says it searched is what it searched: a kept scope named beside the
...                 count is the one the hits come from, also when the words were typed in the box at the top of the app;
...                 and words with their vowel signs, pasted or typed, are found whichever sign of a letter comes first,
...                 or are searched without the signs, and the page says so.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Tags           ui    search


*** Variables ***
# «الدِّينُ النَّصِيحَةُ», the vowel before the shadda (as Unicode orders them) and after it (as the books are printed)
${VOWEL_FIRST: str}     الد\u0650\u0651ين\u064F الن\u064E\u0651ص\u0650يح\u064Eة\u064F
${SHADDA_FIRST: str}    الد\u0651\u0650ين\u064F الن\u0651\u064Eص\u0650يح\u064Eة\u064F
# with a vowel no text has
${NOWHERE: str}         الد\u0651\u064Fين\u064F الن\u0651\u064Eص\u0650يح\u064Eة\u064F


*** Test Cases ***
The Order Of A Shadda And Its Vowel Changes Nothing
    [Documentation]    The hadith of مسلم 55 is printed with these very vowels.
    Search For    ${SHADDA_FIRST}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    38
    Search For    ${VOWEL_FIRST}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    38
    Element Should Contain    css:[data-robotframework-id="search-results"]    صحيح مسلم
    Page Should Not Contain Element    css:[data-robotframework-id="search-unsigned"]
    Page Should Not Contain Element    css:[data-robotframework-id="search-absent"]

Words Not Found With Their Vowels Are Searched Without, And The Page Says So
    [Documentation]    As many as the bare words have, with their words marked, and the hit opened has them marked too.
    ${bare: int}=    Search Tier    الدين النصيحة
    Search For    ${NOWHERE}
    Wait For    search-unsigned
    Text Should Contain    search-unsigned    لم يرد بهذه الحركات
    Number Should Be    search-total    ${bare}
    Page Should Not Contain Element    css:[data-robotframework-id="search-absent"]
    Page Should Contain Element    css:[data-robotframework-id="search-hit"] mark
    Capture Page Screenshot    search-unsigned.png
    Press    search-hit
    Wait For    viewer-content
    Wait Until Page Contains Element    css:[data-robotframework-id="viewer-content"] mark

The Reader's Search In Its Book Says It Too
    Show Fresh    /book/2
    Wait For    viewer-search
    Enter    viewer-search    ${NOWHERE}
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait For    viewer-search-unsigned
    Number Should Be    viewer-search-total    1
    Page Should Contain Element    css:[data-robotframework-id="viewer-search-hit"] mark

The Reader's Search Leaves Out What Opens A Question And Says So
    [Documentation]    «حديث عن النصيحة» is in no text of صحيح مسلم: the word alone is searched in it and marked.
    Show Fresh    /book/2
    Wait For    viewer-search
    Enter    viewer-search    حديث عن النصيحة
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait For    viewer-search-shorter
    Text Should Contain    viewer-search-shorter    فهذا البحث عن «النصيحة»
    Page Should Contain Element    css:[data-robotframework-id="viewer-search-hit"] mark

A Kept Scope Is Searched From The Box At The Top Too
    [Documentation]    A scope of the two Sahihs kept from an earlier start; «الوضوء» typed at the top opens a tab of its own.
    ...    Its count is that of the two books, and so are all its hits.
    ${id: int}=    Add A Scope By The API    مجال الاختبار    1    2
    ${both: int}=    Total Of    exact    الوضوء    nearest    book_ids=${{ [1, 2] }}
    ${all: int}=    Total Of    exact    الوضوء    nearest
    Should Be True    ${both} < ${all}
    Execute Javascript    localStorage.setItem("talib.searchOptions", JSON.stringify(arguments[0]))
    ...    ARGUMENTS    ${{ {"mode": "exact", "combine": "nearest", "misspell": True, "scope": $id, "under": True, "v": 2} }}
    Close The App
    Open The App On    /search
    Wait For Absent    search-unavailable
    Enter    top-search    الوضوء
    Press Keys    css:[data-robotframework-id="top-search"]    ENTER
    Wait For    search-total
    Element Should Contain    css:[data-robotframework-id="search-screen"]    مجال الاختبار
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${both}
    ${books: list}=    Execute Javascript
    ...    return [...new Set([...document.querySelectorAll('[data-robotframework-id="search-hit"] .chip')].map((c) => c.textContent.trim()))];
    Should Be True    set($books) <= {"صحيح البخاري", "صحيح مسلم"}    ${books}
    Capture Page Screenshot    search-kept-scope.png


*** Keywords ***
Open With The Usual Options
    [Documentation]    The search screen, a phrase searched as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Choose The Search    exact    nearest    ${True}

Search For
    [Documentation]    The words searched on an empty form.
    [Arguments]    ${text: str}
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Press    search-clear
    Execute Javascript
    ...    const box = document.querySelector('[data-robotframework-id="search-text"]');
    ...    box.value = arguments[0]; box.dispatchEvent(new Event("input"));    ARGUMENTS    ${text}
    Press    search-run
    Wait For    search-total

Search Tier
    [Documentation]    How many texts have the words as a phrase, by talib-cli.
    [Arguments]    ${text: str}
    ${phrase: int}=    Total Of    exact    ${text}    phrase
    RETURN    ${phrase}
