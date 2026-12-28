*** Settings ***
Documentation       UI: the topic of one search does not narrow the next unseen: a search from
...                 the box at the top of the app starts without it, in a tab of its own; in the page's own box it
...                 stays, and the line of the count says so, with one click that searches the same words without it.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Tags           ui    search


*** Variables ***
${WITHIN: str}      داخل موضوع «تبليغ العلم»


*** Test Cases ***
The Line Of The Count Says What Narrows The Search
    [Documentation]    «الصلاة» inside «تبليغ العلم»: the line says the topic, and how many there are without it.
    Choose The Search    exact    nearest    ${True}
    Enter    search-topic-find    تبليغ العلم
    Wait Until Element Is Visible    css:[data-robotframework-id="search-topic-option"]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Wait For    search-topic
    Enter    search-text    الصلاة
    Press    search-run
    Wait Until Element Contains    css:.summary    ${WITHIN}    timeout=10s
    Wait Until Element Contains    css:[data-robotframework-id="search-without"]    (    timeout=10s
    Capture Page Screenshot    search-within-topic.png

A Search From The Top Starts Without The Topic
    [Documentation]    The same word from the top box: another tab, all the texts, no topic; the first tab keeps its
    ...    topic and its count.
    ${narrowed}=    Element Value    search-total
    ${tabs}=    Count Of Tabs
    Enter    top-search    الصلاة
    Press Keys    css:[data-robotframework-id="top-search"]    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    More Texts Than    ${narrowed}
    ${now}=    Count Of Tabs
    Should Be Equal As Integers    ${now}    ${tabs + 1}
    Wait For Absent    search-topic
    Wait For Absent    search-without
    Press    tab-0-show
    Wait For    search-topic
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${narrowed}

One Click Searches The Same Words Without The Topic
    [Documentation]    The count said in the click is the one found after it.
    ${said: str}=    Get Text    css:[data-robotframework-id="search-without"]
    Press    search-without
    Wait For Absent    search-topic
    Wait For Absent    search-without
    ${words: str}=    Value Of    search-text
    Should Be Equal    ${words}    الصلاة
    ${shown: str}=    Get Text    css:[data-robotframework-id="search-total"]
    Should Contain    ${said}    (${shown})

Back Finds The Search Inside The Topic Again
    [Documentation]    The click was a step of the tab: Back shows the topic, the same word and its hits.
    Press    top-back
    Wait For    search-topic
    Text Should Contain    search-topic    تبليغ العلم
    Wait For    search-without
    ${words: str}=    Value Of    search-text
    Should Be Equal    ${words}    الصلاة


*** Keywords ***
More Texts Than
    [Documentation]    The search shown found more than the number given.
    [Arguments]    ${number: int}
    ${total: int}=    Element Value    search-total
    Should Be True    ${total} > ${number}    ${total} texts, not more than ${number}
