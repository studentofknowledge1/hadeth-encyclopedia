*** Settings ***
Documentation       UI: «ترجمته في الكتب» of a narrator: each entry with its book, part and page cited as a
...                 saying's reference, opening the book at the entry in a new tab, and the entries in the order of their authors' death.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# الأعمش: 14 entries, «الجرح والتعديل لابن أبي حاتم» first (part 4, page 146, node 695572)
${AMASH: int}       2638
${JARH: str}        الجرح والتعديل لابن أبي حاتم


*** Test Cases ***
Al-A'mash's Entries Come In The Order Of Their Authors' Death
    [Documentation]    The entries are those talib-cli gives, in its order; twelve of the books are named here in
    ...    the order they must come in.
    ${entries}=    Api Get    /v1/narrators/${AMASH}/biography/entries
    ${expected}=    Evaluate    [e["source"]["book_title"] for e in $entries]
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-biography
    Wait For    narrator-biography
    ${shown}=    Books Shown
    Lists Should Be Equal    ${shown}    ${expected}
    VAR    @{in_order}=    الجرح والتعديل لابن أبي حاتم    الثقات    الكامل في الضعفاء    تاريخ بغداد    تهذيب الكمال
    ...    الكاشف في معرفة من له رواية في الكتب الستة    تاريخ الإسلام    سير أعلام النبلاء    إكمال تهذيب الكمال
    ...    تهذيب التهذيب    تقريب التهذيب    لسان الميزان
    ${named}=    Evaluate    [b for b in $shown if b in $in_order]
    Lists Should Be Equal    ${named}    ${in_order}
    Length Should Be    ${shown}    14

An Entry Shows Its Part And Page
    [Documentation]    The first entry reads «الجرح والتعديل لابن أبي حاتم 4/146» with the author's death «ت 327 هـ»
    ...    beside it, and its text under it.
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-biography
    Wait For    narrator-biography
    ${first}=    Entry    0
    Should Be Equal    ${first}[ref]    ${JARH} 4/146
    Should Be Equal    ${first}[died]    ت 327 هـ
    Should Be Equal    ${first}[href]    \#/node/695572
    Should Contain    ${first}[text]    سليمان الأعمش

An Entry Reads In Arabic Digits
    [Documentation]    With the app's default digits the reference reads «الجرح والتعديل لابن أبي حاتم ٤/١٤٦» (screenshots
    ...    kept, light and dark).
    [Setup]    Use Arabic Digits
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-biography
    Wait For    narrator-biography
    ${first}=    Entry    0
    Should Be Equal    ${first}[ref]    ${JARH} ٤/١٤٦
    Should Be Equal    ${first}[died]    ت ٣٢٧ هـ
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-biography"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    narrator-biography-light.png
    Screenshot In Theme    dark    narrator-biography-dark.png
    [Teardown]    Light Theme And Latin Digits

Resting On An Entry's Reference Shows The Entry In Its Card
    [Documentation]    The pointer on «الجرح والتعديل لابن أبي حاتم 4/146» opens its card over the page with the citation
    ...    and al-A'mash's entry (node 695572) in its text; a click opens the book there in a new tab.
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-biography
    Wait For    narrator-biography
    VAR    ${ref: str}=    css:[data-robotframework-id="narrator-biography-ref"][data-node="695572"]
    Reference Card Should Show    ${ref}    ${JARH} 4/146
    Element Attribute Value Should Be    css:[data-robotframework-id="reference-card"]    data-node    695572
    Text Should Contain    reference-card-text    سليمان
    A Click On The Reference Opens A Tab At    ${ref}    \#/node/695572

The Reference Opens The Book At The Entry
    [Documentation]    Clicking the first entry's reference opens a new tab on الجرح والتعديل at node 695572, part 4,
    ...    page 146, with al-A'mash's entry shown (screenshots kept, light and dark).
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-biography
    Wait For    narrator-biography
    ${tabs}=    Count Of Tabs
    Press    narrator-biography-ref
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/695572
    Count Of Tabs Should Be    ${{ $tabs + 1 }}
    Show The Contents
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-title    الجرح والتعديل
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-page    جزء 4 · صفحة 146
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-content    سليمان الأعمش
    Screenshot In Theme    light    narrator-biography-opened-light.png
    Screenshot In Theme    dark    narrator-biography-opened-dark.png
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"


*** Keywords ***
Books Shown
    [Documentation]    The book of each entry, in order: its reference without the part and page (ZWNJ left out).
    ${books: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-biography-ref"]')]
    ...    .map((n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim().replace(/ [^ ]*\\/[^ ]*$/, ''));
    RETURN    ${books}

Entry
    [Documentation]    The entry at the index: its reference, its author's death, the reference's address and its text
    ...    (ZWNJ left out, the no-break spaces as spaces).
    [Arguments]    ${at: int}
    ${found: dict}=    Execute Javascript
    ...    const clean = (n) => n ? n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim() : null;
    ...    const e = document.querySelectorAll('[data-robotframework-id="narrator-biography"]')[${at}];
    ...    const a = e.querySelector('[data-robotframework-id="narrator-biography-ref"]');
    ...    return {ref: clean(a), died: clean(e.querySelector('.bio-died')), href: a.getAttribute('href'),
    ...    text: clean(e)};
    RETURN    ${found}
