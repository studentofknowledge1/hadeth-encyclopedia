*** Settings ***
Documentation       UI: «انسخ أو اطبع» over a category's page: all its hadiths as one sheet, with their rulings and the
...                 comments of the user. A category of 100 hadiths, of which the page shows some.
...                 What is printed is drawn on the screen (Colours.py): no window of the system's is opened.
Library             String
Library             ../../resources/libraries/Colours.py
Resource            ../../resources/copy.resource
Resource            ../../resources/ui.resource
Suite Setup         Open On A Full Category
Suite Teardown      Close The App
Test Tags           ui    comments    copy


*** Variables ***
${NAME}             درس الجمعة


*** Test Cases ***
The Whole Category Is Copied
    [Documentation]    Each with its matn from the Companion, its reference, the ruling and the comment, in the page's
    ...    order; the comment left empty is not said.
    Show Fresh    /comments
    Press    comments-category-1
    ${text}=    Copied By    comments-sheet    copy    نُسخ
    ${texts}=    Split String    ${text}    \n\n
    Should Be Equal    ${texts}[0]    ${NAME}
    Length Should Be    ${texts}    101
    ${lines}=    Split To Lines    ${texts}[1]
    Should Start With    ${lines}[0]    1. عن ثوبان أن رسول الله صلى الله عليه وسلم قال
    Should Be Equal    ${lines}[1]    (جامع الترمذي، حديث 1187، جزء 2 صفحة 478)
    Should Be Equal    ${lines}[2]    الترمذي: «هذا حديث حسن» (جامع الترمذي، حديث 1187، جزء 2 صفحة 478)
    Should Be Equal    ${lines}[3]    التعليق: للخطبة الثانية
    Should Not Contain    ${texts}[2]    التعليق
    Should Start With    ${texts}[100]    100.
    Should Not Contain    ${text}    <

The Whole Category Is Printed
    [Documentation]    The sheet alone is on the paper, all the hadiths on it, and it is gone after.
    Show Fresh    /comments
    Press    comments-category-1
    Hold The Printer
    Open The Menu    comments-sheet
    Click Element    css:[data-robotframework-id="comments-sheet-print"]
    Wait Until Page Contains Element    css:[data-robotframework-id="comments-sheet-printed"]    timeout=10s
    Wait Until Keyword Succeeds    5s    100 ms    The Printer Was Asked
    ${n}=    Execute Javascript    return document.querySelectorAll('.print-sheet li').length;
    Should Be Equal As Integers    ${n}    100
    Element Should Not Be Visible    css:[data-robotframework-id="comments-sheet-printed"]
    Draw As Printed
    Element Should Be Visible    css:[data-robotframework-id="comments-sheet-printed"]
    Element Should Not Be Visible    css:[data-robotframework-id="comments-screen"]
    Element Should Contain    css:[data-robotframework-id="comments-sheet-printed"]    ${NAME}
    Capture Page Screenshot    category-sheet-printed.png
    Execute Javascript    window.dispatchEvent(new Event("afterprint"));
    Wait For Absent    comments-sheet-printed


*** Keywords ***
Open On A Full Category
    [Documentation]    The app on a category of 100 hadiths: جامع الترمذي 1187 with a comment, مسند أحمد 15101 and 98 of
    ...    صحيح مسلم without one.
    Open The App On    /comments
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const ids = [98283, 165381, ...Array.from({ length: 98 }, (_, i) => 15700 + i)];
    ...    const comments = ids.map((node_id, i) => ({ id: i + 1, category_id: 1, node_id, label: "",
    ...    body: i === 0 ? "للخطبة الثانية" : "", node_known: null, created_at: "" }));
    ...    const backup = { categories: [{ id: 1, parent_id: null, name: arguments[0], source_id: null }],
    ...    comments, scopes: [], settings: {}, import_log: [] };
    ...    fetch(user + "restore", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(backup) })
    ...    .then((r) => done(r.ok ? "ok" : String(r.status)), (e) => done(String(e)));
    ...    ARGUMENTS    ${NAME}
    Should Be Equal    ${result}    ok

Hold The Printer
    [Documentation]    What is printed from now on is only counted in window.__printed.
    Execute Javascript    window.__printed = 0; window.print = () => { window.__printed += 1; };

The Printer Was Asked
    [Documentation]    The app asked once for the system's print window.
    ${n}=    Execute Javascript    return window.__printed;
    Should Be Equal As Integers    ${n}    1
