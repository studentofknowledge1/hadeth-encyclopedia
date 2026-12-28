*** Settings ***
Documentation       UI: a comment category's name is its own. A second «تصنيف» is refused on the comments screen and in
...                 the comment form with «يوجد تصنيف بهذا الاسم», the name kept in its field to be changed; categories
...                 of one name already in user.db (as an older backup may bring them) are listed and work.
...                 Starts from an empty user.db whatever suites ran before it in the same run.
Resource            ../../resources/ui.resource
Suite Setup         Open On Empty User Data
Suite Teardown      Close The App
Test Tags           ui    comments


*** Variables ***
${TAKEN}        يوجد تصنيف بهذا الاسم


*** Test Cases ***
A Second Category Of A Name Is Refused And The Name Kept
    Show Fresh    /comments
    Enter    comments-category-name    تصنيف
    Press    comments-category-add
    Wait Until Keyword Succeeds    10s    300 ms    Categories Should Be    تصنيف
    Enter    comments-category-name    تصنيف
    Wait For    comments-category-taken
    Text Should Contain    comments-category-taken    ${TAKEN}
    Id Should Be Disabled    comments-category-add
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-name"]' }}    RETURN
    Sleep    1s    reason=a request sent would be answered by now
    Categories Should Be    تصنيف
    ${typed: str}=    Value Of    comments-category-name
    Should Be Equal    ${typed}    تصنيف
    Text Should Contain    comments-category-taken    ${TAKEN}

Another Name Can Then Be Added
    Show Fresh    /comments
    Enter    comments-category-name    تصنيف
    Wait For    comments-category-taken
    Enter    comments-category-name    تصنيف آخر
    Wait For Absent    comments-category-taken
    Press    comments-category-add
    Wait Until Keyword Succeeds    10s    300 ms    Categories Should Be    تصنيف    تصنيف آخر

A New Category Of A Name In Use Is Refused In The Comment Form
    Show Fresh    /node/6983
    Press    viewer-comment
    Enter    comments-body    نص
    Enter    comments-category-new    تصنيف
    Wait For    comments-category-new-taken
    Text Should Contain    comments-category-new-taken    ${TAKEN}
    Id Should Be Disabled    comments-save
    ${typed: str}=    Value Of    comments-category-new
    Should Be Equal    ${typed}    تصنيف
    Categories Should Be    تصنيف    تصنيف آخر

Categories Of One Name Already Kept Are Listed And Work
    [Documentation]    Two «مكرر» put back from a backup (an older one may bring such): both listed,
    ...    each shows its own comment.
    Restore Two Categories Of One Name
    Show Fresh    /comments
    Wait For    comments-category-1
    Wait For    comments-category-2
    Text Should Contain    comments-category-1    مكرر
    Text Should Contain    comments-category-2    مكرر
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-comment    في الأول
    Count Should Be    comments-comment    1
    Press    comments-category-2
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-comment    في الثاني
    Count Should Be    comments-comment    1


*** Keywords ***
Open On Empty User Data
    [Documentation]    Start the app on the comments screen with nothing in user.db.
    Open The App On    /comments
    Clear The User Data
    Show Fresh    /comments

Categories Should Be
    [Documentation]    user.db holds these categories, by name, in the order they were made (GET /v1/user/export).
    [Arguments]    @{names: str}
    ${data}=    The User Data
    ${have}=    Evaluate    [c["name"] for c in $data["categories"]]
    Should Be Equal    ${have}    ${names}

Restore Two Categories Of One Name
    [Documentation]    Replace user.db with a backup of two categories named «مكرر», a comment in each (POST
    ...    /v1/user/restore through the talib scheme).
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const comment = (id, category_id, body) => ({ id, category_id, node_id: 6983, label: "", body, node_known: null, created_at: "" });
    ...    const backup = {
    ...    categories: [1, 2].map((id) => ({ id, parent_id: null, name: "مكرر", source_id: String(id) })),
    ...    comments: [comment(1, 1, "في الأول"), comment(2, 2, "في الثاني")],
    ...    scopes: [], settings: {}, import_log: [],
    ...    };
    ...    fetch(user + "restore", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(backup) })
    ...    .then((r) => done(r.ok ? "ok" : String(r.status)), (e) => done(String(e)));
    Should Be Equal    ${result}    ok
