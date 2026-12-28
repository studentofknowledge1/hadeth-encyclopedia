*** Settings ***
Documentation       UI: «التخريج» in the reader's panel gives beside each narration the book and the chapter it is in
...                 («كتاب الإيمان، باب ما جاء أن الأعمال بالنية»): it was seen only once the hadith was opened. What is
...                 expected for Sahih al-Bukhari 1 and Jami al-Tirmidhi 3163 is kept in files-to-compare/expected, by
...                 the narration's id.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    takhreej


*** Test Cases ***
Each Narration Has Its Chapter
    [Documentation]    Sahih al-Bukhari 1: its narrations in the other books, over the pages of the list.
    The Chapters Should Be The Expected Ones    5    bukhari-1

So Has Each Of A Hadith With Longer Titles
    [Documentation]    Jami al-Tirmidhi 3163, the longest titles, and seven with a book and no chapter.
    The Chapters Should Be The Expected Ones    101673    tirmidhi-3163

The Witnesses Have No Chapters
    [Documentation]    The chapters are in the takhreej and over the compared texts only (matn-comparison-places-ui).
    Show Fresh    /node/5
    Press    services-shawahed
    Wait For    services-witness-place
    Page Should Not Contain Element    css:[data-robotframework-id="services-chapter"]

The Chapters Read In The Three Themes
    [Documentation]    Screenshots of the list, light, dark and calm, in the app's Arabic digits.
    [Setup]    Use Arabic Digits
    Show Takhreej    5
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    takhreej-chapters-light.png
    Screenshot In Theme    dark    takhreej-chapters-dark.png
    Screenshot In Theme    calm    takhreej-chapters-calm.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Takhreej
    [Documentation]    The hadith with «التخريج» open in the panel, its narrations shown with their chapters.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-takhreej
    Wait For    services-chapter

The Chapters Should Be The Expected Ones
    [Documentation]    The list, page by page, against the expected one: the same narrations but the hadith itself, which
    ...    the list leaves out, each with the same words. Where there is no chapter the file has a comma alone.
    [Arguments]    ${hadith: str}    ${file: str}
    ${json}=    Get File    ${FILES_DIR}/expected/takhreej-chapters-${file}.json
    ${expected}=    Evaluate
    ...    {k: v.replace(" ،", "،").rstrip("، ") for k, v in json.loads($json).items() if k != str($hadith)}
    Show Takhreej    ${hadith}
    VAR    &{shown}=    &{EMPTY}
    ${pages}=    Evaluate    -(-len($expected) // 50)
    FOR    ${page}    IN RANGE    1    ${pages + 1}
        IF    ${page} > 1
            Turn To Page    css:[data-robotframework-id="services-pager"]    ${page}
        END
        ${left}=    Evaluate    min(50, len($expected) - 50 * ($page - 1))
        Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    services-link    ${left}
        ${these}=    Chapters Shown
        VAR    &{shown}=    &{shown}    &{these}
    END
    Dictionaries Should Be Equal    ${shown}    ${expected}

Chapters Shown
    [Documentation]    The narrations of the page, the id of each with the words beside it (none where it has none), without
    ...    the joiners the page sets for the font.
    ${rows}=    Execute Javascript
    ...    return Object.fromEntries([...document.querySelectorAll('[data-robotframework-id="services-link"]')].map((a) => [
    ...    a.getAttribute("href").split("/").pop(),
    ...    (a.querySelector('[data-robotframework-id="services-chapter"]')?.textContent ?? "")
    ...    .replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim(),
    ...    ]));
    RETURN    ${rows}
