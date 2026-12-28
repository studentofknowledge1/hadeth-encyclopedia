*** Settings ***
Documentation       UI: a topic of «المواضيع» (شجرة الربط الموضوعي): its texts with the topics under
...                 it or alone (عرض الواصفات المندرجة / عرض الاختيار), in all books or in a scope of the user's (مجال
...                 العرض), and the topic added to بحث نصي's multi search (إضافة للبحث المتعدد). The counts are the real
...                 data's, as talib-cli gives them: GET /v1/subjects/2/hits (?only=true, ?books=1,2) and POST /v1/search.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/subjects.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Setup          One Tab On    /subjects
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    reference    search


*** Test Cases ***
A Topic's Texts Come With The Topics Under It Or Alone
    [Documentation]    «كتاب العلم» holds no text itself: 4,003 with the topics under it, none alone; screenshots in
    ...    the three themes.
    Pick The Topic
    Number Should Be    nodes-total    4003
    Press    reference-subject-only-only
    Wait Until Keyword Succeeds    10s    200 ms    Page Should Contain    لا أحاديث مرتبطة بهذا الموضوع.
    Press    reference-subject-only-under
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    4003
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    reference-subject-${theme}.png
    END

A Topic's Texts Come From The Books Of A Scope
    [Documentation]    A scope of the two Sahihs (made through the API, as the comments screen makes one): 279 texts.
    Add A Scope    الصحيحان    [1, 2]
    Show Fresh    /subjects
    Pick The Topic
    Choose Option    reference-subject-scope    الصحيحان
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    279
    Capture Page Screenshot    reference-subject-scope.png
    Choose Option    reference-subject-scope    جميع كتب الموسوعة
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    4003
    [Teardown]    Clear The User Data

A Topic Added To The Multi Search Is Searched At Once
    [Documentation]    The topic goes to بحث نصي as a criterion, searched with no words: 4,003 hits; words added
    ...    (root كتب) leave 724; the criterion taken away, the words alone are searched: 20,978.
    Pick The Topic
    Press    reference-subject-to-search
    Wait For    search-screen
    Text Should Contain    search-topic    كتاب العلم
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    4003
    Enter    search-text    كتب
    Open The Search Options
    Press    search-mode-root
    Press    search-run
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    724
    Capture Page Screenshot    search-topic.png
    Press    search-topic-drop
    Wait For Absent    search-topic
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    20978
    [Teardown]    Press    search-clear


*** Keywords ***
One Tab On
    [Documentation]    The first tab alone, on a screen shown afresh.
    [Arguments]    ${hash: str}
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    ${hash}

Pick The Topic
    [Documentation]    «كتاب العلم», a main topic, picked; its texts listed.
    Open The Card Of    2
    Wait For    nodes-total

Add A Scope
    [Documentation]    A scope of these books in user.db, through the app's API (POST /v1/user/scopes).
    [Arguments]    ${name: str}    ${books: str}
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/scopes";
    ...    const definition = JSON.stringify({ books: ${books} });
    ...    fetch(user, { method: "POST", headers: { "Content-Type": "application/json" },
    ...    body: JSON.stringify({ name: "${name}", book_kind: 0, definition }) })
    ...    .then((r) => done(r.ok ? "ok" : String(r.status)), (e) => done(String(e)));
    Should Be Equal    ${result}    ok
