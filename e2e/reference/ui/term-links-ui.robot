*** Settings ***
Documentation       UI: a term of the science of hadith is explained where it is met: «يدلس» in the
...                 words of the Taqrib on a narrator's card and on his page, «منكر» in a ruling under a hadith. A click
...                 opens its entry in «المصطلحات» in a tab of its own, picked and in view in the tree. Of a man, «منكر
...                 الحديث» is no link.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /reference/terms
Suite Teardown      Close The App
Test Tags           ui    reference


*** Variables ***
# الأعمش: «ثقة حافظ , عارف بالقراءات ورع لكنه يدلس», and a hadith of صحيح مسلم whose isnad has him
${AMASH: str}           2638
${WITH AMASH: str}      11583
# جامع الترمذي 2254: الترمذي «هذا حديث حسن غريب», أبو حاتم الرازي «هذا حديث منكر»
${MUNKAR: str}          100222


*** Test Cases ***
The Terms Are Under Their Name
    Wait For    reference-tab-terms
    Text Should Be    reference-tab-terms    المصطلحات

Every Term Linked Has Its Entry
    [Documentation]    The numbers are those of the data (terms.ts): each opens the entry of its name.
    [Template]    The Entry Should Open
    26    المدلس
    48    المختلط
    14    المنكر
    13    الشاذ
    71    المضطرب
    60    المعلل
    23    المرسل
    25    المنقطع
    24    المعضل
    58    الموضوع
    67    المقلوب
    61    المدرج
    9    الغريب
    3    المتواتر
    56    الموقوف
    54    المرفوع
    38    مجهول حال
    37    مجهول عين

A Term On A Narrator's Card Opens Its Entry
    Show The Card    ${AMASH}    ${WITH AMASH}
    Wait For    term-26
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-links-card-${theme}.png
    END
    Text Should Be    term-26    يدلس
    Click Element    css:[data-robotframework-id="narrator-card"] [data-robotframework-id="term-26"]
    The Entry Should Be Shown    26    المدلس
    Wait For Absent    narrator-card
    Capture Page Screenshot    term-links-entry.png

A Term On A Narrator's Page Opens Its Entry
    Show    /narrator/${AMASH}
    Wait For    term-26
    Capture Page Screenshot    term-links-page.png
    Press    term-26
    The Entry Should Be Shown    26    المدلس

A Term In A Ruling Opens Its Entry
    Show    /node/${MUNKAR}
    Wait For    soundness-ruling
    Wait For    term-14
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-links-ruling-${theme}.png
    END
    Text Should Be    term-14    منكر
    Text Should Be    term-9    غريب
    Press    term-14
    The Entry Should Be Shown    14    المنكر


*** Keywords ***
The Entry Should Open
    [Documentation]    The address of a term shows its entry.
    [Arguments]    ${node: int}    ${name: str}
    Show Fresh    /reference/terms/${node}
    The Entry Should Be Shown    ${node}    ${name}

The Entry Should Be Shown
    [Documentation]    The term is the one chosen in the tree, in view, and what the books say of it stands beside it.
    [Arguments]    ${node: int}    ${name: str}
    Wait Until Keyword Succeeds    15s    300 ms    The Chosen Term Should Be    ${name}
    Location Should Contain    \#/reference/terms/${node}
    Wait For    nodes-total

The Chosen Term Should Be
    [Documentation]    The name of the row chosen in the tree, whole in the tree's view.
    [Arguments]    ${name: str}
    ${chosen}=    Execute Javascript
    ...    const tree = document.querySelector('[data-robotframework-id="reference-tree"]')?.getBoundingClientRect();
    ...    const row = document.querySelector('[data-robotframework-id="reference-tree"] .chosen .tree-label');
    ...    if (!tree || !row) return null;
    ...    const r = row.getBoundingClientRect();
    ...    return r.top >= tree.top - 1 && r.bottom <= tree.bottom + 1 ? row.textContent.trim() : "not in view";
    Should Contain    ${chosen}    ${name}
