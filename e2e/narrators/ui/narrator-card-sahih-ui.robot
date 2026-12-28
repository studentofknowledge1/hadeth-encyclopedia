*** Settings ***
Documentation       UI: the card of a narrator with a red dot, opened from a text of صحيح البخاري or صحيح مسلم, quotes what a
...                 scholar says of him there («روى له مسلم مقرونا بغيره»، المزي), with his book, part and page: the dot in
...                 one of the two was a question with no answer in sight. The words are the scholars', copied from their
...                 books; one of whom there is nothing has nothing, and in another book it is not said.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/18222
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
${QUOTE: str}       css:[data-robotframework-id="narrator-card-sahih"]
${REF: str}         css:[data-robotframework-id="narrator-card-sahih-ref"]


*** Test Cases ***
A Weak Narrator Of The Two Is Explained By A Scholar
    [Documentation]    The narrator, a hadith that names him, the words and their place. عمر بن حمزة: the scholars differ,
    ...    and both sides are in the quote.
    [Template]    The Card Should Quote
    510    5675    ولم يرو عنه البخاري إلا حديثا واحدا متابعة    ابن حجر، تقريب التهذيب 1/101
    543    3356    روى له البخاري مقرونا بغيره    المزي، تهذيب الكمال 2/360
    714    10126    وما له في البخاري سوى حديث واحد مقرون بغيره    ابن حجر، تقريب التهذيب 1/147
    723    15946    إنما أخرج له مسلم في المتابعات    ابن حجر، تهذيب التهذيب 1/179
    1309    12373    أخرج له مسلم مقرونا    ابن حجر، تعريف أهل التقديس 1/164
    2094    15461    روى له مسلم مقرونا بمحمد بن أبي حفصة    المزي، تهذيب الكمال 9/389
    3806    18222    روى له مسلم مقرونا بغيره    المزي، تهذيب الكمال 15/332
    3868    13221    روى له مسلم مقرونا بعمرو بن الحارث    المزي، تهذيب الكمال 15/502
    4541    17088    روى له البخاري في " الأدب " ، ومسلم مقرونا بثابت البناني    المزي، تهذيب الكمال 20/445
    4673    19048    وهو صالح الحديث ، وقد احتج به مسلم . وقال النسائي : ضعيف    الذهبي، تاريخ الإسلام 3/933
    5203    16382    روى له مسلم مقرونا بغيره    المزي، تهذيب الكمال 23/584
    5347    17993    وروى له مسلم مقرونا بأبي إسحاق الشيباني    المزي، تهذيب الكمال 24/288
    6876    2269    ما له في البخاري سوى موضع واحد متابعة    ابن حجر، تقريب التهذيب 1/1055
    7037    17997    وروى له مسلم مقرونا بغيره    المزي، تهذيب الكمال 32/140

Who Has No Such Words Has Nothing
    [Documentation]    The other four with a red dot in the two, and العمري in سنن أبي داود.
    [Template]    The Card Should Quote Nothing
    63    3388
    396    4631
    1323    20017
    3512    6479
    3806    89382

The Reference Shows The Words In The Book
    [Documentation]    The pointer goes from the card to the reference: the passage is marked in its card, page 332 of an
    ...    entry that begins on 327; a click opens the book there.
    Show The Card    3806    18222
    Reference Card Should Show    ${REF}    تهذيب الكمال 15/332    روى له مسلم مقرونا بغيره
    Capture Page Screenshot    narrator-card-sahih-reference.png
    Show The Card    3806    18222
    A Click On The Reference Opens A Tab At    ${REF}    \#/node/448126/48035983    روى له مسلم مقرونا بغيره
    Wait For Absent    narrator-card

Words The Data Marks No Passage Of Are Marked As They Are Written
    [Documentation]    علي بن زيد: page 445 of an entry that begins on 434. The card and the book show the words marked,
    ...    in view.
    Show The Card    4541    17088
    Mouse Over    ${REF}
    Wait For    reference-card
    Wait Until Keyword Succeeds    10s    300 ms    A Marked Word Should Be In View    reference-card-text
    Capture Page Screenshot    narrator-card-sahih-words.png
    Show The Card    4541    17088
    Click Element    ${REF}
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/450910
    Wait Until Keyword Succeeds    10s    300 ms    A Marked Word Should Be In View    viewer-content
    Capture Page Screenshot    narrator-card-sahih-book.png

The Card In A Small Window
    [Documentation]    1024x600, the app's Arabic digits: the card inside the window, the quote and its place in
    ...    view in it without scrolling, light and dark.
    [Setup]    Use Arabic Digits
    Set Window Size    1024    600
    Show The Card    4673    19048
    ${in: bool}=    Execute Javascript
    ...    const at = (id) => document.querySelector('[data-robotframework-id="' + id + '"]').getBoundingClientRect();
    ...    const [r, ref] = [at("narrator-card"), at("narrator-card-sahih-ref")];
    ...    return r.top >= 0 && r.left >= 0 && r.bottom <= window.innerHeight && r.right <= window.innerWidth
    ...    && ref.top >= r.top && ref.bottom <= r.bottom;
    Should Be True    ${in}    the card leaves the window, or the place its view
    Screenshot In Theme    light    narrator-card-sahih-light.png
    Screenshot In Theme    dark    narrator-card-sahih-dark.png
    [Teardown]    Run Keywords    Set Window Size    1280    800    AND    Light Theme And Latin Digits


*** Keywords ***
The Card Should Quote
    [Documentation]    The narrator's card over the hadith has the words and their place, his dot red.
    [Arguments]    ${narrator: str}    ${hadith: str}    ${words: str}    ${place: str}
    Show The Card    ${narrator}    ${hadith}
    Page Should Contain Element    css:[data-robotframework-id="narrator-card"] .gdot[data-grade="weak"]
    ${said: list}=    Execute Javascript
    ...    const text = (e) => (e?.textContent ?? "").replace(/[\\u200c\\u200e\\u200f]/g, "").replace(/\\s+/g, " ").trim();
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-card-sahih"]')].map((q) =>
    ...    [text(q.querySelector("span")), text(q.querySelector("footer"))]);
    Should Be Equal    ${said}    ${{ [["«" + $words + "»", $place]] }}

The Card Should Quote Nothing
    [Documentation]    The narrator's card over the hadith has his grade and no quote.
    [Arguments]    ${narrator: str}    ${hadith: str}
    Show The Card    ${narrator}    ${hadith}
    Wait For    narrator-card-grade
    Page Should Not Contain Element    ${QUOTE}

A Marked Word Should Be In View
    [Documentation]    The first word marked in the text with the id is within it as it is scrolled, and in the window.
    [Arguments]    ${id: str}
    ${in: bool}=    Execute Javascript
    ...    const box = document.querySelector('[data-robotframework-id="' + arguments[0] + '"]');
    ...    const mark = box?.querySelector("mark");
    ...    if (!mark) return false;
    ...    const [b, m] = [box.getBoundingClientRect(), mark.getBoundingClientRect()];
    ...    return m.top >= Math.max(0, b.top) - 1 && m.bottom <= Math.min(window.innerHeight, b.bottom) + 1;
    ...    ARGUMENTS    ${id}
    Should Be True    ${in}    no marked word in view
