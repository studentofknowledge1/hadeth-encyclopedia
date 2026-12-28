*** Settings ***
Documentation       UI: «الحكم على الحديث» in the services panel: each
...                 judgment under its scholar, its text and its reference (book, part /
...                 page); resting the pointer on the reference opens its card over the page with the passage marked
...                 in its text; a click opens the book at the passage, marked, in a new tab. Abu Dawud 1 (node 89054):
...                 الدارقطني, «والصحيح حديث المغيرة», «العلل الواردة في الأحاديث النبوية: (7 / 111)».
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/89054
Suite Teardown      Close The App
Test Tags           ui    services


*** Variables ***
${REF}          css:[data-robotframework-id="judgment-saying-ref"][data-node="755060"]
${IN_CARD}      css:[data-robotframework-id="reference-card"] [data-robotframework-id="viewer-passage"]
${AL_ILAL}      العلل الواردة في الأحاديث النبوية


*** Test Cases ***
Abu Dawud 1 Shows Its Judgment With The Scholar And The Reference
    [Documentation]    The judgment of Abu Dawud 1 shows الدارقطني, the text and «العلل الواردة في الأحاديث النبوية
    ...    7/111», as /v1/hadith/89054/judgments/by-scholar gives them.
    Show Grade Of Abu Dawud 1
    Text Should Be    judgment-critic-name    الدارقطني
    Text Should Contain    judgment-saying    والصحيح حديث المغيرة
    ${ref: str}=    Get Text    ${REF}
    Should Be Equal    ${ref}    ${AL_ILAL} 7/111

Resting On The Reference Shows The Passage In Its Book
    [Documentation]    The pointer on the reference opens its card: the book with part and page, and al-Daraqutni's
    ...    entry of «العلل» with the judgment marked and in view in the card's text (screenshots kept of the section
    ...    and of the card, light and dark, in the app's Arabic digits).
    [Setup]    Use Arabic Digits
    Show Grade Of Abu Dawud 1
    Screenshot In Theme    light    judgment-section-light.png
    Screenshot In Theme    dark    judgment-section-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Mouse Over    ${REF}
    Wait For    reference-card
    Text Should Be    reference-card-title    ${AL_ILAL} ٧/١١١
    Wait Until Element Is Visible    ${IN_CARD}    timeout=10s
    ${passage: str}=    Get Text    ${IN_CARD}
    Should Be Equal    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $passage).strip() }}
    ...    والصحيح حديث المغيرة
    Passage Should Be In The Card's View
    Screenshot In Theme    light    judgment-reference-card-light.png
    Screenshot In Theme    dark    judgment-reference-card-dark.png
    [Teardown]    Light Theme And Latin Digits

Clicking The Reference Opens The Book At The Passage
    [Documentation]    A click on the reference opens a new tab on العلل's entry (node 755060) with the judgment's
    ...    passage (its element 75012442) marked and in view; the card is gone.
    Show Grade Of Abu Dawud 1
    ${tabs}=    Count Of Tabs
    Mouse Over    ${REF}
    Wait For    reference-card
    Click Element    ${REF}
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/755060/75012442
    Count Of Tabs Should Be    ${{ $tabs + 1 }}
    Wait For Absent    reference-card
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-passage"]    timeout=10s
    ${passage: str}=    Get Text    css:[data-robotframework-id="viewer-passage"]
    Should Be Equal    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $passage).strip() }}
    ...    والصحيح حديث المغيرة
    Wait Until Keyword Succeeds    10s    300 ms    Passage Should Be In View


*** Keywords ***
Show Grade Of Abu Dawud 1
    [Documentation]    Abu Dawud 1 with «الحكم على الحديث» open in the services panel, its reference in view.
    Show Fresh    /node/89054
    Press    services-grade
    Wait For    judgment-critic
    Wait Until Element Is Visible    ${REF}    timeout=10s
    Execute Javascript    document.querySelector('[data-robotframework-id="judgment-saying-ref"]').scrollIntoView({block: "center"});
