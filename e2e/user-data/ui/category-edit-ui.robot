*** Settings ***
Documentation       UI: the user's own data is theirs to change on the comments screen. A category is renamed in place
...                 (Enter saves, Escape cancels; another category's name is refused as it is typed, the name kept in
...                 its field; its own name allowed), moved under another category and back to the top (itself and the
...                 categories it holds are not offered: no cycle); a comment is moved to another category from its
...                 form; a scope's name and books are changed (another scope's name refused). The program's own
...                 categories (the books') are not touched here. Starts from a backup of its own put in user.db,
...                 whatever suites ran before it in the same run; the tests run in order.
Resource            ../../resources/ui.resource
Suite Setup         Open On The Suite's Data
Suite Teardown      Close The App
Test Tags           ui    comments


*** Variables ***
${TAKEN}            يوجد تصنيف بهذا الاسم
${SCOPE_TAKEN}      يوجد مجال بهذا الاسم


*** Test Cases ***
A Category Is Renamed In Place And Enter Saves
    Show Fresh    /comments
    Press    comments-category-edit-1
    ${typed: str}=    Value Of    comments-category-rename
    Should Be Equal    ${typed}    أصول
    Enter    comments-category-rename    قواعد
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-rename"]' }}    RETURN
    Wait For Absent    comments-category-form
    Wait Until Keyword Succeeds    10s    300 ms    Categories Should Be    قواعد    فروع    مسائل
    Text Should Contain    comments-category-1    قواعد

Another Category's Name Is Refused And The Name Kept
    Show Fresh    /comments
    Press    comments-category-edit-2
    Enter    comments-category-rename    قواعد
    Wait For    comments-category-rename-taken
    Text Should Contain    comments-category-rename-taken    ${TAKEN}
    Id Should Be Disabled    comments-category-save
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-rename"]' }}    RETURN
    Sleep    1s    reason=a request sent would be answered by now
    Categories Should Be    قواعد    فروع    مسائل
    ${typed: str}=    Value Of    comments-category-rename
    Should Be Equal    ${typed}    قواعد
    Text Should Contain    comments-category-rename-taken    ${TAKEN}

Escape Cancels A Rename
    Show Fresh    /comments
    Press    comments-category-edit-2
    Enter    comments-category-rename    اسم لا يحفظ
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-rename"]' }}    ESCAPE
    Wait For Absent    comments-category-form
    Text Should Contain    comments-category-2    فروع
    Categories Should Be    قواعد    فروع    مسائل

Its Own Name Is Allowed
    Show Fresh    /comments
    Press    comments-category-edit-2
    Enter    comments-category-rename    ${SPACE}فروع${SPACE}
    Wait For    comments-category-save
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="comments-category-rename-taken"]' }}
    Id Should Be Enabled    comments-category-save
    Press    comments-category-save
    Wait For Absent    comments-category-form
    Categories Should Be    قواعد    فروع    مسائل

A Category Moves Under Another And Back To The Top
    Show Fresh    /comments
    Press    comments-category-edit-1
    Choose Option    comments-category-parent    فروع
    Press    comments-category-save
    Wait For Absent    comments-category-form
    Wait Until Keyword Succeeds    10s    300 ms    Parent Should Be    1    ${2}
    Depth Should Be    1    1
    Press    comments-category-edit-1
    Choose Option    comments-category-parent    في الأعلى
    Press    comments-category-save
    Wait For Absent    comments-category-form
    Wait Until Keyword Succeeds    10s    300 ms    Parent Should Be    1    ${None}
    Depth Should Be    1    0

A Cycle Is Not Offered
    [Documentation]    فروع holds مسائل: neither is offered as where فروع may go; the top and قواعد are.
    Show Fresh    /comments
    Depth Should Be    3    1
    Press    comments-category-edit-2
    ${offered: list}=    Options Of    comments-category-parent
    Should Be Equal    ${offered}    ${{ ["في الأعلى", "قواعد"] }}
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-rename"]' }}    ESCAPE
    Wait For Absent    comments-category-form

A Comment Moves To Another Category
    Show Fresh    /comments
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    comments-comment    1
    Press    comments-edit
    Wait For    comments-category-pick
    Wait Until Keyword Succeeds    10s    300 ms    Selected Category Should Be    قواعد
    Choose Option    comments-category-pick    فروع
    Press    comments-save
    Wait Until Keyword Succeeds    10s    300 ms    Comment Category Should Be    ${2}
    Wait Until Keyword Succeeds    10s    300 ms    Count Should Be    comments-comment    0
    Press    comments-category-2
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-comment    تعليق ينقل

A Scope's Name And Books Are Changed
    Show Fresh    /comments
    Press    comments-tab-scopes
    Press    comments-scope-edit-1
    Enter    comments-scope-rename    مجال الصحيحين
    Check Books    comments-scope-rebooks    صحيح البخاري    صحيح مسلم
    Wait For    comments-scope-form
    Press    comments-scope-save
    Wait For Absent    comments-scope-form
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-scope-1    مجال الصحيحين
    # a space between its name and its books
    Text Should Contain    comments-scope-1    مجال الصحيحين صحيح البخاري
    Text Should Contain    comments-scope-books-1    صحيح مسلم
    ${data}=    The User Data
    ${books}=    Evaluate    len(json.loads($data["scopes"][0]["definition"])["books"])    modules=json
    Should Be Equal As Integers    ${books}    2
    Should Be Equal    ${data}[scopes][0][name]    مجال الصحيحين

Another Scope's Name Is Refused
    Show Fresh    /comments
    Press    comments-tab-scopes
    Press    comments-scope-edit-2
    Enter    comments-scope-rename    مجال الصحيحين
    Wait For    comments-scope-rename-taken
    Text Should Contain    comments-scope-rename-taken    ${SCOPE_TAKEN}
    Id Should Be Disabled    comments-scope-save
    Press Keys    ${{ 'css:[data-robotframework-id="comments-scope-rename"]' }}    ESCAPE
    Wait For Absent    comments-scope-form
    Text Should Contain    comments-scope-2    مجال ثان

The Controls Read In Arabic Digits
    [Documentation]    The app's own digits: the counts of the categories in ٠١٢٣ beside the controls (a screenshot is
    ...    kept in the output folder to look at).
    Use Arabic Digits
    Show Fresh    /comments
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-category-2    ١
    Press    comments-category-edit-1
    Choose Option    comments-category-parent    فروع
    Capture Page Screenshot    category-edit-arabic-digits.png
    Press Keys    ${{ 'css:[data-robotframework-id="comments-category-rename"]' }}    ESCAPE
    Wait For Absent    comments-category-form
    Use Latin Digits


*** Keywords ***
Open On The Suite's Data
    [Documentation]    Start the app on the comments screen with this suite's backup in user.db.
    Open The App On    /comments
    Restore The Suite's Data
    Show Fresh    /comments

Restore The Suite's Data
    [Documentation]    Replace user.db with a backup (POST /v1/user/restore through the talib scheme): أصول (1) with a
    ...    comment, فروع (2) holding مسائل (3), and two scopes without books.
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const cat = (id, parent_id, name) => ({ id, parent_id, name, source_id: null });
    ...    const scope = (id, name) => ({ id, name, book_kind: 0, definition: JSON.stringify({ books: [] }) });
    ...    const backup = {
    ...    categories: [cat(1, null, "أصول"), cat(2, null, "فروع"), cat(3, 2, "مسائل")],
    ...    comments: [{ id: 1, category_id: 1, node_id: 6983, label: "", body: "تعليق ينقل", node_known: null, created_at: "" }],
    ...    scopes: [scope(1, "مجال أول"), scope(2, "مجال ثان")], settings: {}, import_log: [],
    ...    };
    ...    fetch(user + "restore", { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(backup) })
    ...    .then((r) => done(r.ok ? "ok" : String(r.status)), (e) => done(String(e)));
    Should Be Equal    ${result}    ok

Categories Should Be
    [Documentation]    user.db holds these categories, by name, in the order they were made (GET /v1/user/export).
    [Arguments]    @{names: str}
    ${data}=    The User Data
    ${have}=    Evaluate    [c["name"] for c in $data["categories"]]
    Should Be Equal    ${have}    ${names}

Parent Should Be
    [Documentation]    The category with the id is under the given parent in user.db (None: at the top).
    [Arguments]    ${id: int}    ${parent: int | None}
    ${data}=    The User Data
    ${have}=    Evaluate    next(c["parent_id"] for c in $data["categories"] if c["id"] == ${id})
    Should Be Equal    ${have}    ${parent}

Depth Should Be
    [Documentation]    The category's row on the screen sits at that depth of the tree.
    [Arguments]    ${id: int}    ${depth: str}
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be
    ...    css:[data-robotframework-id="comments-category-row-${id}"]    data-depth    ${depth}

Selected Category Should Be
    [Documentation]    The comment form's category list shows the category with the name chosen.
    [Arguments]    ${name: str}
    Text Should Be    comments-category-pick    ${name}

Comment Category Should Be
    [Documentation]    The suite's comment is in the category with the id in user.db.
    [Arguments]    ${category: int}
    ${data}=    The User Data
    Should Be Equal As Integers    ${data}[comments][0][category_id]    ${category}
