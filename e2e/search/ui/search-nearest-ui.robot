*** Settings ***
Documentation       The default search of بحث نصي, «الأقرب»: the texts with the phrase first, whatever the hamza typed, then
...                 those with all its words, then those with some, each under its heading with its count.
Resource            ../../resources/search-ui.resource

Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Choose The Search    combine=nearest    misspell=${True}

Test Tags           ui    search


*** Variables ***
${HITS}         css:[data-robotframework-id="search-hit"]


*** Test Cases ***
A Phrase Typed Without Its Hamzas Is Found First
    Search For    احب الاسماء الى الله
    # the nearest are first, said by the line of the count: the first heading is that of the next tier
    Number Should Be    search-total    13
    Element Should Contain    css:.summary    بهذا اللفظ
    ${headed: int}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-results"] > li')].findIndex((li) => li.querySelector("h3"));
    Should Be Equal    ${headed}    ${13}
    Element Should Contain    ${HITS}    صحيح البخاري
    ${marks: str}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-hit"] .snippet').innerText
    Should Contain    ${marks}    الْأَسْمَاءِ    msg=the words around the phrase are shown

An Opened Result Is Counted In Its Tier And The Next Goes On
    [Documentation]    The last of the 13 texts with the phrase, then the first of those with all or some of the words.
    Search For    احب الاسماء الى الله
    Click Element    xpath:(//a[@data-robotframework-id="search-hit"])[13]
    Wait Until Element Contains    css:[data-robotframework-id="results-position"]    من 13 بهذا اللفظ    timeout=10s
    Number Should Be    results-position    13
    Press    results-next
    Wait Until Element Contains    css:[data-robotframework-id="results-position"]    الكلمات    timeout=10s
    Number Should Be    results-position    1
    Press    results-list
    Wait For    search-screen

A Hadith Is First In Its Own Words
    Search For    الطهور شطر الايمان
    Element Should Contain    ${HITS}    صحيح مسلم

A Click Goes To Where Another Tier Begins
    Search For    بر الوالدين
    Number Should Be    search-total    60
    Click Element    css:[data-robotframework-id="search-to-tier"]
    Wait Until Page Contains Element    css:[data-robotframework-id="search-tier"][data-tier="some"]    timeout=10s

A Phrase In No Text Is Said, With A Topic Near It
    Search For    النظافة من الإيمان
    Wait Until Element Contains    css:[data-robotframework-id="search-absent"]    لم يرد بهذا اللفظ في كتب الحديث الـ
    VAR    ${topic: str}=    css:[data-robotframework-id="search-topic-offered"]
    Wait Until Element Is Visible
    ...    xpath://*[@data-robotframework-id="search-topic-offered" and contains(., "الاهتمام بالنظافة")]    timeout=10s
    Click Element    ${topic}
    Wait For    search-topic
    Wait For Absent    search-absent
    Click Element    css:[data-robotframework-id="top-back"]
    Wait Until Element Contains    css:.summary    النظافة من الإيمان    timeout=10s

What Opens A Question And Names Nothing Is Left Out
    [Documentation]    «حديث عن الغضب» is in no text: the words with it are searched, the page says so, and the box keeps
    ...    what was typed. Before, every text with «عن» was found.
    Search For    الغضب
    ${bare: int}=    Number Of    search-total
    Enter    search-text    حديث عن الغضب
    Press    search-run
    Wait For    search-shorter
    Number Should Be    search-total    ${bare}
    Text Should Be    search-shorter    لم يرد «حديث عن الغضب» بهذا اللفظ، فهذا البحث عن «الغضب».
    Element Should Contain    css:.summary    لـ «الغضب»
    Textfield Value Should Be    css:[data-robotframework-id="search-text"]    حديث عن الغضب
    ${marked: str}=    Execute Javascript
    ...    return [...new Set([...document.querySelectorAll('[data-robotframework-id="search-hit"] mark')].map((m) => m.textContent.replace(/[\\u064B-\\u0670]/g, "")))].join(" ");
    Should Not Match Regexp    ${marked}    (^|\\s)عن(\\s|$)
    Capture Page Screenshot    search-shorter.png
    Press    pager-next
    Wait Until Element Contains    css:[data-robotframework-id="pager-current"]    2    timeout=10s
    Wait For    search-shorter
    Element Should Contain    css:.summary    لـ «الغضب»

What Opens A Phrase Of The Texts Stays
    Search For    حديث الإفك
    Number Should Be    search-total    13
    Page Should Not Contain Element    css:[data-robotframework-id="search-shorter"]

No Result Is Said In Words And The Advice Is Followed By A Click
    Enter    search-text    زخرفونيات
    Press    search-run
    Wait Until Element Contains    css:[data-robotframework-id="search-total"]    لا نتائج    timeout=10s
    # drawn as the app's other choices, not with the webview's own border
    ${line}=    Execute Javascript
    ...    const s = getComputedStyle(document.querySelector('[data-robotframework-id="search-advice-root"]'));
    ...    return [s.borderTopStyle, s.borderTopWidth, s.cursor].join(' ');
    Should Be Equal    ${line}    solid 1px pointer
    Click Element    css:[data-robotframework-id="search-advice-root"]
    Wait For Absent    search-advice-root


*** Keywords ***
Search For
    [Documentation]    Type the text, run the search and wait for its hits.
    [Arguments]    ${text: str}
    Enter    search-text    ${text}
    Press    search-run
    Wait Until Element Contains    css:.summary    ${text}    timeout=10s
    Wait Until Page Contains Element    ${HITS}    timeout=10s
