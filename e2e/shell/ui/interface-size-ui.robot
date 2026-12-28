*** Settings ***
Documentation       UI: the interface's size, apart from the hadith's text (Settings «حجم الواجهة», Ctrl+=, Ctrl+- and
...                 Ctrl+0): the menus, the tabs, the lists and the chain tree's names grow with it, the hadith's text
...                 keeps its own size; kept from one start to the next; nothing runs past the window at the largest.
...                 The keys are pressed on the keypad (Ctrl and its + and -): WebKitWebDriver types a character through
...                 the desktop's keyboard layouts, and gives Ctrl+= as Ctrl+0 on an Italian one (= is Shift+0 there);
...                 the keypad's keys are the same on every layout (keys.spec has the others).
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /settings
Suite Teardown      Close The App
Test Setup          Interface At    100
Test Tags           ui    shell


*** Variables ***
${HADITH}       5


*** Test Cases ***
The Keys Size The Interface And Leave The Hadith's Text
    Show Fresh    /node/${HADITH}
    Wait For    viewer-content
    ${text}=    Size Of    css:[data-robotframework-id="viewer-content"] .matn
    ${menu}=    Size Of    css:[data-robotframework-id="nav-books"] span
    Press Keys    None    CTRL+ADD
    Press Keys    None    CTRL+ADD
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    19.2
    ${bigger}=    Size Of    css:[data-robotframework-id="nav-books"] span
    Should Be True    abs(${bigger} - ${menu} * 1.2) < 0.5    the menu is ${bigger} px, from ${menu}
    ${same}=    Size Of    css:[data-robotframework-id="viewer-content"] .matn
    Should Be Equal As Numbers    ${same}    ${text}
    Press Keys    None    CTRL+SUBTRACT
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    17.6
    Press Keys    None    CTRL+0
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    16

The Setting Shows The Size And Its Keys
    Show Fresh    /settings
    Press Keys    css:[data-robotframework-id="settings-ui-size"]    END
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    24
    Text Should Be    settings-ui-size-value    150٪
    ${title}=    Get Element Attribute    css:[data-robotframework-id="settings-ui-size"]    title
    Should Be Equal    ${title}    أكبر: Ctrl+=، أصغر: Ctrl+-، الحجم المعتاد: Ctrl+0
    Press    settings-ui-size-normal
    Wait Until Keyword Succeeds    5s    200 ms    Root Size Should Be    16
    Id Should Be Disabled    settings-ui-size-normal

The Chain Tree's Names Grow With The Interface
    Show Fresh    /chains/${HADITH}
    Wait For    chain-tree-node
    ${zoom}=    Get Element Attribute    css:[data-robotframework-id="chain-tree-zoom"]    data-zoom
    ${small}=    Drawn Height Of    css:[data-robotframework-id="chain-tree-node"]
    Interface At    150
    ${large}=    Drawn Height Of    css:[data-robotframework-id="chain-tree-node"]
    Should Be True    abs(${large} - ${small} * 1.5) < 1    a name is ${large} px high, from ${small}
    ${same}=    Get Element Attribute    css:[data-robotframework-id="chain-tree-zoom"]    data-zoom
    Should Be Equal    ${same}    ${zoom}

Nothing Runs Past The Window At The Largest Size
    Interface At    150
    FOR    ${hash}    IN    /books    /narrators    /search/الصلاة    /node/${HADITH}    /settings
        Show Fresh    ${hash}
        Sleep    1 s    the screen drawn
        ${over}=    Execute Javascript    return document.documentElement.scrollWidth - window.innerWidth
        Should Be True    ${over} <= 1    ${hash} runs ${over} px past the window
    END

The Size Is Kept When The App Starts Again
    Interface At    130
    Close The App
    Open The App On    /settings
    Wait For    settings-ui-size-value
    Root Size Should Be    20.8
    Text Should Be    settings-ui-size-value    130٪
    [Teardown]    Interface At    100


*** Keywords ***
Size Of
    [Documentation]    The font size of the first element the locator finds, in px.
    [Arguments]    ${locator: str}
    ${css}=    Evaluate    $locator.removeprefix("css:")
    ${px}=    Execute Javascript    return parseFloat(getComputedStyle(document.querySelector(arguments[0])).fontSize)
    ...    ARGUMENTS    ${css}
    RETURN    ${px}

Drawn Height Of
    [Documentation]    The height the first element the locator finds is drawn at, in px (after the tree's scale).
    [Arguments]    ${locator: str}
    ${css}=    Evaluate    $locator.removeprefix("css:")
    ${px}=    Execute Javascript    return document.querySelector(arguments[0]).getBoundingClientRect().height
    ...    ARGUMENTS    ${css}
    RETURN    ${px}
