*** Settings ***
Documentation       UI: «الربط بالمخالف» says of each text whether the hadith is الأصل or المخالف there (الناسخ or
...                 المنسوخ in الاعتبار في الناسخ والمنسوخ), as the text's markup wraps the hadith's passage, and names
...                 each hadith quoted in the text by its role. Sahih al-Bukhari 7
...                 (node 11): in شرح مشكل الآثار 1/444 (node 297560) the مخالف of four أصل passages, in 5/229 (node
...                 298046) the أصل; each text once, though the data gives the مخالف's
...                 passage twice (types 11 and 12).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/11
Suite Teardown      Close The App
Test Tags           ui    services


*** Variables ***
${KISRA}        [data-robotframework-id="services-text"]:has([data-robotframework-id="services-text-ref"][data-node="297560"])


*** Test Cases ***
Each Text Says The Hadith's Role In It
    [Documentation]    The texts as /v1/hadith/11/service-texts gives them, each once, each with the role of the
    ...    hadith's passage after its reference: «المخالف» in 1/444, «الأصل» in 5/229.
    ${texts}=    Api Get    /v1/hadith/11/service-texts?types=11,12,13,14
    Should Be Equal As Integers    ${{ len($texts) }}    2
    Show Section
    ${shown}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-text"]')].map((t) => [
    ...    t.querySelector('[data-robotframework-id="services-text-ref"]').dataset.node,
    ...    [...t.querySelectorAll('[data-robotframework-id="services-text-role"]')].map((r) => r.dataset.role + " " + r.textContent.trim())]);
    ${expected}=    Evaluate    [[str(t["id"]), [r["role"] + " ال" + r["role"] for r in t["roles"]]] for t in $texts]
    Lists Should Be Equal    ${shown}    ${expected}
    Lists Should Be Equal    ${{ [s[1] for s in $shown] }}    ${{ [["مخالف المخالف"], ["أصل الأصل"]] }}

The Hadiths Quoted In A Text Are Named By Their Role
    [Documentation]    In 1/444 the four أصل passages and the hadith's own, the مخالف, each after its label; the label
    ...    before the passage marked is «المخالف» (screenshots kept, light and dark, in the app's Arabic digits).
    [Setup]    Use Arabic Digits
    Show Section
    ${labels}=    Execute Javascript
    ...    const t = document.querySelector('${KISRA}');
    ...    return [...t.querySelectorAll('[data-robotframework-id="text-role"]')].map((r) => r.textContent.trim());
    Lists Should Be Equal    ${labels}    ${{ ["الأصل"] * 4 + ["المخالف"] }}
    ${before_passage}=    Execute Javascript
    ...    const t = document.querySelector('${KISRA}');
    ...    const p = t.querySelector('[data-robotframework-id="viewer-passage"]');
    ...    p.scrollIntoView({block: "center"});
    ...    return p.closest('.role-of').querySelector('[data-robotframework-id="text-role"]').textContent.trim();
    Should Be Equal    ${before_passage}    المخالف
    Keep Screenshots    mukhtalaf-roles
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Keep Screenshots    mukhtalaf-head
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Section
    [Documentation]    Sahih al-Bukhari 7 with «الربط بالمخالف» open in the panel.
    Show Fresh    /node/11
    Press    services-mukhtalaf
    Wait For    services-text-role

Keep Screenshots
    [Documentation]    The window as it is, light and dark (<name>-light.png, <name>-dark.png).
    [Arguments]    ${name: str}
    Screenshot In Theme    light    ${name}-light.png
    Screenshot In Theme    dark    ${name}-dark.png
