*** Settings ***
Documentation       UI: «متن مجمع» numbers what the other narrations add and gives where each addition is from.
...                 What is expected for Sahih al-Bukhari 1 and 7 is kept in files-to-compare/expected: each
...                 addition's number, its books and the part, page and number of each hadith, in order.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Resource            ../../variables/content-db.resource
Library             OperatingSystem
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    services


*** Test Cases ***
Each Addition Has Its Sources
    [Documentation]    Sahih al-Bukhari 1 (15 additions, 147 sources) and 7 (246 and 730, five pages): the numbers in the
    ...    text run from 1 on, one an addition, and each has the expected sources in order.
    [Template]    Sources Are The Expected Ones
    5    merged-text-bukhari-1    15    147
    11    merged-text-bukhari-7    246    730

A Number Opens Its Sources Beside It And A Source Its Hadith
    [Documentation]    «يا أيها الناس (١)» of Sahih al-Bukhari 1 is from Sahih al-Bukhari 6953 and Musnad al-Tayalisi 37:
    ...    the number shows both where the reader is, and the first opens its hadith.
    Show Merged Text    5
    Open The Sources Of    1
    ${shown}=    Sources Inside    [data-robotframework-id="compound-popover"]
    ${expected}=    Evaluate
    ...    [["صحيح البخاري", ["9/22 برقم 6953"]], ["مسند الطيالسي", ["1/41 برقم 37"]]]
    Should Be Equal    ${shown}    ${expected}
    Click Element    css:[data-robotframework-id="compound-popover"] [data-robotframework-id="compound-source"]
    Wait Until Keyword Succeeds    10s    200ms    Address Should Be    \#/node/10720

The Narration The Text Begins From Is Named
    [Documentation]    «الرواية الأصلية» of Sahih al-Bukhari 1's: Sharh Mushkil al-Athar 13/106, number 5106.
    Show Merged Text    5
    ${shown}=    Sources Inside    [data-robotframework-id="compound-base"]
    Should Be Equal    ${shown}    ${{ [["شرح مشكل الآثار", ["13/106 برقم 5106"]]] }}

The Longest Text Is Numbered To Its End
    [Documentation]    The text with the most additions (775, of Sahih al-Bukhari 1557): the last number opens its
    ...    sources, those of the last page of the list.
    Show Merged Text    2554
    ${numbers}=    Numbers In The Text
    Should Be Equal    ${numbers}    ${{ list(range(1, 776)) }}
    Open The Sources Of    775
    ${shown}=    Sources Inside    [data-robotframework-id="compound-popover"]
    Should Not Be Empty    ${shown}
    Press Keys    None    ESCAPE
    Turn To Page    css:[data-robotframework-id="compound-pager"]    16
    ${listed}=    Sources Inside    [data-robotframework-id="compound-sources-of"][data-number="775"]
    Should Be Equal    ${listed}    ${shown}

A Text Without Additions Has No Numbers
    [Documentation]    Sunan Ibn Majah 3169: its narrations are the same, which the data says after the text; it is set
    ...    apart from the text, with no number and no list.
    Show Merged Text    112395
    ${numbers}=    Numbers In The Text
    Should Be Empty    ${numbers}
    Element Should Not Contain    css:[data-robotframework-id="compound-text"]    متطابق
    Element Should Contain    css:[data-robotframework-id="compound-note"]    متطابق
    Page Should Not Contain Element    css:[data-robotframework-id="compound-sources"]

The Merged Text Reads In The Three Themes
    [Documentation]    Screenshots with a number open, light, dark and calm, in the app's Arabic digits: «(١)».
    [Setup]    Use Arabic Digits
    Show Merged Text    5
    Element Should Contain    css:[data-robotframework-id="compound-number-1"]    (١)
    Open The Sources Of    1
    Screenshot In Theme    light    merged-text-sources-light.png
    Screenshot In Theme    dark    merged-text-sources-dark.png
    Screenshot In Theme    calm    merged-text-sources-calm.png
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Merged Text
    [Documentation]    The hadith with «متن مجمع» open in the panel.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Press    services-compound_matn
    Wait For    services-content
    Wait Until Element Is Visible    css:[data-robotframework-id="services-text"]    timeout=10s

Open The Sources Of
    [Documentation]    Click an addition's number. A scroll closes what is open beside a number, and the driver clicks
    ...    in the very frame of the scroll that brings the number into view: that scroll is over first.
    [Arguments]    ${number: int}
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    document.querySelector('[data-robotframework-id="compound-number-${number}"]').scrollIntoView({block: "center"});
    ...    requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done)));
    Click Element    css:[data-robotframework-id="compound-number-${number}"]
    Wait For    compound-popover

Sources Are The Expected Ones
    [Documentation]    Every page of the list, against the expected one.
    [Arguments]    ${hadith: str}    ${file: str}    ${additions: int}    ${sources: int}
    ${json}=    Get File    ${FILES_DIR}/expected/${file}.json
    ${expected}=    Evaluate    json.loads($json)    modules=json
    Show Merged Text    ${hadith}
    ${numbers}=    Numbers In The Text
    Should Be Equal    ${numbers}    ${{ list(range(1, $additions + 1)) }}
    VAR    @{shown}=    @{EMPTY}
    ${pages: int}=    Evaluate    -(-$additions // 50)
    FOR    ${page}    IN RANGE    1    ${pages + 1}
        IF    ${pages} > 1
            Wait Until Keyword Succeeds    10s    300ms    Turn To Page
            ...    css:[data-robotframework-id="compound-pager"]    ${page}
        END
        ${rows}=    Listed Additions
        Append To List    ${shown}    @{rows}
    END
    Should Be Equal    ${shown}    ${expected}
    Should Be Equal    ${{ sum(len(b[1]) for a in $shown for b in a[1]) }}    ${sources}

Numbers In The Text
    [Documentation]    The numbers of the additions, in the text's order.
    ${numbers}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id^="compound-number-"]')]
    ...    .map((n) => Number(n.textContent.replace(/[^0-9]/g, "")));
    RETURN    ${numbers}

Listed Additions
    [Documentation]    The additions of the page shown under the text: each [number, [[book, [reference, …]], …]].
    ${rows}=    Execute Javascript
    ...    const all = (e, id) => [...e.querySelectorAll('[data-robotframework-id="' + id + '"]')];
    ...    return all(document, "compound-sources-of").map((o) => [Number(o.dataset.number), all(o, "compound-book")
    ...    .map((b) => [b.querySelector("b").textContent, all(b, "compound-source").map((s) => s.textContent)])]);
    RETURN    ${rows}

Sources Inside
    [Documentation]    The sources inside an element (a css selector): [[book, [reference, …]], …].
    [Arguments]    ${selector: str}
    ${books}=    Execute Javascript
    ...    const all = (e, id) => [...e.querySelectorAll('[data-robotframework-id="' + id + '"]')];
    ...    return all(document.querySelector(arguments[0]), "compound-book")
    ...    .map((b) => [b.querySelector("b").textContent, all(b, "compound-source").map((s) => s.textContent)]);
    ...    ARGUMENTS    ${selector}
    RETURN    ${books}

Address Should Be
    [Documentation]    The hash of the page shown.
    [Arguments]    ${hash: str}
    ${now: str}=    Execute Javascript    return location.hash
    Should Be Equal    ${now}    ${hash}
