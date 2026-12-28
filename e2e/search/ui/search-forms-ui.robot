*** Settings ***
Documentation       UI: the other forms of one word are offered beside its count: «السواك» as it is
...                 written is in 246 texts, with بسواك, يستاك and the like in 711, and nothing on the page said so. The
...                 hits do not wait for this second count.
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open With The Usual Options
Suite Teardown      Forget The Options And Close
Test Tags           ui    search


*** Test Cases ***
The Other Forms Of A Word Are Counted And Searched By A Click
    ${word: int}=    Total Of    exact    السواك    nearest
    ${forms: int}=    Total Of    stem    السواك    nearest
    Should Be True    ${word} < ${forms}
    Search For    السواك
    Number Should Be    search-total    ${word}
    Wait For    search-forms
    Text Should Contain    search-forms    ومع صورها الأخرى
    Number Should Be    search-forms    ${forms}
    Capture Page Screenshot    search-forms.png
    Press    search-forms
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${forms}
    Text Should Contain    search-chip-mode    الجذع
    Count Should Be    search-forms    0
    Press    search-chip-mode-drop
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${word}

The Hits Are Shown Before The Second Count Is Asked
    [Documentation]    When the page asks for the count of the forms, the hits of the word stand in it already.
    Search For    السواك
    Execute Javascript
    ...    window.counts = [];
    ...    const fetched = window.fetch;
    ...    window.fetch = (url, init) => {
    ...    const asked = typeof init?.body === "string" ? JSON.parse(init.body) : {};
    ...    if (asked.mode === "stem" && asked.limit === 1) window.counts.push([asked.text,
    ...    document.querySelector(".summary").textContent.includes(asked.text),
    ...    document.querySelectorAll('[data-robotframework-id="search-hit"]').length]);
    ...    return fetched(url, init);
    ...    };
    Search For    الوضوء
    Wait For    search-forms
    ${counts: list}=    Execute Javascript    return window.counts
    Should Be Equal    ${counts}    ${{ [["الوضوء", True, 20]] }}

They Are Offered For One Word As It Is Written Only
    Search For    الدين النصيحة
    Count Should Be    search-forms    0
    Search For    السواك
    Wait For    search-forms
    Open The Search Options
    Press    search-mode-root
    Wait For Absent    search-forms
    [Teardown]    Press    search-mode-exact


*** Keywords ***
Open With The Usual Options
    [Documentation]    The search screen, a phrase searched as at the first start, whatever the suites before have chosen.
    Open The App On    /search
    Wait For Absent    search-unavailable
    Choose The Search    exact    nearest    ${True}

Search For
    [Documentation]    The words searched and their hits waited for.
    [Arguments]    ${words: str}
    Enter    search-text    ${words}
    Press    search-run
    Wait Until Element Contains    css:.summary    «${words}»    timeout=10s
    Wait For    search-hit
