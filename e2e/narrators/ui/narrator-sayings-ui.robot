*** Settings ***
Documentation       UI: «أقوال العلماء» of a narrator: the sayings under their critics
...                 in their order, each text once with every reference (book, part / page), a reference that
...                 opens the book at the saying's passage, marked, and the names the program found for the sayings the
...                 data gives no critic, marked as its own.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Test Cases ***
The Sayings Come Under Their Critics In Order
    [Documentation]    «أقوال العلماء»: the sayings of آدم بن أبي إياس (3) under
    ...    their critics, in the order talib-cli gives; the tab counts the texts
    ...    shown; محمد بن سعد's three sayings each with its book, part and page.
    ${groups}=    Api Get    /v1/narrators/3/sayings/by-critic
    ${texts}=    Evaluate    sum(len(g["sayings"]) for g in $groups)
    Show Fresh    /narrator/3
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-sayings    أقوال العلماء    ${texts}
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    ${names}=    Shown Critics
    ${expected}=    Evaluate    ["، ".join(g["names"]) or "قائل غير معيَّن" for g in $groups]
    Lists Should Be Equal    ${names}    ${expected}
    ${refs}=    References Of Critic    محمد بن سعد
    Lists Should Be Equal    ${refs}    ${{ ["تهذيب التهذيب 1/101", "تهذيب الكمال 2/301", "إكمال تهذيب الكمال 2/29"] }}

A Reference Reads In Arabic Digits
    [Documentation]    With the app's default digits, a reference reads «تهذيب التهذيب ١/١٠١» (screenshots kept, light and
    ...    dark).
    [Setup]    Use Arabic Digits
    Show Fresh    /narrator/3
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    ${refs}=    References Of Critic    محمد بن سعد
    Should Be Equal    ${refs}[0]    تهذيب التهذيب ١/١٠١
    Screenshot In Theme    light    narrator-sayings-light.png
    Screenshot In Theme    dark    narrator-sayings-dark.png
    [Teardown]    Light Theme And Latin Digits

A Reference Opens The Book At The Saying's Passage
    [Documentation]    Clicking «تهذيب التهذيب 1/101» under محمد بن سعد opens a new tab on the entry of آدم (node
    ...    464599) with the saying's passage («وقال ابن سعد : سمع من شعبة سماعا كثيرا», its element 49003698) marked,
    ...    in view, and marked in the dark theme too (screenshots kept).
    Show Fresh    /narrator/3
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    ${tabs}=    Count Of Tabs
    VAR    ${ref: str}=    css:[data-robotframework-id="narrator-saying-ref"][data-node="464599"]
    Wait Until Element Is Visible    ${ref}    timeout=10s
    Click Element    ${ref}
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/464599/49003698
    Count Of Tabs Should Be    ${{ $tabs + 1 }}
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    viewer-passage
    ...    وقال ابن سعد : سمع من شعبة سماعا كثيرا
    Wait Until Keyword Succeeds    10s    300 ms    Passage Should Be In View
    Passage Should Be Marked In Light And Dark
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

Resting On A Reference Shows The Saying's Passage In Its Card
    [Documentation]    The pointer on «تهذيب التهذيب 1/101» under محمد بن سعد opens its card over the page: the
    ...    citation and آدم's entry with the saying's passage marked and in the card's view (ReferenceLink.vue, as in
    ...    «الحكم على الحديث»); moving into the card keeps it, Escape closes it; a click opens the book there in a new
    ...    tab.
    Show Fresh    /narrator/3
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    VAR    ${ref: str}=    css:[data-robotframework-id="narrator-saying-ref"][data-node="464599"]
    Wait Until Element Is Visible    ${ref}    timeout=10s
    Reference Card Should Show    ${ref}    تهذيب التهذيب 1/101    وقال ابن سعد : سمع من شعبة سماعا كثيرا
    Mouse Over    css:[data-robotframework-id="reference-card-title"]
    Sleep    0.5s    longer than the card waits for the pointer before it closes
    Wait For    reference-card
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card
    Reference Card Should Show    ${ref}    تهذيب التهذيب 1/101    وقال ابن سعد
    A Click On The Reference Opens A Tab At    ${ref}    \#/node/464599/49003698    وقال ابن سعد

A Critic's Same Words In Two Books Are One Text With Both References
    [Documentation]    الجلد بن أيوب (7596): «وقال الدارقطني : متروك», quoted by لسان الميزان and تعجيل المنفعة, is
    ...    one text under الدارقطني with both references.
    Show Fresh    /narrator/7596
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    ${found}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-saying"]')]
    ...    .filter((s) => s.querySelector('p').textContent.trim() === 'وقال الدارقطني : متروك')
    ...    .map((s) => [s.closest('section').querySelector('[data-robotframework-id="narrator-critic-name"]')
    ...    .textContent.trim(),
    ...    [...s.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')].map((a) => a.textContent.trim())]);
    Length Should Be    ${found}    1
    Should Be Equal    ${found}[0][0]    الدارقطني
    Lists Should Be Equal    ${found}[0][1]
    ...    ${{ ["لسان الميزان 2/483", "تعجيل المنفعة بزوائد رجال الأئمة الأربعة 1/392"] }}    ignore_order=True

A Critic The Data Does Not Name Is Marked As The Program's
    [Documentation]    صالح بن نبهان (2869): Ibn Hajar's Taqrib grade («صدوق , اختلط بآخره»), whose critic the data
    ...    leaves 0, is under ابن حجر with the mark that the program took the name from the book, and its reference.
    Show Fresh    /narrator/2869
    Press    narrator-tab-sayings
    Wait For    narrator-critic
    ${found}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-critic"]')]
    ...    .filter((c) => c.querySelector('[data-robotframework-id="narrator-critic-inferred"]'))
    ...    .map((c) => [c.querySelector('[data-robotframework-id="narrator-critic-name"]').textContent.trim(),
    ...    c.querySelector('[data-robotframework-id="narrator-critic-inferred"]').getAttribute('title'),
    ...    [...c.querySelectorAll('[data-robotframework-id="narrator-saying"] p')].map((p) => p.textContent.trim()),
    ...    [...c.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')].map((a) => a.textContent.trim())]);
    Length Should Be    ${found}    1
    Should Be Equal    ${found}[0][0]    ابن حجر
    Should Contain    ${{ $found[0][1].replace("\u200c", "") }}    مؤلف الكتاب
    Should Contain    ${found}[0][2]    صدوق , اختلط بآخره
    Should Contain    ${found}[0][3]    تقريب التهذيب 1/448
    Capture The Critic Of    narrator-critic-inferred    narrator-sayings-inferred.png


*** Keywords ***
Shown Critics
    [Documentation]    The critics' headings of the sayings shown, in order (ZWNJ left out).
    ${names: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-critic-name"]')]
    ...    .map((n) => n.textContent.replace(/\u200c/g, '').trim());
    RETURN    ${names}

References Of Critic
    [Documentation]    The references shown under the critic's heading, in order (ZWNJ left out).
    [Arguments]    ${name: str}
    ${refs: list}=    Execute Javascript
    ...    const c = [...document.querySelectorAll('[data-robotframework-id="narrator-critic"]')].find((s) =>
    ...    s.querySelector('[data-robotframework-id="narrator-critic-name"]').textContent.trim() === '${name}');
    ...    return [...c.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')]
    ...    .map((a) => a.textContent.replace(/\u200c/g, '').trim());
    RETURN    ${refs}

Capture The Critic Of
    [Documentation]    A screenshot of the critic's sayings that hold the element, brought to the top of the view.
    [Arguments]    ${id: str}    ${file: str}
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="${id}"]').closest('section').scrollIntoView({block: "start"});
    Sleep    0.3s
    Capture Page Screenshot    ${file}
