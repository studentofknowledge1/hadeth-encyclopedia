*** Settings ***
Documentation       UI: «مقارنة متون» in the reader's panel heads each compared text with the book, the chapter, the part
...                 and the page it is in: it gave the number alone. What is expected is kept in files-to-compare/expected.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    services


*** Test Cases ***
A Compared Text Has Its Head
    [Documentation]    Sahih al-Bukhari 1, Sunan Abi Dawud 2367 and Jami al-Tirmidhi 3163.
    [Template]    The Text Should Be Headed
    5    صحيح البخاري    1/20 برقم 54    كتاب الإيمان، باب ما جاء أن الأعمال بالنية
    92207    سنن البيهقي الكبرى    4/265 برقم 8380    كتاب الصيام، باب الحديث الذي روي في الإفطار بالحجامة
    101673    سنن أبي داود    1/166 برقم 435    كتاب الصلاة، باب في من نام عن صلاة أو نسيها

Each Text Has The Place And The Chapter It Has In The Takhreej
    [Documentation]    The 43 texts compared with Sahih al-Bukhari 1 are narrations of its takhreej: each has here what
    ...    it has there, its notes kept.
    ${json}=    Get File    ${FILES_DIR}/expected/takhreej-chapters-bukhari-1.json
    ${chapters}=    Evaluate    {k: v.replace(" ،", "،").rstrip("، ") for k, v in json.loads($json).items()}
    ${json}=    Get File    ${FILES_DIR}/expected/takhreej-places.json
    ${places}=    Evaluate    json.loads($json)["5"]
    Show The Compared Texts    5
    ${rows}=    Rows Shown
    Length Should Be    ${rows}    43
    FOR    ${row}    IN    @{rows}
        Should Be Equal    ${row}[chapter]    ${chapters}[${row}[id]]
        Should Contain    ${places}    ${row}[place]
        Should Not Be Empty    ${row}[notes]
    END

The Next Page Has Them Too
    [Documentation]    Sunan Abi Dawud 1, whose compared texts are more than a page.
    Show The Compared Texts    89054
    Turn To Page    css:[data-robotframework-id="services-pager"]    2
    Wait Until Keyword Succeeds    10s    200 ms    Every Text Should Have A Place

The Lines Of A Small Window
    [Documentation]    1024x600, the app's Arabic digits: nothing past the edge of the page, light and dark.
    [Setup]    Use Arabic Digits
    Set Window Size    1024    600
    Show The Compared Texts    5
    ${past: int}=    Execute Javascript
    ...    const page = document.querySelector('[data-robotframework-id="services-content"]').getBoundingClientRect();
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-link"] > *')]
    ...    .filter((e) => { const r = e.getBoundingClientRect(); return r.left < page.left - 1 || r.right > page.right + 1; }).length;
    Should Be Equal As Integers    ${past}    0
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    matn-comparison-places-light.png
    Screenshot In Theme    dark    matn-comparison-places-dark.png
    [Teardown]    Run Keywords    Set Window Size    1280    800    AND    Light Theme And Latin Digits


*** Keywords ***
Show The Compared Texts
    [Documentation]    The hadith with «مقارنة متون» open in the panel.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-matn_comparison
    Wait For    services-comparison-note

The Text Should Be Headed
    [Documentation]    One of the texts compared with the hadith has this book, place and chapter.
    [Arguments]    ${hadith: str}    ${book: str}    ${place: str}    ${chapter: str}
    Show The Compared Texts    ${hadith}
    ${rows}=    Rows Shown
    ${heads}=    Evaluate    [(r["book"], r["place"], r["chapter"]) for r in $rows]
    Should Contain    ${heads}    ${{ ($book, $place, $chapter) }}

Every Text Should Have A Place
    [Documentation]    The rows after the first fifty, each with its part and page.
    ${first}=    Api Get    /v1/matn-comparisons/89054
    ${rows}=    Rows Shown
    Should Not Be Equal    ${rows}[0][id]    ${{ str(min($first, key=lambda r: (r["sort"], r["slave"]))["slave"]) }}
    FOR    ${row}    IN    @{rows}
        Should Match Regexp    ${row}[place]    ^\\d+/\\d+
    END

Rows Shown
    [Documentation]    The compared texts of the page: id, book, place, chapter and notes, without the joiners the page
    ...    sets for the font.
    ${rows}=    Execute Javascript
    ...    const text = (e) => (e?.textContent ?? "").replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim();
    ...    const of = (a, id) => text(a.querySelector('[data-robotframework-id="' + id + '"]'));
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-link"]')].map((a) => ({
    ...    id: a.getAttribute("href").split("/").pop(), book: text(a.querySelector(".chip")),
    ...    place: of(a, "services-place"), chapter: of(a, "services-chapter"), notes: of(a, "services-comparison-note"),
    ...    }));
    RETURN    ${rows}
