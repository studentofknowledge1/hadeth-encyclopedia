*** Settings ***
Documentation       UI: «السابق» and «التالي» stand at one place whatever the length of the text:
...                 over the text and out of what scrolls, so that one reads on with the pointer still, turning the
...                 wheel and clicking.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/${LONG}
Suite Teardown      Close The App
Test Setup          Show Fresh    /node/${LONG}
Test Tags           ui    hadith


*** Variables ***
# صحيح البخاري 4141, the slander of عائشة: 18,221 letters between two of some 1,500
${LONG}         6307
# the first text of صحيح البخاري
${FIRST}        4


*** Test Cases ***
Next Stands At One Place From A Hadith To The Next
    [Documentation]    Twelve hadiths of صحيح البخاري, short and very long, each gone to by a click at the point of the
    ...    first; each starts at its top.
    Show Fresh    /node/6302
    Wait For    viewer-next
    ${place}=    Place Of The Pair
    FOR    ${_}    IN RANGE    12
        Click At The Point Of Next    ${place}
        Pair Should Stand At    ${place}
        Scroll Of The Reader Should Be    0
    END

A Button That Is Off Keeps The Place
    [Documentation]    Nothing is before the first text of the book: «السابق» is off, and both stand where they stood.
    ${place}=    Place Of The Pair
    Show Fresh    /node/${FIRST}
    Wait For    viewer-next
    Element Should Be Disabled    css:[data-robotframework-id="viewer-previous"]
    Pair Should Stand At    ${place}

The Text Scrolls Under The Pair
    [Documentation]    The wheel with the pointer on «التالي», then a key after a click on it, move the text and not
    ...    the pair.
    ${place}=    Place Of The Pair
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="viewer-next"]').dispatchEvent(new WheelEvent("wheel", {deltaY: 300, bubbles: true}));
    Wait Until Keyword Succeeds    5s    200 ms    Scroll Of The Reader Should Be    300
    Pair Should Stand At    ${place}
    Press    viewer-previous
    Wait Until Keyword Succeeds    5s    200 ms    Scroll Of The Reader Should Be    0
    # back to the long one, which has what to scroll before its services come
    Press    viewer-next
    Wait Until Keyword Succeeds    5s    200 ms    Text Should Contain    viewer-number    4141
    Press Keys    None    PAGE_DOWN
    Wait Until Keyword Succeeds    5s    200 ms    Reader Should Be Scrolled

The Page Is In The Bar And On The Printed Card
    [Documentation]    The part and the page stand before the pair; the card, which alone is printed, keeps them.
    ${page}=    Text Of    viewer-page
    ${card}=    Get Element Attribute    css:.page.card .print-only    textContent
    Should Contain    ${card}    ${page}


*** Keywords ***
Place Of The Pair
    [Documentation]    Where «التالي» and «السابق» stand in the window, in pixels.
    ${place}=    Execute Javascript
    ...    return ["next", "previous"].flatMap((b) => { const r =
    ...    document.querySelector(`[data-robotframework-id="viewer-\${b}"]`).getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; });
    RETURN    ${place}

Pair Should Stand At
    [Documentation]    The two buttons stand at that place, to the pixel.
    [Arguments]    ${place: list}
    ${now}=    Place Of The Pair
    Should Be Equal    ${now}    ${place}

Click At The Point Of Next
    [Documentation]    A click on what is at the middle of that place of «التالي», and the next text is shown.
    [Arguments]    ${place: list}
    ${text}=    Execute Javascript
    ...    const text = document.querySelector('[data-robotframework-id="viewer-content"]').textContent;
    ...    document.elementFromPoint(arguments[0], arguments[1]).click(); return text;
    ...    ARGUMENTS    ${{ $place[0] + $place[2] / 2 }}    ${{ $place[1] + $place[3] / 2 }}
    Wait Until Keyword Succeeds    10s    100 ms    Text Should Be Another Than    ${text}

Text Should Be Another Than
    [Documentation]    The reader shows another text than this one.
    [Arguments]    ${text: str}
    ${now}=    Get Element Attribute    css:[data-robotframework-id="viewer-content"]    textContent
    Should Not Be Equal    ${now}    ${text}

Scroll Of The Reader Should Be
    [Documentation]    The text is scrolled by so many pixels.
    [Arguments]    ${top: int}
    ${now: int}=    Execute Javascript    return Math.round(document.querySelector(".reader").scrollTop)
    Should Be Equal As Integers    ${now}    ${top}

Reader Should Be Scrolled
    [Documentation]    The text is not at its top.
    ${now: int}=    Execute Javascript    return Math.round(document.querySelector(".reader").scrollTop)
    Should Be True    ${now} > 100
