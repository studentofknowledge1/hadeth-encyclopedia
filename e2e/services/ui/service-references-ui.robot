*** Settings ***
Documentation       UI: the references of the services panel's texts and of a word's explanation
...                 (every reference opens its passage in a card over the page on hover, as a narrator's name opens his;
...                 a click opens the book there, marked, in a new tab). Sahih al-Bukhari 3 (node 7): «السيرة» in Ibn
...                 Hisham's السيرة النبوية 1/234 (node 814221), the passage the data names its matn (81002621); «غريب
...                 الحديث» its «فلق» in النهاية 3/471 (node 765028), with no passage.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/7
Suite Teardown      Close The App
Test Tags           ui    services


*** Variables ***
${SIRA_REF}     css:[data-robotframework-id="services-text-ref"][data-node="814221"]
${SIRA}         السيرة النبوية
${MATN}         أن أول ما بدئ به رسول الله
${NIHAYA}       النهاية في غريب الحديث والأثر


*** Test Cases ***
A Service Text Is Cited By Its Book, Part And Page
    [Documentation]    Each text of «السيرة» heads with its reference, «السيرة النبوية 1/234» first, as
    ...    /v1/hadith/7/service-texts gives them, the passage the data names marked in the text shown.
    ${texts}=    Api Get    /v1/hadith/7/service-texts?types=17
    Show Section    biography
    ${shown}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-text-ref"]')]
    ...    .map((a) => a.textContent.replace(/\\u200c/g, "").trim());
    ${expected}=    Evaluate    [f"{t['book_title']} {t['part']}/{t['page']}" for t in $texts]
    Lists Should Be Equal    ${shown}    ${expected}
    ${marked: str}=    Get Text    css:[data-robotframework-id="services-text"] [data-robotframework-id="viewer-passage"]
    Should Start With    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $marked).strip() }}
    ...    ${MATN}

Resting On A Service Text's Reference Shows Its Passage In The Card
    [Documentation]    The pointer on «السيرة النبوية ١/٢٣٤» opens its card with the matn the data names marked and
    ...    in the card's view (screenshots kept of the card, light and dark, in the app's Arabic digits).
    [Setup]    Use Arabic Digits
    Show Section    biography
    Reference Card Should Show    ${SIRA_REF}    ${SIRA} ١/٢٣٤    ${MATN}
    Element Attribute Value Should Be    css:[data-robotframework-id="reference-card"]    data-node    814221
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    service-reference-card-${theme}.png
        The Passage Should Not Be Marked In Red
    END
    [Teardown]    Light Theme And Latin Digits

Clicking A Service Text's Reference Opens The Book At The Passage
    [Documentation]    A click opens a new tab at #/node/814221/81002621, the matn marked and in view.
    Show Section    biography
    A Click On The Reference Opens A Tab At    ${SIRA_REF}    \#/node/814221/81002621    ${MATN}

A Lexicon's Text Is A Reference Too
    [Documentation]    «غريب الحديث»: the explanation of «فلق» heads with «النهاية في غريب الحديث والأثر 3/471», its card
    ...    showing the entry (no passage named).
    Show Section    gharib
    VAR    ${ref: str}=    css:[data-robotframework-id="services-text-ref"][data-node="765028"]
    Wait Until Element Is Visible    ${ref}    timeout=10s
    Reference Card Should Show    ${ref}    ${NIHAYA} 3/471
    Element Attribute Value Should Be    css:[data-robotframework-id="reference-card"]    data-node    765028
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card

A Word's Explanation Opens Its Reference's Card Over It
    [Documentation]    A rare word of the text clicked opens its explanation (a popover); the pointer on a book there
    ...    opens the reference's card over the popover (both in the top layer, the card raised last), and the
    ...    explanation stays open under it.
    Show Fresh    /node/7
    Wait For    viewer-content
    Click Element    css:[data-robotframework-id="viewer-content"] .term
    Wait Until Element Is Visible    css:[data-robotframework-id="term-ref"]    timeout=10s
    ${ref}=    Get WebElement    css:[data-robotframework-id="term-ref"]
    ${title: str}=    Get Text    ${ref}
    Mouse Over    ${ref}
    Wait For    reference-card
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    reference-card-title    ${title}
    ${on_top: bool}=    Execute Javascript
    ...    const r = document.querySelector('[data-robotframework-id="reference-card"]').getBoundingClientRect();
    ...    const at = document.elementFromPoint(r.left + r.width / 2, r.top + 12);
    ...    return at !== null && at.closest('[data-robotframework-id="reference-card"]') !== null;
    Should Be True    ${on_top}    the card is under something
    Page Should Contain Element    css:.term-pop:popover-open


*** Keywords ***
The Passage Should Not Be Marked In Red
    [Documentation]    The passage's mark is a calm blue in every theme: a reddish one tired the eye.
    ...    Its ground has no more red than blue, and its line has more blue than red.
    ${rgb: list}=    Execute Javascript
    ...    const s = getComputedStyle(document.querySelector('[data-robotframework-id="reference-card"] .passage'));
    ...    const v = getComputedStyle(document.documentElement).getPropertyValue("--passage-line").trim();
    ...    return [s.backgroundColor.match(/[0-9.]+/g).map(Number), [1, 3, 5].map((i) => parseInt(v.slice(i, i + 2), 16))];
    Should Be True    ${rgb}[0][0] <= ${rgb}[0][2]    the ground is reddish: ${rgb}[0]
    Should Be True    ${rgb}[1][0] < ${rgb}[1][2]    the line is reddish: ${rgb}[1]

Show Section
    [Documentation]    Sahih al-Bukhari 3 with the service's section open in the panel.
    [Arguments]    ${code: str}
    Show Fresh    /node/7
    Press    services-${code}
    Wait For    services-text
