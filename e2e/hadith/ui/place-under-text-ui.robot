*** Settings ***
Documentation       UI: a tab shown again has the service that was open under its text, and the
...                 place in it, not the head of the text with the service closed. The same for «السابق» of the top bar.
...                 A place in the text itself was kept already, and stays.
Resource            ../../resources/narrator-sayings.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Leave One Tab
Test Tags           ui    hadith    tabs


*** Variables ***
# سنن أبي داود 2177, on which there are five sayings, on the second page of the topic «حكم الطلاق»; صحيح البخاري 59, which
# فتح الباري explains, in «الأمانة»
${DIVORCE}          91937
${TRUST}            112
&{TOPICS}           91937=24121    112=34026
&{PAGES}            91937=2    112=1


*** Test Cases ***
The Sayings Left Are There When The Tab Is Shown Again
    Open In A Tab Of Its Own    ${DIVORCE}
    Press    services-grade
    Wait For    judgment-saying
    ${left}=    Scroll Below The Text    services-panel    60
    Look At The First Tab And Come Back
    Wait For    judgment-saying
    The Place Should Be    services-panel    ${left}

A Commentary Open And Read Is Open At Its Place
    [Documentation]    The section of the commentaries, one of them open, scrolled inside it.
    Open In A Tab Of Its Own    ${TRUST}
    Press    services-sharh
    Wait For    services-commentary
    Press    services-commentary
    Wait For    services-text
    ${left}=    Scroll Below The Text    services-text    500
    Look At The First Tab And Come Back
    Wait For    services-text
    The Place Should Be    services-text    ${left}
    Capture Page Screenshot    place-under-text.png

Back From Another Text Finds The Place Too
    Open In A Tab Of Its Own    ${TRUST}
    Press    services-sharh
    Press    services-commentary
    Wait For    services-text
    ${left}=    Scroll Below The Text    services-text    500
    Execute Javascript    location.hash = "#/node/${DIVORCE}"
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-number    2177
    Press    top-back
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    viewer-number    59
    Wait For    services-text
    The Place Should Be    services-text    ${left}

A Text Opened Anew Starts At Its Top
    [Documentation]    The place is of the tab, not of the hadith.
    Open In A Tab Of Its Own    ${TRUST}
    Press    services-sharh
    Press    services-commentary
    Wait For    services-text
    Scroll Below The Text    services-text    500
    Leave One Tab
    Open In A Tab Of Its Own    ${TRUST}
    Sleep    1s    a place kept would be found by now
    ${top}=    Execute Javascript    return Math.round(document.querySelector(".reader").scrollTop)
    Should Be Equal As Integers    ${top}    0
    Page Should Not Contain Element    css:[data-robotframework-id="services-text"]


*** Keywords ***
Leave One Tab
    [Documentation]    The books, alone.
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /books

Open In A Tab Of Its Own
    [Documentation]    A text opened from the list of its topic: in a new tab, shown.
    [Arguments]    ${node: str}
    Show    /subjects/${TOPICS}[${node}]
    Wait For    nodes-pager
    Turn To Page    css:[data-robotframework-id="nodes-pager"]    ${PAGES}[${node}]
    VAR    ${row}=    css:[data-robotframework-id="nodes-item"][href="#/node/${node}"]
    Wait Until Element Is Visible    ${row}    timeout=10s
    Bring To Rest    ${row}
    Click Element    ${row}
    Wait For    viewer-content
    Wait For    services-kinds

Look At The First Tab And Come Back
    [Documentation]    By two clicks on the tabs.
    ${tabs}=    Count Of Tabs
    Press    tab-0
    Wait For Absent    viewer-screen
    Press    tab-${{ $tabs - 1 }}
    Wait For    viewer-content

Scroll Below The Text
    [Documentation]    So many pixels of the element with the given id are above the top of the reader; gives where it is.
    [Arguments]    ${id: str}    ${into: int}
    Execute Javascript
    ...    const box = document.querySelector(".reader");
    ...    const at = document.querySelector('[data-robotframework-id="${id}"]').getBoundingClientRect().top;
    ...    box.scrollTop += at - box.getBoundingClientRect().top + ${into};
    Sleep    600 ms    the scroll's event keeps the place
    ${top: int}=    Top Of    ${id}
    Should Be True    ${top} < 0    not scrolled: ${top}
    RETURN    ${top}

Top Of
    [Documentation]    Where the element is, from the top of the reader.
    [Arguments]    ${id: str}
    ${top: int}=    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="${id}"]');
    ...    return Math.round(e.getBoundingClientRect().top - document.querySelector(".reader").getBoundingClientRect().top);
    RETURN    ${top}

The Place Should Be
    [Documentation]    The element comes to where it was, give or take a line, and stays there.
    [Arguments]    ${id: str}    ${left: int}
    Wait Until Keyword Succeeds    10s    200 ms    The Element Is At    ${id}    ${left}
    Sleep    1s    the grades and the lines of soundness come later
    The Element Is At    ${id}    ${left}

The Element Is At
    [Documentation]    Now.
    [Arguments]    ${id: str}    ${left: int}
    ${top}=    Top Of    ${id}
    Should Be True    abs(${top} - ${left}) <= 40    at ${top}, not at ${left}
