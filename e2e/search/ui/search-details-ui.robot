*** Settings ***
Documentation       UI: small things of بحث نصي that cost a click or read wrongly: the cursor after
...                 «امسح», the box at the top of the app that kept the words of an earlier search, «حديث» without a number,
...                 a count with its noun as Arabic says it, a heading that repeated the line above it, and the past
...                 searches that touched the frame of the form.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Setup          An Empty Form
Test Tags           ui    search


*** Test Cases ***
The Next Words Are Typed Right After The Form Is Emptied
    Search For    السواك
    Press    search-clear
    Press Keys    None    الزكاة
    ${typed: str}=    Value Of    search-text
    Should Be Equal    ${typed}    الزكاة

The Box At The Top Is Empty Once Its Words Are Searched
    Enter    top-search    السواك
    Press Keys    css:[data-robotframework-id="top-search"]    ENTER
    Wait For    search-total
    ${left: str}=    Value Of    top-search
    Should Be Empty    ${left}
    ${words: str}=    Value Of    search-text
    Should Be Equal    ${words}    السواك

A Text Without A Number Is Not Called A Hadith Of None
    [Documentation]    The chapter's heading in صحيح البخاري 1/10, which the edition gives no number; the reader's head too.
    Show Fresh    /search/النظافة من الايمان/1
    Wait For    search-hit
    ${places: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"] .meta')].map((m) => m.innerText);
    Should Contain    ${{ "|".join($places) }}    ص 10
    ${bare: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"] .meta .num')]
    ...    .map((n) => n.textContent.trim()).filter((t) => t === "حديث");
    Should Be Empty    ${bare}
    Click Element    xpath://a[@data-robotframework-id="search-hit"][.//span[normalize-space()="ج 1 · ص 10"]]
    Wait For    viewer-content
    Count Should Be    viewer-number    0

A Count Is Said With Its Noun As Arabic Says It
    [Documentation]    One, two and three results: words searched alone in صحيح مسلم, and in the reader's search in it.
    [Template]    The Count Should Be Said
    الأترجة    نتيجة واحدة
    الفيل    نتيجتان
    الغراب    3 نتائج
    السواك    4 نتائج

The Line Of The Count Is Not Said Twice
    [Documentation]    «بهذا اللفظ (٥٢)» stood under «٥٢ نتيجة بهذا اللفظ»; where another tier begins its heading is kept.
    Search For    الدين النصيحة
    Wait Until Element Contains    css:.summary    بهذا اللفظ    timeout=10s
    Count Should Be    search-tier    0
    Press    search-to-tier
    Wait Until Page Contains Element    css:[data-robotframework-id="search-tier"][data-tier="all"]    timeout=10s

The Past Searches Stand Clear Of The Form
    Search For    السواك
    Press    search-clear
    Wait For    search-past-item
    ${gap: float}=    Execute Javascript
    ...    const at = (s) => document.querySelector(s).getBoundingClientRect();
    ...    return at('[data-robotframework-id="search-past-item"]').top - at("form.box").bottom;
    Should Be True    ${gap} >= 8    ${gap}


*** Keywords ***
Open With The Usual Options
    [Documentation]    The search screen, a phrase searched as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest    ${True}

An Empty Form
    [Documentation]    The form with nothing in it, in all the books.
    Show Fresh    /search
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Press    search-clear

Search For
    [Documentation]    The words searched and their hits waited for.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press    search-run
    Wait Until Element Contains    css:.summary    ${words}    timeout=10s
    Wait For    search-hit

The Count Should Be Said
    [Documentation]    The count of the word in صحيح مسلم, in بحث نصي and in the reader.
    [Arguments]    ${words: str}    ${said: str}
    Show Fresh    /search/${words}/2
    Wait Until Element Contains    css:.summary    ${said}    timeout=10s
    Show Fresh    /book/2
    Enter    viewer-search    ${words}
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait Until Element Contains    css:[data-robotframework-id="viewer-search-results"]    ${said}    timeout=10s
