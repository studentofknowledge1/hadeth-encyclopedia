*** Settings ***
Documentation       UI: «التخريج» in the reader's panel gives the part, page and number of each narration:
...                 it gave the number alone. What is expected for four hadiths, 211 narrations, is kept in
...                 files-to-compare/expected.
Resource            ../../resources/copy.resource
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    takhreej


*** Test Cases ***
Each Narration Has Its Part, Page And Number
    [Documentation]    Sahih al-Bukhari 1 and 7, Sunan Abi Dawud 2367 and Jami al-Tirmidhi 3473: 211 narrations, three of
    ...    them without a number, «2/281».
    [Template]    The Places Should Be The Expected Ones
    5
    11
    92207
    101673

A Number Of Two Parts Is Told From The Part And Page
    [Documentation]    Sunan al-Nasai 75 / 1, of part 1, page 39: on one line, the number after its word. Its card says
    ...    the same.
    Show Takhreej    5
    VAR    ${place: str}=    //a[@href="#/node/63872"]//*[@data-robotframework-id="services-place"]
    Element Text Should Be    xpath:${place}    1/39 برقم 75 / 1
    ${lines: int}=    Execute Javascript
    ...    return document.querySelector('a[href="#/node/63872"] [data-robotframework-id="services-place"]').getClientRects().length
    Should Be Equal As Integers    ${lines}    1
    Execute Javascript
    ...    document.querySelector('a[href="#/node/63872"]').scrollIntoView({block: "center"});
    Mouse Over    xpath://a[@href="#/node/63872"]
    Wait For    reference-card
    Text Should Contain    reference-card    1/39 برقم 75 / 1

The Places With Other Words Are Under Their Own Heading
    [Documentation]    Sahih Ibn Hibban 194: the 15 others that have its words first, then the 10 that do not, سنن أبي داود 1585
    ...    among them.
    Show Fresh    /node/30510
    Press    services-takhreej
    Wait For    services-takhreej-otherwise
    Text Should Contain    services-takhreej-otherwise    10 مواضع بلفظ مختلف
    ${before}=    Execute Javascript
    ...    const rows = [...document.querySelectorAll('[data-robotframework-id="services-content"] .links > li')];
    ...    return rows.findIndex((r) => r.querySelector('[data-robotframework-id="services-takhreej-otherwise"]'));
    Should Be Equal As Integers    ${before}    15
    Bring To Rest    css:[data-robotframework-id="services-takhreej-otherwise"]
    Screenshot In Theme    dark    takhreej-otherwise-dark.png
    Screenshot In Theme    light    takhreej-otherwise-light.png

What Is Copied Has The Same Places
    [Documentation]    «انسخ › التخريج» over the list: the part and page of each narration with its number, the hadith's
    ...    own among them, are the expected ones.
    Show Takhreej    5
    ${copied: str}=    Copied By    services-copy    takhreej    نُسخ التخريج
    ${places: list}=    Evaluate
    ...    [f"{at} برقم {n}" for at, n in re.findall(r"\\((\\d+/\\d+)\\) برقم \\(([^)]*)\\)", $copied)]    modules=re
    ${expected: list}=    The Expected Places    5
    Lists Should Be Equal    ${places}    ${expected}    ignore_order=True

The Lines Of A Small Window
    [Documentation]    1024x600, the app's Arabic digits: nothing past the edge of the page, light and dark.
    [Setup]    Use Arabic Digits
    Set Window Size    1024    600
    Show Takhreej    5
    ${past: int}=    Execute Javascript
    ...    const page = document.querySelector('[data-robotframework-id="services-content"]').getBoundingClientRect();
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-link"] > *')]
    ...    .filter((e) => { const r = e.getBoundingClientRect(); return r.left < page.left - 1 || r.right > page.right + 1; }).length;
    Should Be Equal As Integers    ${past}    0
    Execute Javascript
    ...    document.querySelector('a[href="#/node/63872"]').scrollIntoView({block: "center"});
    Screenshot In Theme    light    takhreej-places-light.png
    Screenshot In Theme    dark    takhreej-places-dark.png
    [Teardown]    Run Keywords    Set Window Size    1280    800    AND    Light Theme And Latin Digits


*** Keywords ***
Show Takhreej
    [Documentation]    The hadith with «التخريج» open in the panel, its narrations shown.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-takhreej
    Wait For    services-chapter

The Expected Places
    [Documentation]    The places of the hadith's narrations, itself among them: «1/39 برقم 75 / 1».
    [Arguments]    ${hadith: str}
    ${json: str}=    Get File    ${FILES_DIR}/expected/takhreej-places.json
    RETURN    ${{ json.loads($json)[$hadith] }}

The Places Should Be The Expected Ones
    [Documentation]    The list, page by page, has the expected places but the hadith's own, which the list leaves out.
    [Arguments]    ${hadith: str}
    ${expected: list}=    The Expected Places    ${hadith}
    ${own: list}=    Api Get    /v1/nodes/cards?ids=${hadith}
    ${own: str}=    Evaluate    f"{$own[0]['part']}/{$own[0]['page']} برقم {$own[0]['number'].strip()}"
    Remove Values From List    ${expected}    ${own}
    Show Takhreej    ${hadith}
    VAR    @{shown}=    @{EMPTY}
    ${pages: int}=    Evaluate    -(-len($expected) // 50)
    FOR    ${page}    IN RANGE    1    ${pages + 1}
        IF    ${page} > 1
            Turn To Page    css:[data-robotframework-id="services-pager"]    ${page}
        END
        ${left: int}=    Evaluate    min(50, len($expected) - 50 * ($page - 1))
        Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    services-link    ${left}
        ${these: list}=    Execute Javascript
        ...    return [...document.querySelectorAll('[data-robotframework-id="services-place"]')].map((e) => e.textContent.trim());
        VAR    @{shown}=    @{shown}    @{these}
    END
    Lists Should Be Equal    ${shown}    ${expected}    ignore_order=True
