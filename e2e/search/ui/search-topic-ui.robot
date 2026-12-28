*** Settings ***
Documentation       UI: a topic as a criterion of بحث نصي's multi search, found as it is typed among the 21,994 topics
...                 («الربط الموضوعي»): each found topic says where it sits in the tree,
...                 the keyboard picks it, with the topics under it or alone. The totals are the real data's, as
...                 talib-cli gives them: POST /v1/search {"text": "", "subjects": [{"id": 12}]} (and "only": true).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Empty Search
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    search


*** Variables ***
${OPTION}       (//*[@data-robotframework-id="search-topic-option"])


*** Test Cases ***
A Topic Is Found As It Is Typed And Says Where It Sits
    [Documentation]    «تبليغ العلم» typed: the topic of that very title comes first, under «كتاب العلم», and one
    ...    that only holds the words after it; screenshots of the list in the three themes.
    Enter    search-topic-find    تبليغ العلم
    Wait Until Element Is Visible    xpath:${OPTION}\[2]    timeout=20s
    Element Text Should Be    xpath:${OPTION}\[1]//*[@class="name"]    تبليغ العلم
    Element Text Should Be    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    كتاب العلم
    Element Should Contain    xpath:${OPTION}\[2]    فضل تبليغ السنة
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-topic-find-${theme}.png
    END

The Keyboard Picks A Topic With The Topics Under It
    [Documentation]    Enter picks the first found, and with no words in the box it is searched at once, without «بحث»:
    ...    its texts and those of the six topics under it, 1,172.
    Enter    search-topic-find    تبليغ العلم
    Wait Until Element Is Visible    xpath:${OPTION}\[1]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Wait For    search-topic
    Text Should Contain    search-topic    وما تحته
    ${typed: str}=    Value Of    search-topic-find
    Should Be Empty    ${typed}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    1172
    Capture Page Screenshot    search-topic-picked.png

A Topic Picked Alone Gives Its Own Texts
    [Documentation]    The switch in the topic's chip, turned to «وحده»: 480 texts. The next topic picked comes alone too,
    ...    until the switch is turned back: 1,172 again.
    Enter    search-topic-find    تبليغ العلم
    Wait Until Element Is Visible    xpath:${OPTION}\[1]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    1172
    Press    search-topic-only
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    480
    Press    search-clear
    Enter    search-topic-find    تبليغ العلم
    Wait Until Element Is Visible    xpath:${OPTION}\[1]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Text Should Contain    search-topic    وحده
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    480
    Press    search-topic-only
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    1172

A Topic Picked By The Mouse Leaves The Results Uncovered
    [Documentation]    The list lies over the hits: once a topic is clicked, the pointer rests on one of them, and its card
    ...    must not open over the first until the pointer is moved.
    Enter    search-text    قال
    Press    search-run
    Wait For    search-hit
    Enter    search-topic-find    العلم
    Pick By The Mouse And See No Card    search-topic    ${4}


*** Keywords ***
Empty Search
    [Documentation]    The search's tab shown alone, its form and hits cleared (they are kept from screen to screen).
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]
    Open The Search Options
