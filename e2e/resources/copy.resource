*** Settings ***
Documentation       Keywords of the button «انسخ» (CopyMenu.vue). The clipboard's writer is recorded, not called: the
...                 desktop's clipboard is the user's.
Resource            ui.resource


*** Keywords ***
Record The Clipboard
    [Documentation]    What is copied from now on goes to window.__copied, and not to the desktop.
    Execute Javascript
    ...    window.__copied = null;
    ...    Object.defineProperty(navigator, "clipboard", { configurable: true,
    ...    value: { writeText: (t) => { window.__copied = t; return Promise.resolve(); } } });

Open The Menu
    [Documentation]    The menu of the button with the given id, open. The pointer comes to it from where it opens no
    ...    card: by two steps, as one to where the driver thinks it is already would be none.
    [Arguments]    ${button: str}
    Wait For    ${button}
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="${button}"]').scrollIntoView({block: "center"});
    Mouse Over    css:[data-robotframework-id="top-search"]
    Mouse Over    css:[data-robotframework-id="nav-toggle"]
    Sleep    400ms    the page is still    # robocop: off=KW01
    Press    ${button}
    Wait For    ${button}-menu

Copied By
    [Documentation]    What a choice of the button (text, matn, takhreej) puts in the clipboard, without vowel marks;
    ...    the menu closes at once and the button tells what was copied.
    [Arguments]    ${button: str}    ${choice: str}    ${told: str}
    Wait For    ${button}
    Record The Clipboard
    Open The Menu    ${button}
    Click Element    css:[data-robotframework-id="${button}-${choice}"]
    Wait Until Keyword Succeeds    5s    100 ms    Text Should Be    ${button}-said    ${told}
    Page Should Not Contain Element    css:[data-robotframework-id="${button}-menu"]
    ${text: str}=    Execute Javascript    return window.__copied
    RETURN    ${{ __import__("re").sub("[\u064b-\u0652]", "", $text) }}

First Choice Of
    [Documentation]    The id of the choice under the keyboard as the menu of the button opens; it is closed again.
    [Arguments]    ${button: str}
    Open The Menu    ${button}
    ${id: str}=    Execute Javascript    return document.activeElement.dataset.robotframeworkId
    Press Keys    None    ESCAPE
    Wait For Absent    ${button}-menu
    RETURN    ${id}

Focus Should Be On
    [Documentation]    The keyboard is on the element with the given id.
    [Arguments]    ${id: str}
    ${at: str}=    Execute Javascript
    ...    return document.activeElement.dataset.robotframeworkId
    ...    ?? document.activeElement.tagName
    Should Be Equal    ${at}    ${id}

The Takhreej Should Be
    [Documentation]    The text is a line that says which hadith, an empty line, then a line for each narration
    ...    talib-cli gives, in its order: the author, his book, the part and the page, the number when it has one. Those
    ...    worded otherwise come after the others, under a line that counts them.
    [Arguments]    ${text: str}    ${hadith: str}
    ${all: list}=    Api Get    /v1/hadith/${hadith}/takhreej
    ${lines: list}=    Split To Lines    ${text}
    Should Start With    ${lines}[0]    تخريج حديث
    Should Be Empty    ${lines}[1]
    VAR    ${same: list}=    ${{ [n for n in $all if n["same_words"] is not False] }}
    VAR    ${others: list}=    ${{ [n for n in $all if n["same_words"] is False] }}
    ${expected: list}=    Lines Of Narrations    ${same}
    IF    $others    Those Worded Otherwise Should Be    ${{ $lines[len($same) + 2:] }}    ${others}
    Should Be Equal    ${{ $lines[2:len($same) + 2] }}    ${expected}
    Should Be True    $others or len($lines) == len($same) + 2

Those Worded Otherwise Should Be
    [Documentation]    The last part of a copied takhreej: an empty line, the line that counts them, an empty line, then
    ...    a line for each.
    [Arguments]    ${lines: list}    ${others: list}
    Should Be Empty    ${lines}[0]
    Should Start With    ${lines}[1]    ومنها
    Should End With    ${lines}[1]    بلفظ مختلف قليلا أو كثيرا، أو لم يذكر:
    Should Be Empty    ${lines}[2]
    ${expected: list}=    Lines Of Narrations    ${others}
    Should Be Equal    ${lines}[3:]    ${expected}

Lines Of Narrations
    [Documentation]    Narrations of the API as a takhreej cites them, a line each.
    [Arguments]    ${all: list}
    ${lines: list}=    Evaluate
    ...    [f"{n['author']} في «{n['cited_as']}» ({n['part']}/{n['page']})" for n in $all]
    ${lines: list}=    Evaluate
    ...    [line + (f" برقم ({n['number']})" if n["number"] else "") for line, n in zip($lines, $all)]
    RETURN    ${lines}
