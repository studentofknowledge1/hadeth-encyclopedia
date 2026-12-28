*** Settings ***
Documentation       Keywords of the narrator's sayings in the window («أقوال العلماء», «تصنيفات خاصة»): the tabs'
...                 counts, the tab bar, and the saying's passage a reference opens in the viewer, marked and in view;
...                 a screenshot in a theme, for the narrator screen's suites; a reference's card on hover and its
...                 click, for every suite with references.
Resource            ui.resource


*** Variables ***
${CARD_PASSAGE: str}    css:[data-robotframework-id="reference-card"] [data-robotframework-id="viewer-passage"]


*** Keywords ***
Count Of Tabs
    [Documentation]    How many tabs the tab bar shows.
    ${n: int}=    Execute Javascript    return document.querySelectorAll('.tabbar [role="tab"]').length;
    RETURN    ${n}

Passage Should Be In View
    [Documentation]    The marked passage is within the window's height.
    ${in: bool}=    Execute Javascript
    ...    const r = document.querySelector('[data-robotframework-id="viewer-passage"]').getBoundingClientRect();
    ...    return r.top >= 0 && r.bottom <= window.innerHeight;
    Should Be True    ${in}    the passage is not in view

Passage Should Be Marked
    [Documentation]    The passage has its own background and underline, unlike the text round it, in the theme shown.
    ${look: list}=    Execute Javascript
    ...    const p = document.querySelector('[data-robotframework-id="viewer-passage"]');
    ...    const s = getComputedStyle(p);
    ...    return [s.backgroundColor, getComputedStyle(p.parentElement).backgroundColor, s.boxShadow];
    Should Not Be Equal    ${look}[0]    ${look}[1]    the passage's background is the text's
    Should Not Be Equal    ${look}[0]    rgba(0, 0, 0, 0)
    Should Not Be Equal    ${look}[2]    none

Count Of Tabs Should Be
    [Documentation]    The tab bar shows so many tabs.
    [Arguments]    ${expected: int}
    ${n: int}=    Count Of Tabs
    Should Be Equal As Integers    ${n}    ${expected}

Passage Should Be Marked In Light And Dark
    [Documentation]    The passage is marked in the light theme and in the dark one (a screenshot of each kept).
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Passage Should Be Marked
    Capture Page Screenshot    viewer-passage-light.png
    Execute Javascript    document.documentElement.dataset.theme = "dark"
    Passage Should Be Marked
    Capture Page Screenshot    viewer-passage-dark.png

Tab Should Count
    [Documentation]    The tab has the label and shows the number (its digits, the separators of thousands left out).
    [Arguments]    ${id: str}    ${label: str}    ${expected: int}
    ${text: str}=    Text Of    ${id}
    Should Start With    ${text}    ${label}
    Should Be Equal As Strings    ${{ "".join(c for c in $text if c.isdigit()) }}    ${expected}

Light Theme And Latin Digits
    [Documentation]    Back to the suites' look: the light theme and the Latin digits.
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Use Latin Digits

Screenshot In Theme
    [Documentation]    Shows the theme and keeps a screenshot once it is drawn (two frames and a moment later: a
    ...    screenshot taken at once can show the theme before).
    [Arguments]    ${theme: str}    ${file: str}
    Execute Javascript    document.documentElement.dataset.theme = "${theme}"
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done, 300)));
    Capture Page Screenshot    ${file}

Show The Card
    [Documentation]    The hadith open, the pointer resting on the narrator's name in its text: his card.
    [Arguments]    ${narrator: str}    ${hadith: str}
    Show Fresh    /node/${hadith}
    VAR    ${name: str}=    css:[data-robotframework-id="viewer-content"] a[href="#/narrator/${narrator}"]
    Wait Until Page Contains Element    ${name}    timeout=20s
    ${el: object}=    Get WebElement    ${name}
    Execute Javascript    arguments[0].scrollIntoView({block: "center"});    ARGUMENTS    ${el}
    Mouse Over    css:[data-robotframework-id="top-search"]
    Mouse Over    ${name}
    Wait For    narrator-card-name

Reference Card Should Show
    [Documentation]    Resting the pointer on the reference (a locator) opens its card over the page
    ...    (ReferenceCard.vue): the citation as its title and, when one is given, the passage marked in the card's text
    ...    and in the card's view, starting with the words given (vowel marks and joiners left out of the
    ...    comparison); with none, the text read.
    [Arguments]    ${ref: str}    ${title: str}    ${passage: str}=${EMPTY}
    ${el: object}=    Get WebElement    ${ref}
    Execute Javascript    arguments[0].scrollIntoView({block: "center"});    ARGUMENTS    ${el}
    Mouse Over    ${ref}
    Wait For    reference-card
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    reference-card-title    ${title}
    IF    $passage
        Wait Until Element Is Visible    ${CARD_PASSAGE}    timeout=10s
        ${shown: str}=    Get Text    ${CARD_PASSAGE}
        Should Start With    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $shown).strip() }}
        ...    ${passage}
        Passage Should Be In The Card's View
    ELSE
        Wait Until Element Is Visible    css:[data-robotframework-id="reference-card-text"] .text    timeout=10s
    END

Passage Should Be In The Card's View
    [Documentation]    The marked passage is within the card's text as it is scrolled; one taller than the card's
    ...    text starts at its top (a few pixels under it). To the pixel: the card scrolls by whole ones.
    ${in: bool}=    Execute Javascript
    ...    const b = document.querySelector('[data-robotframework-id="reference-card-text"]');
    ...    const p = document.querySelector('[data-robotframework-id="reference-card"] .passage');
    ...    const [rb, rp] = [b.getBoundingClientRect(), p.getBoundingClientRect()];
    ...    if (rp.height > rb.height) return rp.top >= rb.top && rp.top <= rb.top + 16;
    ...    return rp.top >= rb.top - 1 && rp.bottom <= rb.bottom + 1;
    Should Be True    ${in}    the passage is not in the card's view

A Click On The Reference Opens A Tab At
    [Documentation]    A click on the reference (a locator) opens a new tab at the address (`#/node/…`); its card is
    ...    gone; with a passage given (its first words), it is marked there and in view.
    [Arguments]    ${ref: str}    ${hash: str}    ${passage: str}=${EMPTY}
    ${tabs: int}=    Count Of Tabs
    Click Element    ${ref}
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    ${hash}
    Count Of Tabs Should Be    ${{ $tabs + 1 }}
    Wait For Absent    reference-card
    IF    $passage
        Wait Until Element Is Visible    css:[data-robotframework-id="viewer-passage"]    timeout=10s
        ${shown: str}=    Get Text    css:[data-robotframework-id="viewer-passage"]
        Should Start With    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $shown).strip() }}
        ...    ${passage}
        Wait Until Keyword Succeeds    10s    300 ms    Passage Should Be In View
    END
