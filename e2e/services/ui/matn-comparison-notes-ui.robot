*** Settings ***
Documentation       UI: «مقارنة متون» gives each compared hadith the note of its pairs, how its text stands to this
...                 hadith's («بمعناه مطولا.»، «من غير ذكر هذا اللفظ.»), the closest texts first.
...                 Abu Dawud 1 (node 89054): 12293 «بمعناه مطولا.», 12291 «من غير ذكر هذا اللفظ.».
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/89054
Suite Teardown      Close The App
Test Tags           ui    services


*** Test Cases ***
Each Compared Hadith Shows Its Note
    [Documentation]    The first page's hadith (the first 50, the closest texts first), each with the notes of its
    ...    pairs as /v1/matn-comparisons/89054 gives them (each note once, a blank one none), the intro over the list.
    ${pairs}=    Api Get    /v1/matn-comparisons/89054
    Show Section
    ${shown}=    Shown Notes
    ${expected}=    Expected Notes    ${pairs}
    Should Be Equal    ${shown}    ${expected}[:50]
    Should Be Equal    ${{ dict((s, n) for s, n in $shown)["12293"] }}    ${{ ["بمعناه مطولا."] }}
    Element Should Be Visible    css:[data-robotframework-id="services-comparison-intro"]

The Closest Texts Come First On Every Page
    [Documentation]    The hadith come by their first pair's sort, the
    ...    closest first («بمثله مطولا.» 26 before «بمعناه مطولا.» 50 and «من غير ذكر هذا اللفظ.» 54), the same
    ...    rank by id; the second page goes on where the first ends, 12291 on it.
    ${pairs}=    Api Get    /v1/matn-comparisons/89054
    ${expected}=    Expected Notes    ${pairs}
    Show Section
    ${shown}=    Shown Notes
    Should Be Equal    ${shown}[0]    ${{ ["23189", ["بمثله مطولا."]] }}
    Should Be Equal    ${shown}    ${expected}[:50]
    Turn To Page    css:[data-robotframework-id="services-pager"]    2
    Wait Until Keyword Succeeds    10s    200ms    Page Shows    ${expected}[50:100]
    Should Contain    ${expected}[50:100]    ${{ ["12291", ["من غير ذكر هذا اللفظ."]] }}

The Notes Read In Both Themes
    [Documentation]    Screenshots of the list with its notes, light and dark, in the app's Arabic digits.
    [Setup]    Use Arabic Digits
    Show Section
    Execute Javascript
    ...    document.querySelector('[data-robotframework-id="services-kinds"]').scrollIntoView({block: "start"});
    Screenshot In Theme    light    matn-comparison-notes-light.png
    Screenshot In Theme    dark    matn-comparison-notes-dark.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Section
    [Documentation]    Abu Dawud 1 with «مقارنة متون» open in the panel.
    Show Fresh    /node/89054
    Press    services-matn_comparison
    Wait For    services-comparison-note

Shown Notes
    [Documentation]    The page's hadith in their order, each [id, its notes].
    ${shown}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-link"]')].map((a) => [
    ...    a.getAttribute("href").replace("#/node/", ""),
    ...    [...a.querySelectorAll('[data-robotframework-id="services-comparison-note"]')].map((n) => n.textContent.trim())]);
    RETURN    ${shown}

Page Shows
    [Documentation]    The page shows these hadith with their notes, in this order.
    [Arguments]    ${expected: list}
    ${shown}=    Shown Notes
    Should Be Equal    ${shown}    ${expected}

Expected Notes
    [Documentation]    The hadith of the pairs, each once, the closest first: by the sort of its first pair, the same
    ...    sort by id; each with its pairs' notes once (spaces single, none before the full stop; a blank note none).
    [Arguments]    ${pairs: list}
    VAR    &{notes}=    &{EMPTY}
    VAR    &{rank}=    &{EMPTY}
    FOR    ${p}    IN    @{pairs}
        VAR    ${slave: str}=    ${p}[slave]
        IF    $slave not in $notes
            Set To Dictionary    ${notes}    ${slave}=${{ [] }}
            Set To Dictionary    ${rank}    ${slave}=${p}[sort]
        END
        ${note: str}=    Evaluate    re.sub(r" \\.", ".", re.sub(r"\\s+", " ", $p["note"] or "")).strip()    modules=re
        IF    $note and $note not in $notes[$slave]    Append To List    ${notes}[${slave}]    ${note}
    END
    ${order}=    Evaluate    sorted(n, key=lambda s: (r[s], int(s)))    namespace=${{ {"n": $notes, "r": $rank} }}
    RETURN    ${{ [[s, $notes[s]] for s in $order] }}
