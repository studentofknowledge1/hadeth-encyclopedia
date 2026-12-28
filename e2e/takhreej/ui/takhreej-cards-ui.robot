*** Settings ***
Documentation       UI: a narration of the takhreej read whole in the large card when the pointer rests on it, as a
...                 search's hit is: the wordings of a group compared without a tab opened for each.
...                 On the التخريج screen (its groups and additions) and in the reader's services panel (its lists of
...                 hadith: the takhreej, the shawahed, the compared texts).
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Tags           ui    takhreej


*** Variables ***
${MEMBER}       (//a[@data-robotframework-id="takhreej-member"])
${LINK}         (//a[@data-robotframework-id="services-link"])


*** Test Cases ***
A Narration Of A Group Is Read In The Large Card
    ${ids}=    Api Get    /v1/hadith/numbered?kind=2&token=1&book=1
    Show Fresh    /takhreej/${ids}[0]
    Wait Until Element Is Visible    xpath:${MEMBER}\[2]    timeout=20s
    Rest On    xpath:${MEMBER}\[2]
    The Large Card Reads The Text
    Capture Page Screenshot    takhreej-member-card.png
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card

A Hadith Of The Services Panel's Takhreej Is Read In The Large Card
    ${ids}=    Api Get    /v1/hadith/numbered?kind=2&token=1&book=1
    Show Fresh    /node/${ids}[0]
    Press    services-takhreej
    Wait Until Element Is Visible    xpath:${LINK}\[1]    timeout=20s
    Rest On    xpath:${LINK}\[1]
    The Large Card Reads The Text
    Capture Page Screenshot    services-link-card.png


*** Keywords ***
Rest On
    [Documentation]    The pointer comes from the side menu's toggle (shown, the menu open or folded) onto the element.
    [Arguments]    ${locator: str}
    Mouse Over    css:[data-robotframework-id="nav-toggle"]
    Mouse Over    ${locator}
    Wait For    reference-card

The Large Card Reads The Text
    [Documentation]    The card is the large one, and holds a text.
    ${large}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="reference-card"]').classList.contains('large')
    Should Be True    ${large}
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Not Be Empty

Text Should Not Be Empty
    [Documentation]    The card's text has been read.
    ${text}=    Get Text    css:[data-robotframework-id="reference-card-text"]
    Should Be True    len($text) > 20    the card's text: ${text}
