*** Settings ***
Documentation       UI: the large card of a hit in a small window with a large interface, 1024x600 at 150%: it opened at
...                 every stop of a scroll over the results and hid most of the window. What the scroll brought under
...                 the pointer has its card once the pointer moves, and the card takes half the window at most.
Library             ../../resources/libraries/Pointer.py
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App In A Small Window
Suite Teardown      Run Keywords    Interface At    100    AND    Close The App
Test Tags           ui    search


*** Variables ***
${HIT: str}     css:[data-robotframework-id="search-hit"]
${CARD: str}    css:[data-robotframework-id="reference-card"]


*** Test Cases ***
A Scroll That Stops Over A Hit Opens No Card Until The Pointer Moves
    Rest The Pointer At    500    300
    # each turn unlike the one before: the driver takes the same again for no turn at all
    FOR    ${by}    IN    400    300    310    320    330    340    350
        Turn The Wheel    ${by}    500    300
        Sleep    0.9 s    the scroll at rest, and a card has the time to open
        Count Should Be    reference-card    0
        ${on: int}=    Get Element Count    ${HIT}:hover
        IF    ${on} and ${by} >= 320    BREAK
    END
    The Pointer Should Rest On A Hit Without Its Card
    Move The Pointer    8
    Wait Until Element Is Visible    ${CARD}    timeout=5s

The Card Takes Half The Window At Most And Never Covers Its Hit
    Execute Javascript    document.querySelector(".content").scrollTop = 0
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    ${HIT}
    Wait Until Element Is Visible    ${CARD}    timeout=5s
    ${at}=    Execute Javascript
    ...    const c = document.querySelector('[data-robotframework-id="reference-card"]').getBoundingClientRect();
    ...    const h = document.querySelector('[data-robotframework-id="search-hit"]:hover').getBoundingClientRect();
    ...    return { height: c.height / window.innerHeight, over: Math.min(c.bottom, h.bottom) - Math.max(c.top, h.top) };
    Should Be True    ${at}[height] <= 0.51    the card takes ${at}[height] of the window
    Should Be True    ${at}[over] <= 0    the card covers its hit
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    search-hit-card-small-${theme}.png
    END


*** Keywords ***
Open The App In A Small Window
    [Documentation]    1024x600, the interface at 150%, and the hits of a common word.
    Open The App On    /search
    Set Window Size    1024    600
    Interface At    150
    Show Fresh    /search
    Choose The Search
    Close The Search Options
    Enter    search-text    الصلاة
    Press    search-run
    Wait Until Page Contains Element    ${HIT}    timeout=20s
