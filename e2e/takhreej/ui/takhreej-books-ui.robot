*** Settings ***
Documentation       UI: «في كتب التخريج والعلل», what the takhreej and ilal books say of a hadith (`hadith_service`
...                 type 8), in the services panel's «التخريج» and in the التخريج screen, by the death of the
...                 book's author. Sahih al-Bukhari 1 (node 5): العلل
...                 الواردة 2/191 (node 753980, its passage the matn 75002152), تحفة الأشراف 8/90, البدر المنير 8/161,
...                 إتحاف المهرة 12/338; each part and page a reference, its card on hover with the passage marked, a
...                 click opening the book there in a new tab.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    takhreej


*** Variables ***
${ILAL_REF}     css:[data-robotframework-id="takhreej-book-ref"][data-node="753980"]
${ILAL}         العلل الواردة في الأحاديث النبوية
${MATN}         إنما الأعمال بالنيات
@{BOOKS}
...             العلل الواردة في الأحاديث النبوية 2/191
...             تحفة الأشراف بمعرفة الأطراف 8/90
...             البدر المنير في تخريج الأحاديث والآثار الواقعة في الشرح الكبير 8/161
...             إتحاف المهرة بالفوائد المبتكرة من أطراف العشرة 12/338


*** Test Cases ***
The Panel Lists The Takhreej Books After The Hadith Of The Takhreej
    [Documentation]    «التخريج» of Bukhari 1: the hadith in the other books, then «في كتب التخريج والعلل» with the
    ...    four books in order, each with its part and page, as /v1/hadith/5/takhreej-books gives them.
    Show Panel Takhreej
    Page Should Contain Element    css:[data-robotframework-id="services-link"]
    Element Text Should Be    css:[data-robotframework-id="services-takhreej-books"]    في كتب التخريج والعلل
    Books Should Be Listed    css:[data-robotframework-id="services-content"]
    ${refs}=    Api Get    /v1/hadith/5/takhreej-books
    ${hrefs}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="takhreej-book-ref"]')]
    ...    .map((a) => a.getAttribute("href"));
    ${expected}=    Evaluate
    ...    ["#/node/" + "/".join([str(r["node_id"])] + ([",".join(map(str, r["link_ids"]))] if r["link_ids"] else [])) for r in $refs]
    Lists Should Be Equal    ${hrefs}    ${expected}
    Should Be Equal    ${hrefs}[0]    \#/node/753980/75002152

Resting On A Takhreej Book Shows Its Passage In The Card
    [Documentation]    The pointer on «٢/١٩١» of العلل opens its card «العلل الواردة في الأحاديث النبوية ٢/١٩١» with
    ...    the matn the data names marked and in the card's view (screenshots of the list and of the card, light and
    ...    dark, in the app's Arabic digits).
    [Setup]    Use Arabic Digits
    Show Panel Takhreej
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-takhreej-books"]').scrollIntoView({block: "center"});
    Screenshot In Theme    light    takhreej-books-panel-light.png
    Screenshot In Theme    dark    takhreej-books-panel-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Reference Card Should Show    ${ILAL_REF}    ${ILAL} ٢/١٩١    ${MATN}
    Element Attribute Value Should Be    css:[data-robotframework-id="reference-card"]    data-node    753980
    Screenshot In Theme    light    takhreej-books-card-light.png
    Screenshot In Theme    dark    takhreej-books-card-dark.png
    [Teardown]    Light Theme And Latin Digits

Clicking A Takhreej Book Opens It At The Passage
    [Documentation]    A click on «2/191» opens a new tab at #/node/753980/75002152, the matn marked and in view.
    Show Panel Takhreej
    A Click On The Reference Opens A Tab At    ${ILAL_REF}    \#/node/753980/75002152    ${MATN}

The Takhreej Screen Lists The Same Books
    [Documentation]    The التخريج screen of Bukhari 1 has «في كتب التخريج والعلل» beside its texts, counting four, the same
    ...    books and references; resting on العلل shows its card, a click opens the book at the passage.
    Show Fresh    /takhreej/5
    Text Should Be    takhreej-view-books    في كتب التخريج والعلل4
    Press    takhreej-view-books
    Wait For    takhreej-books-section
    Books Should Be Listed    css:[data-robotframework-id="takhreej-books-section"]
    Reference Card Should Show    ${ILAL_REF}    ${ILAL} 2/191    ${MATN}
    Screenshot In Theme    light    takhreej-books-screen-light.png
    Press Keys    None    ESCAPE
    Wait For Absent    reference-card
    A Click On The Reference Opens A Tab At    ${ILAL_REF}    \#/node/753980/75002152    ${MATN}


*** Keywords ***
Show Panel Takhreej
    [Documentation]    Sahih al-Bukhari 1 with «التخريج» open in the services panel.
    Show Fresh    /node/5
    Press    services-takhreej
    Wait For    takhreej-book-ref

Books Should Be Listed
    [Documentation]    Under the element (a locator), the books' lines in their order, each its title
    ...    and the part and page of its passage (joiners left out).
    [Arguments]    ${under: str}
    ${el: object}=    Get WebElement    ${under}
    ${shown}=    Execute Javascript
    ...    return [...arguments[0].querySelectorAll('[data-robotframework-id="takhreej-book"]')]
    ...    .map((li) => li.textContent.replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim());
    ...    ARGUMENTS    ${el}
    Lists Should Be Equal    ${shown}    ${BOOKS}
