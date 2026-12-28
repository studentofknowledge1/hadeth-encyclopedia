*** Settings ***
Documentation       UI: the topics, and the reference screen (lexicons, indexes, proverbs) shows what talib-cli gives for the
...                 same content.db.
Resource            ../../resources/subjects.resource
Suite Setup         Open The App On    /reference
Suite Teardown      Close The App
Test Setup          Show Fresh    /reference
Test Tags           ui    reference


*** Test Cases ***
Every Reference Work Has A Tab
    FOR    ${id}    IN    gharib    places    indexes    proverbs    classes    compound    terms    chains    controversy
        Wait For    reference-tab-${id}
    END

The Topics Start With Those Under The Root
    Show    /subjects
    Wait For    subjects-cards
    ${top}=    Api Get    /v1/trees/subject/children?parent=1
    Wait Until Keyword Succeeds    20s    500 ms    Page Should Contain Stored Text    ${top}[0][label]

A Subject Lists The Texts Linked To It
    ${hits}=    Api Get    /v1/subjects/2/hits
    ${n}=    Get Length    ${hits}
    Show    /subjects
    Open The Card Of    2
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    nodes-total    ${n}
    Should Be True    ${n} > 20
    Count Should Be    nodes-item    20

A Text Of A Subject Opens In The Viewer
    Show    /subjects
    Open The Card Of    2
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="nodes-item"]
    Click Element    css:[data-robotframework-id="nodes-item"]
    Wait For    viewer-screen

The Lexicon Tree Starts With The Letters
    Show    /reference/gharib
    Wait For    reference-tree
    Wait Until Page Contains    معجم الغريب والأماكن

The Index Of Verses Lists The Verses
    Show    /reference/indexes
    ${items}=    Api Get    /v1/indexes/2/items
    Wait For    reference-items
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    reference-items    ${items}[0][title]

An Item Of The Index Shows Where It Occurs
    Show    /reference/indexes
    ${items}=    Api Get    /v1/indexes/2/items
    ${nodes}=    Api Get    /v1/attribute-nodes?source=hadith&tag=آية&value=${items}[0][id]
    Wait For    reference-items
    Click Element    css:[data-robotframework-id="reference-items"] li a
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="nodes-item"]
    ${shown}=    Execute Javascript    return document.querySelectorAll('[data-robotframework-id="nodes-item"]').length
    ${expected}=    Evaluate    min(20, len($nodes))
    Should Be Equal As Integers    ${shown}    ${expected}

The Index Can Be Filtered
    Show    /reference/indexes
    Enter    reference-filter    الحمد
    Wait For    reference-items
    ${first}=    Execute Javascript    return document.querySelector('[data-robotframework-id="reference-items"] li a').innerText.replace(/[\u064B-\u0652\u0670\u200c\u200e\u200f]/g, '')
    Should Contain    ${first}    الحمد

The Proverbs Are Listed And Open A Text
    Show    /reference/proverbs
    Wait For    reference-filter
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-proverb"]
    Click Element    css:[data-robotframework-id="reference-proverb"]
    Wait For    viewer-screen

The Terms Tree Opens
    Show    /reference/terms
    Wait For    reference-tree
    Wait Until Page Contains    المصطلح

A Chain Lists The Hadith That Start With It
    Show    /reference/chains
    ${roots}=    Api Get    /v1/trees/asaned/children?parent=0
    VAR    ${first}=    ${roots}[0]
    ${hadith}=    Api Get    /v1/hadith/by-chain?narrators=${first}[rawy_id]
    ${n}=    Get Length    ${hadith}
    Wait For    reference-tree
    Wait Until Keyword Succeeds    20s    500 ms    Page Should Contain Stored Text    ${first}[label]
    ${label}=    Stored    ${first}[label]
    Click Element    xpath://button[contains(@class,'tree-label') and translate(normalize-space(), '\u200c', '')="${label}"]
    Wait For    reference-chain
    Wait Until Keyword Succeeds    15s    500 ms    Number Should Be    nodes-total    ${n}

The Controversy Tree Opens
    Show    /reference/controversy
    Wait For    reference-tree
    Wait Until Page Contains    الربط بالمخالف

A Classification Lists Its Narrators As Talib-Cli Counts Them
    Show    /reference/classes
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-class"]
    ${types}=    Api Get    /v1/trees/relation-types/children?parent=1
    ${rows}=    Api Get    /v1/relation-types/${types}[0][node_id]/narrators
    ${expected}=    Get Length    ${rows}
    Click Element    css:[data-robotframework-id="reference-class"]
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-class-count"]
    Number Should Be    reference-class-count    ${expected}

A Narrator Of A Classification Opens The Narrator
    Show    /reference/classes
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-class"]
    Click Element    css:[data-robotframework-id="reference-class"]
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-class-narrator"]
    Click Element    css:[data-robotframework-id="reference-class-narrator"]
    Wait For    narrators-screen

The Compound Texts Are Listed As Talib-Cli Counts Them
    Show    /reference/compound
    ${ids}=    Api Get    /v1/hadith/compound
    ${n}=    Get Length    ${ids}
    Number Should Be    reference-compound-total    ${n}
    Wait Until Keyword Succeeds    15s    500 ms    Page Should Contain Element    css:[data-robotframework-id="nodes-item"]
