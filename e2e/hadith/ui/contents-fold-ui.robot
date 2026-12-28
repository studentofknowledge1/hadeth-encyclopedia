*** Settings ***
Documentation       UI: the contents («الفهرس») beside the text of a book. They
...                 are shown in a book opened to be read and folded for a text reached from elsewhere; they fold once
...                 the person works in the text, never by a click in them, and the text takes their width. The line
...                 clicked stays at its height, and the click does what it does. A name rested on folds nothing.
Library             ../../resources/libraries/Pointer.py
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Teardown       Set Window Size    ${WIDTH}    ${HEIGHT}
Test Tags           ui    hadith


*** Variables ***
${WIDTH: int}           ${1280}
${HEIGHT: int}          ${820}
${CONTENTS: str}        css:[data-robotframework-id="viewer-tree"]
${BUTTON: str}          css:[data-robotframework-id="viewer-toggle-tree"]
${TEXT: str}            [data-robotframework-id="viewer-content"]
# صحيح البخاري ٤١٤١ (الإفك): a long text, so that its lines change with its width
${LONG: str}            4141


*** Test Cases ***
A Book Opened To Read Shows Its Contents Until The Person Works In The Text
    Open The Long Hadith From The Books
    Click Element    ${CONTENTS} [data-robotframework-id="viewer-tree-fold"]
    Contents Should Stay
    Click Element    css:[data-robotframework-id="viewer-jump-page"]
    Execute Javascript    document.querySelector(".reader").scrollTop = 200
    Mouse Over    css:[data-robotframework-id="viewer-page"]
    Contents Should Stay
    Click Element    css:[data-robotframework-id="viewer-jump-hadith"]
    VAR    ${pill: str}=    css:[data-robotframework-id="services-kinds"] [role="tab"]:nth-child(3)
    Scroll To The Middle    ${pill}
    ${before}=    Top Of    ${pill}
    Click Element    ${pill}
    Contents Should Fold
    Element Attribute Value Should Be    ${pill}    aria-selected    true
    Should Stand At    ${pill}    ${before}
    Click Element    css:[data-robotframework-id="viewer-next"]
    Sleep    1 s    the next hadith shown
    Element Should Not Be Visible    ${CONTENTS}

The Text Takes All The Width Of The Contents Folded
    [Documentation]    The page of the text was 992 px at most: in a wide window it was as wide with the contents or
    ...    without them.
    FOR    ${width}    IN    1280    1920
        Set Window Size    ${width}    ${HEIGHT}
        Open The Long Hadith From The Books
        ${beside}=    Width Of    .viewer .tree
        ${shown}=    Width Of    .viewer .page
        Click Element    ${BUTTON}
        Contents Should Fold
        ${folded}=    Width Of    .viewer .page
        Should Be True    ${folded} - ${shown} >= ${beside}    at ${width}: ${shown} px, then ${folded}
        ${services}=    Width Of    .viewer .services
        Should Be Equal As Numbers    ${services}    ${folded}
        ${over}=    Execute Javascript    return document.documentElement.scrollWidth - window.innerWidth
        Should Be True    ${over} <= 0
        Screenshot In Theme    light    contents-folded-${width}.png
        Click Element    ${BUTTON}
        Wait Until Element Is Visible    ${CONTENTS}    timeout=5s
    END

A Text Reached From Elsewhere Has Them Folded, And At Its Place When Shown
    Show    /search
    Input Text    css:[data-robotframework-id="search-text"]    إنما الأعمال بالنيات
    Press Keys    css:[data-robotframework-id="search-text"]    RETURN
    Wait For    search-hit
    Click Element    css:[data-robotframework-id="search-hit"]
    Wait For    viewer-content
    Sleep    1.5 s    the contents built
    Element Should Not Be Visible    ${CONTENTS}
    Click Element    ${BUTTON}
    Wait Until Element Is Visible    ${CONTENTS}    timeout=5s
    Wait Until Keyword Succeeds    5s    200 ms    The Row Of The Text Should Be In View
    Execute Javascript    document.querySelector('[data-robotframework-id="viewer-tree"]').scrollTop = 0
    Click Element    ${BUTTON}
    Click Element    ${BUTTON}
    Wait Until Keyword Succeeds    5s    200 ms    The Row Of The Text Should Be In View

A Name Rested On Stays Under The Pointer, And The Click Opens Him
    [Documentation]    The contents folded as his card opened, the names moved under the pointer,
    ...    and a click a few px further opened another narrator than the one read of.
    Open A Hadith From The Books    3    9
    VAR    ${name: str}=    css:${TEXT} a.who[href="#/narrator/5917"]
    Name Rested On Should Open    ${name}    5917
    Open A Hadith From The Books    1    ${LONG}
    ${name}=    A Name On One Line
    ${href}=    Get Element Attribute    ${name}    href
    Name Rested On Should Open    ${name}    ${{ $href.rsplit("/", 1)[1] }}

A Word Clicked Keeps Its Line, With Its Explanation Beside It
    Open The Long Hadith From The Books
    VAR    ${word: str}=    css:${TEXT} .term
    ${before}=    Top Of    ${word}
    Click Element    ${word}
    Contents Should Fold
    Should Stand At    ${word}    ${before}
    ${apart}=    Execute Javascript
    ...    const pop = document.querySelector(":popover-open").getBoundingClientRect();
    ...    const word = document.querySelector('${TEXT} .term').getBoundingClientRect();
    ...    return Math.min(Math.abs(pop.top - word.bottom), Math.abs(word.top - pop.bottom));
    Should Be True    ${apart} < 10    the explanation is ${apart} px from its word
    Press Keys    None    ESCAPE

A Word Is Selected By A Double Click Before They Fold
    Open The Long Hadith From The Books
    Double Click Element    css:${TEXT} .sigha
    ${selected}=    Execute Javascript    return getSelection().toString().trim()
    ${word}=    Execute Javascript    return document.querySelector('${TEXT} .sigha').textContent.trim()
    Contents Should Fold
    Should Not Be Empty    ${selected}
    Should Contain    ${word}    ${selected}

The Hits Of The Search In The Book Fold With Them, And «النتائج» Brings Them Back
    Open The Long Hadith From The Books
    Enter    viewer-search    الإفك
    Press Keys    css:[data-robotframework-id="viewer-search"]    RETURN
    Wait For    viewer-search-hit
    Click Element    css:[data-robotframework-id="viewer-search-hit"]
    Wait For    results-list
    Element Should Be Visible    css:[data-robotframework-id="viewer-search-results"]
    Click Element    css:[data-robotframework-id="viewer-bigger"]
    Wait Until Element Is Not Visible    css:[data-robotframework-id="viewer-search-results"]    timeout=5s
    Click Element    css:[data-robotframework-id="viewer-smaller"]
    Click Element    css:[data-robotframework-id="results-list"]
    Sleep    0.8 s    the time of a fold
    Element Should Be Visible    css:[data-robotframework-id="viewer-search-results"]


*** Keywords ***
Open The Long Hadith From The Books
    [Documentation]    The long hadith of صحيح البخاري.
    Open A Hadith From The Books    1    ${LONG}

Open A Hadith From The Books
    [Documentation]    A book opened from the books' screen, in a tab of its own, and its hadith by its number.
    [Arguments]    ${book: int}    ${number: str}
    Press Keys    None    CTRL+0
    Execute Javascript    document.querySelector('[data-robotframework-id="tabs-close-all"]')?.click()
    Show Fresh    /books
    Wait Until Element Is Visible    css:a[href="#/book/${book}"]    timeout=15s
    Click Element    css:a[href="#/book/${book}"]
    Wait For    viewer-jump
    Enter    viewer-jump    ${number}
    Press Keys    css:[data-robotframework-id="viewer-jump"]    RETURN
    Wait Until Keyword Succeeds    15s    200 ms    Text Should Contain    viewer-number    ${number}
    Wait Until Element Is Visible    css:[data-robotframework-id="services-content"]    timeout=15s
    Sleep    0.5 s    the grades beside the names
    Element Should Be Visible    ${CONTENTS}

Contents Should Stay
    [Documentation]    The contents are shown, and still so once a fold would have come.
    Sleep    0.8 s    the time of a fold
    Element Should Be Visible    ${CONTENTS}

Contents Should Fold
    [Documentation]    The contents fold.
    Wait Until Element Is Not Visible    ${CONTENTS}    timeout=5s

Scroll To The Middle
    [Documentation]    The element in the middle of the view.
    [Arguments]    ${element: str}
    ${found}=    Get WebElement    ${element}
    Execute Javascript    arguments[0].scrollIntoView({ block: "center" })    ARGUMENTS    ${found}
    Sleep    0.5 s    the scroll at rest

Top Of
    [Documentation]    Where the element stands in the window, in px from its top.
    [Arguments]    ${element: str}
    ${found}=    Get WebElement    ${element}
    ${top}=    Execute Javascript    return arguments[0].getBoundingClientRect().top    ARGUMENTS    ${found}
    RETURN    ${top}

Should Stand At
    [Documentation]    The element stands where it stood, to a pixel or two.
    [Arguments]    ${element: str}    ${top: float}
    ${now}=    Top Of    ${element}
    Should Be True    abs(${now} - ${top}) <= 2    it went from ${top} to ${now}

Width Of
    [Documentation]    The width of the element, in px.
    [Arguments]    ${css: str}
    ${px}=    Execute Javascript    return document.querySelector('${css}').getBoundingClientRect().width
    RETURN    ${px}

The Row Of The Text Should Be In View
    [Documentation]    The row of the text shown is within the contents' view.
    ${seen}=    Execute Javascript
    ...    const box = document.querySelector('[data-robotframework-id="viewer-tree"]');
    ...    const row = box.querySelector(".row.chosen")?.getBoundingClientRect(), b = box.getBoundingClientRect();
    ...    return row !== undefined && row.height > 0 && row.top >= b.top - 1 && row.bottom <= b.bottom + 1;
    Should Be True    ${seen}

A Name On One Line
    [Documentation]    The locator of a narrator's name of the chain, past the first ones, drawn on one line.
    ${id}=    Execute Javascript
    ...    return [...document.querySelectorAll('${TEXT} .who')].slice(3)
    ...    .find((n) => n.getClientRects().length === 1).dataset.robotframeworkId;
    RETURN    css:${TEXT} [data-robotframework-id="${id}"]

Name Rested On Should Open
    [Documentation]    The pointer at rest on the name: his card opens and nothing moves; six px further, still on the
    ...    name, a click opens him.
    [Arguments]    ${name: str}    ${id: str}
    ${before}=    Place Of    ${name}
    Mouse Over    ${name}
    Wait For    narrator-card
    Sleep    0.8 s    the time of a fold
    Element Attribute Value Should Be    css:[data-robotframework-id="narrator-card"]    data-narrator    ${id}
    ${after}=    Place Of    ${name}
    Should Be Equal    ${after}    ${before}
    Element Should Be Visible    ${CONTENTS}
    Move The Pointer    6    click=${True}
    Wait For    narrator-fields
    Location Hash Should Be    \#/narrator/${id}

Place Of
    [Documentation]    Where the element stands in the window, in px.
    [Arguments]    ${element: str}
    ${found}=    Get WebElement    ${element}
    ${place}=    Execute Javascript
    ...    const r = arguments[0].getBoundingClientRect(); return [Math.round(r.left), Math.round(r.top)]
    ...    ARGUMENTS    ${found}
    RETURN    ${place}
