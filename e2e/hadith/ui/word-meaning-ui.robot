*** Settings ***
Documentation       UI: the meaning of a rare word that the text does not mark: «معناها في المعجم»
...                 in the menu of the right click on it, and what معجم الغريب says beside the word, as for a word the
...                 text marks. A word the lexicon does not have is said so.
Library             ../../resources/libraries/Pointer.py
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Tags           ui    hadith


*** Variables ***
${TEXT: str}        [data-robotframework-id="viewer-content"]
${MEANING: str}     css:[data-robotframework-id="context-menu-meaning"]
${EXPLAINED: str}   css:.term-pop:popover-open
# سنن أبي داود: «لا يدخل الجنة الجواظ ولا الجعظري»
${JAWWAZ: int}      ${95568}


*** Test Cases ***
A Word Is Explained In The Card Of A Result Too
    [Documentation]    The menu stands beside the card, which stays while it is open. First: the driver does not let go
    ...    of the right button, and nothing is typed after it.
    Show Fresh    /search
    # an earlier suite may have left other options, and other texts come first
    Choose The Search    combine=nearest    misspell=${True}
    Close The Search Options
    Enter    search-text    الجواظ ولا الجعظري
    Press    search-run
    Wait Until Page Contains Element    css:[data-robotframework-id="search-hit"]    timeout=20s
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    css:[data-robotframework-id="search-hit"]
    Wait Until Element Is Visible    css:[data-robotframework-id="reference-card-text"] mark    timeout=10s
    Press Right Button On Word    الجعظري    [data-robotframework-id="reference-card-text"]
    Wait Until Element Is Visible    ${MEANING}    timeout=5s
    Sleep    0.5 s    the time a card left by the pointer closes in
    Click Element    ${MEANING}
    The Lexicon Should Explain It

A Rare Word The Text Does Not Mark Is Explained From The Menu
    Show    /node/${JAWWAZ}
    Wait For    viewer-content
    Press Right Button On Word    الجعظري    ${TEXT}
    Wait Until Element Is Visible    ${MEANING}    timeout=5s
    Element Should Contain    ${MEANING}    معناها في المعجم
    Capture Page Screenshot    word-meaning-menu.png
    Click Element    ${MEANING}
    The Lexicon Should Explain It
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    word-meaning-${theme}.png
    END
    Press Keys    None    ESCAPE

A Word The Lexicon Does Not Have Is Said So
    Show    /node/${JAWWAZ}
    Wait For    viewer-content
    Press Right Button On Word    يدخل    ${TEXT}
    Wait Until Element Is Visible    ${MEANING}    timeout=5s
    Element Should Contain    ${MEANING}    في معجم الغريب
    Element Should Be Disabled    ${MEANING}
    Press Keys    None    ESCAPE


*** Keywords ***
The Lexicon Should Explain It
    [Documentation]    The words of النهاية on «جعظري» stand beside it, with their place in the book.
    Wait Until Element Contains    ${EXPLAINED}    النهاية في غريب الحديث والأثر    timeout=5s
    ${said: str}=    Get Text    ${EXPLAINED}
    Should Contain    ${{ re.sub("[^\\u0621-\\u064a ]", "", $said) }}    الفظ الغليظ المتكبر
