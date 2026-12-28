*** Settings ***
Documentation       UI: «صور الورود» of a narrator:
...                 the tab's name, one row per form
...                 of his name with its counts summed, the most frequent first; a form's
...                 count opens the hadiths where his name has the form, read from the
...                 markup index (content.db's markup_link, tag «راوي اسم=…»).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# الأعمش: 16 forms (27 rows), «الأعمش» 10,718 (10,537 + 173 + 7 + 1)
${AMASH: int}       2638
# its form «الأعمش» (form_text_id 14251): its shapes in the markup's اسم, and 10,446 hadiths
${FORM: int}        14251
@{SHAPES}           الأعمش    والأعمش    للأعمش    الأعمش ح


*** Test Cases ***
The Tab Has Its Name
    [Documentation]    The tab reads «صور الورود» («صيغ الاسم» before).
    Show Fresh    /narrator/${AMASH}
    ${label}=    Text Of    narrator-tab-forms
    Should Be Equal    ${label}    صور الورود

Al-A'mash's Forms Are One Row Each With Their Counts Summed
    [Documentation]    16 rows, the forms and counts talib-cli gives in its order; «الأعمش» once, first, with 10,718.
    ${forms}=    Api Get    /v1/narrators/${AMASH}/name-forms/summed
    ${expected}=    Evaluate    [[f["text"], f["frequency"]] for f in $forms]
    Length Should Be    ${expected}    16
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-forms
    Wait For    narrator-form
    ${shown}=    Forms Shown
    Lists Should Be Equal    ${shown}    ${expected}
    ${texts}=    Evaluate    [f[0] for f in $shown]
    Should Be Equal    ${{ $texts.count("الأعمش") }}    ${1}
    Lists Should Be Equal    ${shown}[0]    ${{ ["الأعمش", 10718] }}
    ${first}=    Text Of    narrator-form-count
    Should Be Equal    ${first}    10,718

The Counts Read In Arabic Digits
    [Documentation]    With the app's default digits, «الأعمش» reads «١٠٬٧١٨», and its count names the shapes it sums
    ...    on hover (screenshots kept, light and dark).
    [Setup]    Use Arabic Digits
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-forms
    Wait For    narrator-form
    ${first}=    Text Of    narrator-form-count
    Should Be Equal    ${first}    ١٠٬٧١٨
    ${title}=    Get Element Attribute    css:[data-robotframework-id="narrator-form-count"]    title
    Should Be Equal    ${title}    منها: الأعمش ١٠٬٥٣٧، والأعمش ١٧٣، للأعمش ٧، الأعمش ح ١\nالأحاديث التي ورد فيها اسمه بهذه الصورة
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-tab-forms"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    narrator-forms-light.png
    Screenshot In Theme    dark    narrator-forms-dark.png
    [Teardown]    Light Theme And Latin Digits

A Form's Count Opens Its Hadiths
    [Documentation]    «الأعمش»'s count opens under its row the hadiths talib-cli gives for the form, 10,446 (counted
    ...    10,718 times: the note says a hadith can name him more than once), each a link to its hadith; the first
    ...    names him in one of the form's shapes in its markup, and its extract shows the name marked.
    ${ids}=    Api Get    /v1/narrators/${AMASH}/name-forms/${FORM}/hadiths
    Length Should Be    ${ids}    10446
    Open The First Form
    ${row}=    Get Element Attribute    css:[data-robotframework-id="narrator-form"]    data-id
    Should Be Equal As Integers    ${row}    ${FORM}
    ${expanded}=    Get Element Attribute    css:[data-robotframework-id="narrator-form-count"]    aria-expanded
    Should Be Equal    ${expanded}    true
    Number Should Be    nodes-total    10446
    ${note}=    Text Of    narrator-form-note
    Should Contain    ${note}    10,718 مرة في 10,446 حديثًا
    ${first}=    Get Element Attribute    css:[data-robotframework-id="narrator-form-hadiths"] [data-robotframework-id="nodes-item"]    href
    Should End With    ${first}    \#/node/${ids}[0]
    Hadith Names Him In The Form    ${ids}[0]
    ${marked}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="narrator-form-hadiths"] [data-robotframework-id="nodes-item"] mark')?.textContent.replace(/[\u064b-\u065f\u0670\u0640\u200c]/g, '') ?? '';
    Should Contain    ${marked}    الأعمش

A Form's Hadiths Read In Arabic Digits
    [Documentation]    The opened form in the app's default digits: «١٠٬٤٤٦» hadiths, the note «١٠٬٧١٨ مرة في ١٠٬٤٤٦
    ...    حديثًا» (screenshots kept, light and dark).
    [Setup]    Use Arabic Digits
    Open The First Form
    ${total}=    Text Of    nodes-total
    Should Be Equal    ${total}    ١٠٬٤٤٦
    ${note}=    Text Of    narrator-form-note
    Should Contain    ${note}    ١٠٬٧١٨ مرة في ١٠٬٤٤٦ حديثًا
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-form"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    narrator-form-hadiths-light.png
    Screenshot In Theme    dark    narrator-form-hadiths-dark.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Forms Shown
    [Documentation]    Each row's form and its count (data-value), in order (ZWNJ left out).
    ${rows: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-form"]')].map((r) => [
    ...    r.querySelector('[data-robotframework-id="narrator-form-text"]').textContent.replace(/\u200c/g, '').trim(),
    ...    Number(r.querySelector('[data-robotframework-id="narrator-form-count"]').dataset.value)]);
    RETURN    ${rows}

Open The First Form
    [Documentation]    al-A'mash's «صور الورود», the count of its first form («الأعمش») opened on its hadiths.
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-forms
    Press    narrator-form-count
    Wait For    nodes-item

Hadith Names Him In The Form
    [Documentation]    The hadith's markup has a <راوي> naming al-A'mash (ربط) in one of the form's shapes (اسم).
    [Arguments]    ${node: int}
    ${texts}=    Api Get    /v1/nodes/texts?ids=${node}
    ${his}=    Get Regexp Matches    ${texts}[0][content]    <راوي [^>]*ربط="${AMASH}"[^>]*>
    ${named}=    Evaluate    [m for m in $his if any(f'اسم="{s}"' in m for s in $SHAPES)]
    Should Not Be Empty    ${named}
