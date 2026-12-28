*** Settings ***
Documentation       UI: «الشواهد» gives the witnesses under the man each is from, with part, page and number.
...                 What is expected for Sahih al-Bukhari 7 is kept in files-to-compare/expected: its men and their
...                 hadiths, in order; a hadith from two men is under each.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Resource            ../../variables/content-db.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/11
Suite Teardown      Close The App
Test Tags           ui    services


*** Test Cases ***
The Witnesses Are Under The Men They Are From
    [Documentation]    Sahih al-Bukhari 7: خالد بن الوليد، إبراهيم النخعي، مجاهد، أبو بكر الصديق, 19 references of 14
    ...    hadiths, and Sahih al-Bukhari 1: عبد الله بن مسعود alone.
    ${json}=    Get File    ${FILES_DIR}/expected/witnesses-bukhari-7.json
    Show Witnesses    11
    ${shown}=    Shown Witnesses
    Should Be Equal    ${shown}    ${{ json.loads($json) }}
    Show Witnesses    5
    ${shown}=    Shown Witnesses
    Should Be Equal    ${shown}    ${{ [["عبد الله بن مسعود", ["9/103 برقم 8540"]]] }}

A Man Opens His Entry
    [Documentation]    The name over his hadiths is a link, as a narrator's name is everywhere.
    Show Witnesses    11
    Click Element    css:[data-robotframework-id="services-witness-narrator"]
    Wait Until Keyword Succeeds    10s    200ms    Address Should Be    \#/narrator/1764

A Long List Names The Man At The Head Of Each Page
    [Documentation]    Sunan Abi Dawud 2367 (23 men, 183 references): each page names the men of its 50 references, the
    ...    second beginning with the man the first ends with.
    ${groups}=    Api Get    /v1/hadith/92207/witnesses
    ${from}=    Evaluate    [str(g["narrator_id"]) for g in $groups for _ in g["hadith_ids"]]
    Should Be Equal    ${{ (len($groups), len($from)) }}    ${{ (23, 183) }}
    Should Be Equal    ${from}[49]    ${from}[50]    the man of the 50th and the 51st: the pages part his hadiths
    Show Witnesses    92207
    Men Should Be    ${from}[:50]
    Turn To Page    css:[data-robotframework-id="services-pager"]    2
    Wait Until Keyword Succeeds    10s    200ms    Men Should Be    ${from}[50:100]

The Witnesses Read In The Three Themes
    [Documentation]    Screenshots of the list, light, dark and calm, in the app's Arabic digits: «٤/١٠٥ برقم ٣٨٠٦».
    [Setup]    Use Arabic Digits
    Show Witnesses    11
    Element Should Contain    css:[data-robotframework-id="services-witness-place"]    ٤/١٠٥ برقم ٣٨٠٦
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    witnesses-light.png
    Screenshot In Theme    dark    witnesses-dark.png
    Screenshot In Theme    calm    witnesses-calm.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Witnesses
    [Documentation]    The hadith with «الشواهد» open in the panel.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-shawahed
    Wait For    services-link

Shown Witnesses
    [Documentation]    The men of the page in their order, each [name, [reference, …]].
    ${rows}=    Execute Javascript
    ...    const one = (e, id) => e.querySelector('[data-robotframework-id="' + id + '"]')?.textContent ?? null;
    ...    const plain = (t) => t && t.replace(/\\u200c/g, "").replace(/\\s+/g, " ").trim();
    ...    const men = [];
    ...    for (const row of document.querySelectorAll('[data-robotframework-id="services-content"] .links > li')) {
    ...    const man = plain(one(row, "services-witness-narrator"));
    ...    if (man !== null || men.length === 0) men.push([man, []]);
    ...    men[men.length - 1][1].push(plain(one(row, "services-witness-place")));
    ...    }
    ...    return men;
    RETURN    ${rows}

Men Should Be
    [Documentation]    The men named on the page: those the references are from, each once over a run of his.
    [Arguments]    ${from: list}
    ${shown}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-witness-narrator"]')]
    ...    .map((a) => a.getAttribute("href").replace("#/narrator/", ""));
    ${expected}=    Evaluate    [m for i, m in enumerate($from) if i == 0 or $from[i - 1] != m]
    Should Be Equal    ${shown}    ${expected}

Address Should Be
    [Documentation]    The hash of the page shown.
    [Arguments]    ${hash: str}
    ${now: str}=    Execute Javascript    return location.hash
    Should Be Equal    ${now}    ${hash}
