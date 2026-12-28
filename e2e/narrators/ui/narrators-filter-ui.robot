*** Settings ***
Documentation       UI: the filter of the narrators' list. «سليمان بن زياد» listed «زياد بن سليم ،
...                 ويقال : ابن سليمان…» first; opening a narrator from the names found lost them; the box emptied must go
...                 back to where the list starts. «الشعبي» found «غير الشعبي» and not al-Sha'bi:
...                 a narrator is found by the name he is known by and by what the chains call him.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Setup          Show Fresh    /narrators
Test Tags           ui    narrators


*** Variables ***
${PHRASE}       سليمان بن زياد
${SECOND}       (//a[@data-robotframework-id="narrators-row"])[2]


*** Test Cases ***
What Was Typed Comes First
    [Documentation]    The names holding what was typed as it was typed come first (the whole name, the likeliest of
    ...    three first, then those starting with it), the names holding its words apart after them.
    ${found}=    Find The Phrase
    Should Be Equal    ${found}[0]    سليمان بن زياد الصوراني
    FOR    ${name}    IN    @{found}[:5]
        Should Match Regexp    ${name}    ^${PHRASE}
    END
    ${apart}=    Evaluate    [i for i, n in enumerate($found) if 'زياد بن سليم' in n][0]
    Should Be True    ${apart} >= 6    the words apart come after the phrase and the words in order
    Capture Page Screenshot    narrators-phrase-first.png

A Narrator Is Found By The Name He Is Known By
    [Documentation]    Each typed as the books say him, the man himself first, though his lineage has nothing of it:
    ...    «ابن شهاب» is only in the forms the chains call al-Zuhri by. «غير الشعبي» comes after every narrator.
    [Template]    First Found Should Be
    الشعبي    3071    الشعبي
    الأعمش    2638    الأعمش
    الزهري    5917    الزهري
    ابن شهاب    5917    الزهري
    أبو هريرة    3320    أبو هريرة الدوسي
    عامر بن شراحيل    3071    الشعبي

The Names Found Stay With The Narrator Opened And Back
    [Documentation]    A narrator opened from the names found keeps the box, the names and his name marked among them;
    ...    Back finds them too.
    ${found}=    Find The Phrase
    ${href}=    Get Element Attribute    xpath:${SECOND}    href
    Click Element    xpath:${SECOND}
    Wait For    narrator-panel
    Location Hash Should Be    \#${href.split('#')[1]}
    Box And Names Should Be    ${found}
    Element Attribute Value Should Be    xpath:${SECOND}    class    on
    Capture Page Screenshot    narrators-found-kept.png
    Press    top-back
    Location Hash Should Be    \#/narrators
    Box And Names Should Be    ${found}

The Box Emptied Goes Back To Where The List Starts
    [Documentation]    Emptied by hand with a narrator open: the first page from its top, nobody kept at its head, his
    ...    card still beside it.
    Find The Phrase
    Click Element    xpath:${SECOND}
    Wait For    narrator-panel
    Execute Javascript    document.querySelector('[data-robotframework-id="narrators-table"]').scrollTop = 300
    Press Keys    css:[data-robotframework-id="narrators-filter"]    CTRL+a    BACKSPACE
    ${all}=    Api Get    /v1/narrators
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    narrators-count    ${{ len($all) }}
    ${start}=    Shown Names
    Lists Should Be Equal    ${start}    ${{ [(n['short_name'] or n['name']).strip() for n in $all[:50]] }}
    ${top}=    Execute Javascript    return document.querySelector('[data-robotframework-id="narrators-table"]').scrollTop
    Should Be Equal As Integers    ${top}    0
    Element Should Be Visible    css:[data-robotframework-id="narrator-panel"]
    Capture Page Screenshot    narrators-cleared.png


*** Keywords ***
Find The Phrase
    [Documentation]    Types the phrase and returns the 15 names found, in their order.
    Enter    narrators-filter    ${PHRASE}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    narrators-count    15
    ${found}=    Shown Names
    RETURN    ${found}

First Found Should Be
    [Documentation]    What is typed finds the narrator of the id first, under the name he is known by.
    [Arguments]    ${typed: str}    ${id: str}    ${known: str}
    Enter    narrators-filter    ${typed}
    Wait Until Element Is Visible    css:.names li:first-child a[href="#/narrator/${id}"]    timeout=10s
    ${names}=    Shown Names
    Should Be Equal    ${names}[0]    ${known}

Shown Names
    [Documentation]    The names of the list's page shown (the one each is known by), in their order.
    ${names: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrators-row"]')].map((a) => a.querySelector('.known').textContent.trim());
    RETURN    ${names}

Box And Names Should Be
    [Documentation]    The box still holds the phrase and the list the names found.
    [Arguments]    ${found: list}
    ${v: str}=    Value Of    narrators-filter
    Should Be Equal    ${v}    ${PHRASE}
    ${names}=    Shown Names
    Lists Should Be Equal    ${names}    ${found}
