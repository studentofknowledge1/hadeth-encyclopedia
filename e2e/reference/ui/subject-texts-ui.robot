*** Settings ***
Documentation       UI: the texts of a topic of المواضيع, as the results of بحث نصي. Each says in
...                 the list whether it is sound, in the same line and place; its card and what the card copies have the
...                 part and the page.
Resource            ../../resources/copy.resource
Resource            ../../resources/narrator-sayings.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Tags           ui    reference    subjects


*** Variables ***
# «حكم الطلاق», 119 texts: صحيح البخاري 5254 the first, المستدرك 2810 in its 18th place
${DIVORCE}          24121
${HAKIM}            55002
# «الأمانة» of the search's topics
${TRUST}            34026
# a row of the list by its text's number
${ROW}              css:li:has([data-robotframework-id="nodes-item"][href="#/node/{}"])
${ITEM}             css:[data-robotframework-id="nodes-item"]


*** Test Cases ***
A Text Of A Topic Says Its Soundness As A Result Does
    [Documentation]    A ruling in his words; one of the two صحيح is marked beside its book, with no line under it.
    Show    /subjects/${DIVORCE}
    Wait Until Element Is Visible    ${ITEM}    timeout=10s
    Wait Until Keyword Succeeds    10s    200 ms
    ...    Row Should Say    ${HAKIM}    soundness-hit    الحاكم: هذا حديث صحيح الإسناد ولم يخرجاه
    Row Should Say    8148    soundness-book    أحد الصحيحين
    Page Should Not Contain Element    ${{ $ROW.format("8148") }} [data-robotframework-id="soundness-hit"]
    Bring To Rest    ${{ $ROW.format($HAKIM) }}
    Screenshot In Theme    dark    subject-texts-dark.png
    Screenshot In Theme    light    subject-texts-light.png

The Sayings Of The Line Open In The Reader
    Show Fresh    /subjects/${DIVORCE}
    VAR    ${sayings: str}=    ${{ $ROW.format($HAKIM) }} [data-robotframework-id="soundness-sayings"]
    Wait Until Element Is Visible    ${sayings}    timeout=10s
    Bring To Rest    ${sayings}
    Click Element    ${sayings}
    Wait For    viewer-screen
    Wait Until Element Is Visible    css:[data-robotframework-id="judgment-saying"]    timeout=10s
    Location Hash Should Start With    \#/node/${HAKIM}

Its Card And Its Copy Have The Part And The Page
    Show Fresh    /subjects/${DIVORCE}
    VAR    ${row: str}=    ${{ $ROW.format($HAKIM) }} [data-robotframework-id="nodes-item"]
    Wait Until Element Is Visible    ${row}    timeout=10s
    Bring To Rest    ${row}
    Mouse Over    css:[data-robotframework-id="nav-toggle"]
    Mouse Over    ${row}
    Wait Until Element Is Enabled    css:[data-robotframework-id="reference-card-copy"]    timeout=10s
    Element Should Contain    css:[data-robotframework-id="reference-card"]    2/196
    Record The Clipboard
    Click Element    css:[data-robotframework-id="reference-card-copy"]
    Wait Until Element Contains    css:[data-robotframework-id="reference-card-copy"]    نُسخ    timeout=3s
    ${copied}=    Execute Javascript    return window.__copied
    Should Contain    ${copied}    (المستدرك على الصحيحين، حديث 2810، جزء 2 صفحة 196)

The Last Page Of A Large Topic Has Its Lines
    [Documentation]    الفقه, the largest: the rows of its last page are drawn at once and their lines come after them.
    Show Fresh    /subjects/8333
    Wait Until Element Is Visible    ${ITEM}    timeout=20s
    ${total}=    Number Of    nodes-total
    ${last}=    Evaluate    (${total} + 19) // 20
    Turn To Page    css:[data-robotframework-id="nodes-pager"]    ${last}
    Wait Until Element Is Visible    css:[data-robotframework-id="soundness-hit"], [data-robotframework-id="soundness-book"]
    ...    timeout=10s

A Topic Has One Count In The Search And On Its Page
    [Documentation]    «الأمانة» was 874 over the results and 875 on its page: a number of the data that is no text of the
    ...    books. Both count the texts there are.
    Show Fresh    /search
    Wait For Absent    search-unavailable
    Enter    search-text    الأمانة
    Press    search-run
    Wait For    search-topics
    ${offered}=    Execute Javascript
    ...    const all = [...document.querySelectorAll('[data-robotframework-id="search-topic-offered"]')];
    ...    const it = all.find((e) => e.querySelector(".name").textContent.trim().endsWith("الأمانة"));
    ...    return Number(it.querySelector(".num").textContent.replace(/[^0-9]/g, ""));
    Show    /subjects/${TRUST}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    ${offered}


*** Keywords ***
Row Should Say
    [Documentation]    What the line with the given id says in the row of a text.
    [Arguments]    ${node: str}    ${id: str}    ${expected: str}
    ${text}=    Get Text    ${{ $ROW.format($node) }} [data-robotframework-id="${id}"]
    ${text}=    Evaluate    __import__("re").sub("[«»]", "", $text)
    Should Contain    ${text}    ${expected}

Location Hash Should Start With
    [Documentation]    The address of the tab shown, whatever step it adds.
    [Arguments]    ${start: str}
    ${hash}=    Execute Javascript    return location.hash
    Should Start With    ${hash}    ${start}
