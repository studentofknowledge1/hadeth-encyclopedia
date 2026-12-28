*** Settings ***
Documentation       The line of soundness: what our books say of a hadith, under its text and under a
...                 hit of بحث نصي, at no click, with what it rests on. The hadith «أحب الأسماء إلى الله عبد الله وعبد الرحمن».
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource

Suite Setup         Open The App On    /search
Suite Teardown      Close The App

Test Tags           ui    search


*** Variables ***
${ABU DAWUD}        95777
${TIRMIDHI}         101201
${MUSLIM}           18222
${HAKIM}            52507
${ROUTED}           25968


*** Test Cases ***
A Text Of Muslim Says That It Is In One Of The Two
    Show    /node/${MUSLIM}
    Line Should Be    soundness-text    في صحيح مسلم، أحد الصحيحين

An Origin In Muslim Opens On A Click
    [Documentation]    Abu Dawud 4949: the one judgment on it is on a route («والصحيح عن معتمر»), and is not given as one.
    Show    /node/${ABU DAWUD}
    Line Should Be    soundness-text    أصله بلفظ قريب في صحيح مسلم 2132 · فيه قول: الدارقطني
    Press    soundness-origin-ref
    Line Should Be    soundness-text    في صحيح مسلم، أحد الصحيحين

A Compiler's Ruling Is Given In His Words
    Show    /node/${TIRMIDHI}
    Line Should Be    soundness-ruling    الترمذي: هذا حديث حسن غريب من هذا الوجه

Criticism Among The Sayings Not Shown Is Told
    [Documentation]    الحاكم calls it sound; «منكر» and «ولا يثبت رفع هذا الحديث» are only counted, and the count says that both are.
    Show    /node/${HAKIM}
    Line Should Be    soundness-sayings    وقولان آخران، كلاهما نقد

Sayings That Are All Criticism Are Called So
    [Documentation]    Sunan Ibn Majah 2018: «في بعضها نقد» of seven that all are.
    Show    /node/110696
    Line Should Be    soundness-sayings    فيه 7 أقوال للعلماء، كلها نقد

Criticism Of Another Route Opens That Route At Its Sayings
    [Documentation]    Nobody spoke of this one: a ruling on one route of it is given, and there is criticism on another.
    Show    /node/${ROUTED}
    Line Should Be    soundness-criticised    ونقد على رواية مسند البزار 8646
    Press    soundness-criticised
    Wait Until Element Contains    css:[data-robotframework-id="judgment-saying"]    وهو ضعيف    timeout=10s
    Show The Contents
    Text Of Should Be    viewer-title    مسند البزار

The Other Sayings Open Below The Text
    Show    /node/${ABU DAWUD}
    Wait For    services-kinds
    Press    services-isnad
    Press    soundness-sayings
    Wait Until Element Contains    css:[data-robotframework-id="judgment-saying"]    والصحيح عن معتمر    timeout=10s

A Hit Says It, And Opens At The Sayings
    [Documentation]    In the results a text of the two is marked beside its book, with no line that repeats the name.
    Show Fresh    /search
    Choose The Search    combine=nearest    misspell=${True}
    Search For    احب الاسماء الى الله
    Line Should Be    soundness-book    أحد الصحيحين
    Line Should Be    soundness-hit    أصله بلفظ قريب في صحيح مسلم 2132 · فيه قول: الدارقطني
    Press    soundness-sayings
    Wait For    viewer-screen
    Wait Until Element Contains    css:[data-robotframework-id="judgment-saying"]    والصحيح عن معتمر    timeout=10s
    Element Should Be In View    services-kinds

It Reads In Every Theme
    Show    /node/${TIRMIDHI}
    Wait For    soundness-text
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    soundness-line-${theme}.png
    END


*** Keywords ***
Search For
    [Documentation]    Runs a search on an emptied form and waits for its hits.
    [Arguments]    ${text: str}
    Enter    search-text    ${text}
    Press    search-run
    Wait For    search-hit

Text Of Should Be
    [Documentation]    The first element with the id says exactly this.
    [Arguments]    ${id: str}    ${expected: str}
    ${text: str}=    Text Of    ${id}
    Should Be Equal    ${text}    ${expected}

Line Should Be
    [Documentation]    The first element with the id says exactly this, once it is read.
    [Arguments]    ${id: str}    ${expected: str}
    Wait Until Keyword Succeeds    10s    200 ms    Text Of Should Be    ${id}    ${expected}

Element Should Be In View
    [Documentation]    The top of the element is inside the window.
    [Arguments]    ${id: str}
    ${top: float}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="${id}"]').getBoundingClientRect().top / innerHeight;
    Should Be True    0 <= ${top} < 1
