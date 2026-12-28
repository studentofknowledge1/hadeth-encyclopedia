*** Settings ***
Documentation       UI: a narrator as a criterion of بحث نصي's multi search,
...                 found as his name is typed among the 30,087 of قائمة الرواة, told apart from his namesakes (his
...                 generation, death and Ibn Hajar's words), picked by the keyboard: his hadiths, those with a chain he
...                 is in, ANDed with the other criteria. The totals are the real data's, as talib-cli gives them: POST
...                 /v1/search {"text": "", "narrators": [2599]}, with "text": "صلاة" by root, and with the topic الفقه.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App With The Words As Spelled
Suite Teardown      Close The App
Test Setup          Empty Search
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    search    narrators


*** Variables ***
${OPTION}       (//*[@data-robotframework-id="search-narrator-option"])


*** Test Cases ***
Namesakes Are Told Apart As The Name Is Typed
    [Documentation]    «سليمان بن زياد» is borne by three narrators: the one of the fifth generation, a trustworthy one
    ...    dead in 116, comes first (the most hadiths), with his 22 hadiths; the two others, with no biography, say
    ...    so and their 2 hadiths each; each by the name he is known by; screenshots in the three themes.
    Enter    search-narrator-find    سليمان بن زياد
    Wait Until Element Is Visible    xpath:${OPTION}\[3]    timeout=20s
    Wait Until Element Is Visible    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    timeout=10s
    Element Text Should Be    xpath:${OPTION}\[1]//*[@class="name"]    سليمان بن زياد الصوراني
    Element Text Should Be    xpath:${OPTION}\[2]//*[@class="name"]    سليمان بن زياد الواسطي
    Element Text Should Be    xpath:${OPTION}\[3]//*[@class="name"]    سليمان بن زياد الثقفي
    Element Should Contain    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    الخامسة
    Element Should Contain    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    ثقة · 22 حديث
    Wait Until Element Is Visible    xpath:${OPTION}\[3]//*[contains(@class, "sub")]    timeout=10s
    Element Text Should Be    xpath:${OPTION}\[2]//*[contains(@class, "sub")]    بلا ترجمة · 2 حديث
    Element Text Should Be    xpath:${OPTION}\[3]//*[contains(@class, "sub")]    بلا ترجمة · 2 حديث
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-narrator-find-${theme}.png
    END

A Narrator Is Found By The Name He Is Known By
    [Documentation]    «الشعبي» finds him; his lineage stands under his name, the words on
    ...    his death cut short.
    Enter    search-narrator-find    الشعبي
    Wait Until Element Is Visible    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    timeout=20s
    Element Text Should Be    xpath:${OPTION}\[1]//*[@class="name"]    الشعبي
    Element Should Contain    xpath:${OPTION}\[1]//*[contains(@class, "sub")]    عامر بن شراحيل · الثالثة · ت 103 هـ
    Capture Page Screenshot    search-narrator-known.png

A Narrator's Hadiths Are Searched Alone And With Words
    [Documentation]    Enter picks him, searched at once: his 22 hadiths; «صلاة» by root added: 20; the narrator removed, the words alone: 203,565.
    Pick Sulayman Ibn Ziyad
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    22
    Enter    search-text    صلاة
    Press    search-mode-root
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    20
    Capture Page Screenshot    search-narrator-words.png
    Press    search-narrator-drop
    Wait For Absent    search-narrator
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    203565

Enter Picks The First Found, Not The One That Comes Under The Pointer At Rest
    [Documentation]    The list opened under a pointer that had not moved, and the row there was taken for pointed at:
    ...    Enter searched another narrator than the first found (seen on Windows). The pointer moved, its row is.
    Enter    search-narrator-find    سليمان بن زياد
    Wait Until Element Is Visible    xpath:${OPTION}\[3]//*[contains(@class, "sub")]    timeout=20s
    Mouse Over    xpath:${OPTION}\[2]
    Wait Until Keyword Succeeds    5s    200 ms    Element Attribute Value Should Be
    ...    xpath:${OPTION}\[2]    aria-selected    true
    # the keys alone: with a place given, the pointer would click there first
    Press Keys    None    ESC    ESC
    Wait For Absent    search-narrator-options
    Press Keys    None    سليمان بن زياد
    Wait Until Element Is Visible    xpath:${OPTION}\[3]//*[contains(@class, "sub")]    timeout=20s
    Sleep    0.5s    the webview tells of the pointer after the new layout
    Element Attribute Value Should Be    xpath:${OPTION}\[1]    aria-selected    true
    Press Keys    None    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    22

A Narrator And A Topic Together
    [Documentation]    His hadiths linked to الفقه (and the topics under it): 15.
    Pick Sulayman Ibn Ziyad
    Enter    search-topic-find    الفقه
    Wait Until Element Is Visible    css:[data-robotframework-id="search-topic-option"]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    15
    Text Should Contain    search-criteria    الفقه
    Capture Page Screenshot    search-narrator-topic.png

A Narrator Picked By The Mouse Leaves The Results Uncovered
    [Documentation]    As a topic picked so (search-topic-ui): the hit his list leaves under the pointer opens no card.
    Enter    search-text    قال
    Press    search-run
    Wait For    search-hit
    Enter    search-narrator-find    سفيان
    Pick By The Mouse And See No Card    search-narrator    ${4}

Added From قائمة الرواة
    [Documentation]    «أضف إلى البحث المتعدد» on his screen opens بحث نصي in a tab of its own, with him as a
    ...    criterion, searched at once: his 22 hadiths.
    Show Fresh    /narrator/2599
    Wait For    narrator-to-search
    Capture Page Screenshot    narrator-to-search.png
    Press    narrator-to-search
    Wait For    search-narrator
    Text Should Contain    search-narrator    سليمان بن زياد الصوراني
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    22
    Capture Page Screenshot    narrator-to-search-searched.png


*** Keywords ***
Open The App With The Words As Spelled
    [Documentation]    The totals are those of the words as spelled, whatever options an earlier suite left.
    Open The App On    /search
    Choose The Search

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

Pick Sulayman Ibn Ziyad
    [Documentation]    «سليمان بن زياد» typed, the first found (narrator 2599) picked by Enter.
    Enter    search-narrator-find    سليمان بن زياد
    Wait Until Element Is Visible    xpath:${OPTION}\[1]    timeout=20s
    Press Keys    css:[data-robotframework-id="search-narrator-find"]    ENTER
    Wait For    search-narrator
    Text Should Contain    search-narrator    سليمان بن زياد
