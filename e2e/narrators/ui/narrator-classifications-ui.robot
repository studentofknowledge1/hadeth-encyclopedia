*** Settings ***
Documentation       UI: «تصنيفات خاصة» of a narrator:
...                 the relation types he has in their order, under each the sayings that establish it by
...                 critic with their references, a reference opening the book at the saying's passage, the second
...                 narrators a saying names as links, and none where the data names nobody.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# الأعمش: 8 types, «الإرسال» first with 42 sayings
${AMASH: int}       2638
# المزي's «وأنس بن مالك ( د ت ) - ولم يثبت له سماع منه» under «الإرسال»: تهذيب الكمال 12/76, node 446184, its
# element 48026943, and Anas (822) named beside it
${SAYING: str}      وأنس بن مالك ( د ت ) - ولم يثبت له سماع منه


*** Test Cases ***
The Tab Shows Al-A'mash's Types In Their Order
    [Documentation]    The tab is named «تصنيفات خاصة» and counts the texts it shows; al-A'mash's 8 types are the
    ...    headings in the order talib-cli gives them, and the index at the top names them.
    ${classes}=    Api Get    /v1/narrators/${AMASH}/relations/by-type
    ${texts}=    Evaluate    sum(len(g["sayings"]) for c in $classes for g in c["groups"])
    ${expected}=    Evaluate    [c["name"] for c in $classes]
    Should Be Equal    ${expected}[0]    الإرسال
    Length Should Be    ${expected}    8
    Show Fresh    /narrator/${AMASH}
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-relations    تصنيفات خاصة    ${texts}
    Press    narrator-tab-relations
    Wait For    narrator-class
    ${headings}=    Texts Of All    narrator-class-name
    Lists Should Be Equal    ${headings}    ${expected}
    ${index}=    Texts Of All    narrator-class-index
    Should Start With    ${index}[0]    الإرسال

A Saying Comes With Its Critic, Reference And Second Narrator
    [Documentation]    Under «الإرسال», المزي's saying on Anas has its reference «تهذيب الكمال 12/76» and the line
    ...    «عن: أنس بن مالك», Anas a link to his page (screenshots kept, light and dark).
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-relations
    Wait For    narrator-class
    ${found}=    Saying Under    الإرسال    ${SAYING}
    Should Be Equal    ${found}[critic]    المزي
    Lists Should Be Equal    ${found}[refs]    ${{ ["تهذيب الكمال 12/76"] }}
    Lists Should Be Equal    ${found}[related]    ${{ ["عن: أنس بن مالك"] }}
    Lists Should Be Equal    ${found}[links]    ${{ ["#/narrator/822"] }}
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-class"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    narrator-classifications-light.png
    Screenshot In Theme    dark    narrator-classifications-dark.png
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

A Reference Opens The Book At The Passage
    [Documentation]    Clicking the saying's reference (one of several on its node) opens a new tab on تهذيب الكمال at node 446184 with the saying's
    ...    element 48026943 marked and in view.
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-relations
    Wait For    narrator-class
    ${tabs}=    Count Of Tabs
    Mark The Reference Of    الإرسال    ${SAYING}
    VAR    ${ref: str}=    css:[data-test-target="ref"]
    Wait Until Element Is Visible    ${ref}    timeout=10s
    Click Element    ${ref}
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/446184/48026943
    Count Of Tabs Should Be    ${{ $tabs + 1 }}
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    viewer-passage    ولم يثبت له سماع منه
    Wait Until Keyword Succeeds    10s    300 ms    Passage Should Be In View
    Passage Should Be Marked In Light And Dark
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

No Unidentified Narrator Is Shown
    [Documentation]    al-A'mash's 6 rows whose second narrator is 0 showed «[راو لم نهتد إلى تعيينه]» in «العلاقات»: the
    ...    tab names no one for them; «المفاضلة بين الرواة في بلد», whose one saying names nobody, has no line of names.
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-relations
    Wait For    narrator-class
    ${text}=    Execute Javascript    return document.querySelector('.panels').textContent;
    Should Not Contain    ${text}    لم نهتد
    ${lines}=    Execute Javascript
    ...    const c = [...document.querySelectorAll('[data-robotframework-id="narrator-class"]')].find((s) =>
    ...    s.querySelector('[data-robotframework-id="narrator-class-name"]').textContent.trim()
    ...    === 'المفاضلة بين الرواة في بلد');
    ...    return [c.querySelectorAll('[data-robotframework-id="narrator-saying"]').length,
    ...    c.querySelectorAll('[data-robotframework-id="narrator-class-related"]').length];
    Lists Should Be Equal    ${lines}    ${{ [1, 0] }}


*** Keywords ***
Texts Of All
    [Documentation]    The texts of the elements of the id, in order (ZWNJ left out, the digits left as shown).
    [Arguments]    ${id: str}
    ${texts: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${id}"]')]
    ...    .map((n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim());
    RETURN    ${texts}

Saying Under
    [Documentation]    The saying of the text under the type's heading: its critic, references, lines of second narrators
    ...    and their links (ZWNJ left out).
    [Arguments]    ${type: str}    ${text: str}
    ${found: dict}=    Execute Javascript
    ...    const clean = (n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim();
    ...    const c = [...document.querySelectorAll('[data-robotframework-id="narrator-class"]')].find((s) =>
    ...    clean(s.querySelector('[data-robotframework-id="narrator-class-name"]')) === '${type}');
    ...    const s = [...c.querySelectorAll('[data-robotframework-id="narrator-saying"]')].find((a) =>
    ...    clean(a.querySelector('p')) === '${text}');
    ...    return {critic: clean(s.closest('[data-robotframework-id="narrator-critic"]')
    ...    .querySelector('[data-robotframework-id="narrator-critic-name"]')),
    ...    refs: [...s.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')].map(clean),
    ...    related: [...s.querySelectorAll('.related-part')].map(clean),
    ...    links: [...s.querySelectorAll('[data-robotframework-id="narrator-class-narrator"]')]
    ...    .map((a) => a.getAttribute('href'))};
    RETURN    ${found}

Mark The Reference Of
    [Documentation]    Marks the first reference of the saying of the text under the type's heading as
    ...    data-test-target="ref", and brings it into view.
    [Arguments]    ${type: str}    ${text: str}
    Execute Javascript
    ...    const clean = (n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim();
    ...    const c = [...document.querySelectorAll('[data-robotframework-id="narrator-class"]')].find((s) =>
    ...    clean(s.querySelector('[data-robotframework-id="narrator-class-name"]')) === '${type}');
    ...    const s = [...c.querySelectorAll('[data-robotframework-id="narrator-saying"]')].find((a) =>
    ...    clean(a.querySelector('p')) === '${text}');
    ...    const a = s.querySelector('[data-robotframework-id="narrator-saying-ref"]');
    ...    a.dataset.testTarget = 'ref';
    ...    a.scrollIntoView({block: 'center'});
