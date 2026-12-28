*** Settings ***
Documentation       UI: the journey in a narrator's «الترجمة»:
...                 «بلد الرحلة» and «تاريخ الرحلة», which were not shown.
...                 Both are shown after the cities, the record's commas and spaces tidied.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# آدم بن أبي إياس: a journey with no date
${ADAM: int}            3
# أحمد بن الحسن بن جنيدب: a journey and its date in words
${JUNAYDAB: int}        425
# أحمد بن حنبل: a long date (150 letters, the second longest), years in digits
${HANBAL: int}          484


*** Test Cases ***
Adam's Journey Is In His Card
    [Documentation]    Adam's «بلد الرحلة» reads «الكوفة، والبصرة، والحجاز، ومصر، والشام», talib-cli's record
    ...    («الكوفة ,  والبصرة ,  والحجاز , ومصر , والشام») tidied; he has no date, so no «تاريخ الرحلة».
    ${n}=    Api Get    /v1/narrators/${ADAM}
    Should Be Equal    ${{ " ".join($n["journey_city"].split()) }}    الكوفة , والبصرة , والحجاز , ومصر , والشام
    Should Be Equal    ${n}[journey_date]    ${EMPTY}
    ${fields}=    Card Of    ${ADAM}
    Should Be Equal    ${fields}[بلد الرحلة]    الكوفة، والبصرة، والحجاز، ومصر، والشام
    Dictionary Should Not Contain Key    ${fields}    تاريخ الرحلة

The Journey's Date Follows Its Cities
    [Documentation]    أحمد بن الحسن بن جنيدب's card: «بلد الرحلة» «الشام، مصر، العراق، الحجاز، نيسابور» and «تاريخ
    ...    الرحلة» «ورد نيسابور سنة إحدى وأربعين ومائتين», after «مدينة الإقامة»
    ...    and before «صلة القرابة».
    ${n}=    Api Get    /v1/narrators/${JUNAYDAB}
    Should Be Equal    ${n}[journey_date]    ورد نيسابور سنة إحدى وأربعين ومائتين
    ${fields}=    Card Of    ${JUNAYDAB}
    Should Be Equal    ${fields}[بلد الرحلة]    الشام، مصر، العراق، الحجاز، نيسابور
    Should Be Equal    ${fields}[تاريخ الرحلة]    ورد نيسابور سنة إحدى وأربعين ومائتين
    ${labels}=    Evaluate    (lambda k: k[k.index("مدينة الإقامة"):k.index("مدينة الإقامة") + 4])(list($fields))
    Lists Should Be Equal    ${labels}    ${{ ["مدينة الإقامة", "بلد الرحلة", "تاريخ الرحلة", "صلة القرابة"] }}

A Long Date Reads In The Digits Setting
    [Documentation]    أحمد بن حنبل's date in the Arabic digits, its commas tidied
    ...    (screenshots in light and dark kept).
    [Setup]    Use Arabic Digits
    ${fields}=    Card Of    ${HANBAL}
    Should Be Equal    ${fields}[بلد الرحلة]    الكوفة، البصرة، مكة، المدينة، اليمن، الشام، الجزيرة، طرسوس
    Should Be Equal    ${fields}[تاريخ الرحلة]
    ...    الكوفة ١٨٣ هـ، والبصرة ١٨٦ هـ و١٩٠ هـ و ١٩٤ هـ و٢٠٠ هـ، وسمع من علي بن هاشم ١٧٩ هـ، ومكة ١٨٧ هـ و ١٩١ هـ و ١٩٦ هـ، وأقام عند عبد الرزاق ١٩٩ هـ
    Execute Javascript
    ...    [...document.querySelectorAll('[data-robotframework-id="narrator-fields"] dt')].find((d) => d.textContent.includes('بلد الرحلة')).scrollIntoView({block: "center"});
    Screenshot In Theme    light    narrator-card-journey-light.png
    Screenshot In Theme    dark    narrator-card-journey-dark.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Card Of
    [Documentation]    A narrator's «الترجمة» as shown: each label and its value, in order (ZWNJ left out).
    [Arguments]    ${id: int}
    Show Fresh    /narrator/${id}
    Wait For    narrator-fields
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    narrator-fields    بلد الرحلة
    ${pairs: list}=    Execute Javascript
    ...    const dl = document.querySelector('[data-robotframework-id="narrator-fields"]');
    ...    const t = (e) => e.textContent.replace(/\\u200c/g, '').trim();
    ...    return [...dl.querySelectorAll('dt')].map((d) => [t(d), t(d.nextElementSibling)]);
    ${fields}=    Evaluate    dict($pairs)
    RETURN    ${fields}
