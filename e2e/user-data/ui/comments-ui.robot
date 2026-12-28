*** Settings ***
Documentation       UI: categories, comments and scopes are added, changed and deleted.
...                 One scenario in order (a comment is added, then changed, then deleted): its tests are not meant
...                 to run alone. It starts from an empty user.db whatever suites ran before it in the same run.
Resource            ../../resources/ui.resource
Suite Setup         Open On Empty User Data
Suite Teardown      Close The App
Test Tags           ui    comments


*** Test Cases ***
The Screen Starts Empty
    Show Fresh    /comments
    Wait For    comments-screen
    ${n}=    Count Of    comments-comment
    Should Be Equal As Integers    ${n}    0

Adding A Category Needs A Name
    Show Fresh    /comments
    Id Should Be Disabled    comments-category-add

A Category Is Added
    Show Fresh    /comments
    Enter    comments-category-name    فوائد
    Press    comments-category-add
    Wait For    comments-category-1

The Comment Form Opens From The Viewer
    Show Fresh    /node/6983
    Press    viewer-comment
    Wait For    comments-body

Saving Needs A Free Name For A New Category And No Text
    Show Fresh    /node/6983
    Press    viewer-comment
    Id Should Be Enabled    comments-save
    Enter    comments-category-new    فوائد
    Id Should Be Disabled    comments-save

A Hadith Is Kept In A Category Without A Comment
    [Documentation]    A hadith is put in a category with nothing to say of it: it is on the
    ...    category's page and said over its text. Deleted, for the counts of the tests after.
    Show Fresh    /node/6983
    Press    viewer-comment
    Pick Category
    Press    comments-save
    Wait For    viewer-notes
    Text Should Contain    viewer-notes    في تصنيف «فوائد»
    Show Fresh    /comments
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    1
    Capture Page Screenshot    comments-category-alone.png
    Press    comments-delete
    Press    comments-delete
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    0

A Comment Is Added From The Viewer
    Show Fresh    /node/6983
    Press    viewer-comment
    Pick Category
    Enter    comments-label    ملاحظة
    Enter    comments-body    نص التعليق
    Press    comments-save
    Wait For    viewer-notes
    Show Fresh    /comments
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    1

A New Category Can Be Made While Commenting
    Show Fresh    /node/6983
    Press    viewer-comment
    Enter    comments-category-new    أحكام
    Enter    comments-body    تعليق في تصنيف جديد
    Press    comments-save
    Wait For    viewer-notes
    Show Fresh    /comments
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    2

The Comment Is Shown With Its Label
    Show Fresh    /comments
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-comment    نص التعليق
    Text Should Contain    comments-comment    ملاحظة

A Comment Is Changed
    Show Fresh    /comments
    Press    comments-category-1
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    1
    Press    comments-edit
    Enter    comments-body    نص معدل
    Press    comments-save
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-comment    نص معدل

A Comment Is Deleted After A Second Click
    Show Fresh    /comments
    Press    comments-category-1
    Press    comments-delete
    Comment Count Should Be    1
    Press    comments-delete
    Wait Until Keyword Succeeds    10s    300 ms    Comment Count Should Be    0

A Scope Is Added And Deleted
    Show Fresh    /comments
    Press    comments-tab-scopes
    Enter    comments-scope-name    مجال حر
    Press    comments-scope-add
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    comments-scopes    مجال حر
    Press    comments-scope-delete-1
    Press    comments-scope-delete-1
    Wait Until Keyword Succeeds    10s    300 ms    Run Keyword And Expect Error    *    Text Should Contain    comments-scopes    مجال حر

Deleting A Category Removes Its Comments
    [Documentation]    A category that holds a comment is deleted with it.
    Show Fresh    /node/6983
    Press    viewer-comment
    Pick Category
    Enter    comments-body    يُحذف مع تصنيفه
    Press    comments-save
    Wait For Absent    comments-body
    ${data}=    The User Data
    Should Not Be Empty    ${data}[comments]    no category with comments
    VAR    ${id}=    ${data}[comments][0][category_id]
    ${before}=    User Comments In Category    ${id}
    Show Fresh    /comments
    Press    comments-category-delete-${id}
    Press    comments-category-delete-${id}
    Wait For Absent    comments-category-${id}
    ${after}=    User Comments In Category    ${id}
    Should Be True    ${before} > 0 and ${after} == 0    ${before} comments before, ${after} after


*** Keywords ***
Open On Empty User Data
    [Documentation]    Start the app on the comments screen with nothing in user.db.
    Open The App On    /comments
    Clear The User Data
    Show Fresh    /comments

User Comments In Category
    [Documentation]    How many comments user.db holds in the category (GET /v1/user/export).
    [Arguments]    ${category: int}
    ${data}=    The User Data
    ${n}=    Evaluate    sum(1 for c in $data["comments"] if c["category_id"] == ${category})
    RETURN    ${n}

Comment Count Should Be
    [Documentation]    The screen lists that many comments.
    [Arguments]    ${expected: int}
    ${n}=    Count Of    comments-comment
    Should Be Equal As Integers    ${n}    ${expected}

Pick Category
    [Documentation]    Choose the first category in the list of the form.
    Press    comments-category-pick
    Press    comments-category-pick-option
