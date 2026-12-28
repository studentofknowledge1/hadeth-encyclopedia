*** Settings ***
Documentation       UI: the reader names the kind of the hadith at its head, beside its book: raised to the
...                 Prophet, and in his words, his act or his description; or of a Companion, of a Follower. A text that
...                 is given no kind has none.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Template       The Kind Should Be
Test Tags           ui    hadith


*** Variables ***
${RAISED}       حديث مرفوع للنبي صلى الله عليه وسلم


*** Test Cases ***    HADITH    KIND
Sahih al-Bukhari 1    5    ${RAISED} · سنة قولية
Sahih al-Bukhari 7    11    ${RAISED} · سنة وصفية
Sahih Muslim 1218    15048    ${RAISED} · سنة فعلية
Sunan Abi Dawud 2369    92207    ${RAISED} · سنة قولية
Jami al-Tirmidhi 3163    101673    ${RAISED} · سنة قولية
A Hadith Of What The Prophet Let Be    131006    ${RAISED} · سنة تقريرية
A Hadith Qudsi    330510    حديث قدسي
A Companion's Words That Count As Raised    20623    حديث له حكم الرفع
A Companion's    102941    حديث موقوف
A Follower's    102921    حديث مقطوع
A Text Of Two Hadiths, Each Of Its Kind    299417    ${RAISED} · سنة قولية · سنة وصفية
A Text With No Kind    4    ${EMPTY}
The Kind In The Three Themes
    [Documentation]    Screenshots of the reader's head, light, dark and calm, in the app's Arabic digits.
    [Setup]    Use Arabic Digits
    [Template]    NONE
    Show Fresh    /node/5
    Wait For    viewer-kind
    Screenshot In Theme    light    hadith-kind-light.png
    Screenshot In Theme    dark    hadith-kind-dark.png
    Screenshot In Theme    calm    hadith-kind-calm.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
The Kind Should Be
    [Documentation]    The reader's head names the hadith's kind, or has none.
    [Arguments]    ${hadith: str}    ${kind: str}
    Show Fresh    /node/${hadith}
    Wait For    viewer-content
    IF    $kind == ""
        Count Should Be    viewer-kind    0
    ELSE
        Wait For    viewer-kind
        ${shown: str}=    Text Of    viewer-kind
        Should Be Equal    ${shown}    ${kind}
    END
