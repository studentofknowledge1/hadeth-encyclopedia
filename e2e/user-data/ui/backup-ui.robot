*** Settings ***
Documentation       UI: «حفظ نسخة احتياطية» and «استعادة نسخة» of «التعليقات والمجالات». The file
...                 holds all that the user would miss on another computer: comments, categories, scopes, settings,
...                 the place in each book, the past searches. The system's dialogs are not driven: the app saves in
...                 TALIB_SAVE_DIR (run-ui.sh), and the file is given to the page's own file field.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Library             DateTime
Library             OperatingSystem
Suite Setup         Open The App With Data
Suite Teardown      Close The App
Test Setup          Make Some Data
# the files are read here, where the app runs
Test Tags           ui    comments    not-windows


*** Variables ***
${PLACE}            {"id": 6983, "number": "7", "title": "كلام", "book": "صحيح البخاري", "bookId": 1, "line": 0, "part": 1, "page": 9}
${SEARCH}           {"text": "الصلاة", "mode": "exact", "combine": "nearest", "misspell": true}


*** Test Cases ***
A Backup Is Saved And Comes Back On An Empty App
    [Documentation]    Saved under a name with the day and said where; everything is then deleted, as on another
    ...    computer, and the restore brings all of it back, seen at once and without a restart.
    ${path}=    Save A Backup
    ${saved}=    The User Data
    Empty The App
    Theme Should Be    light
    Choose The File    ${path}
    The Window Should Say What The Backup Holds    ${path}
    Press    backup-restore
    Wait For    backup-restored
    ${now}=    The User Data
    Should Be Equal    ${now}    ${saved}
    Theme Should Be    sepia
    Text Should Contain    comments-tab-comments    2
    Press    comments-tab-comments
    Text Should Contain    comments-screen    تعليق النسخة
    Show    /books
    Text Should Contain    books-recent    صحيح البخاري
    Show Fresh    /search
    Text Should Contain    search-past    الصلاة

A Restore Is Undone
    [Documentation]    The data of before the restore are in a file of the app's folder, and «تراجع» puts them back.
    ${path}=    Save A Backup
    Empty The App
    Add A Category By The API    بعد النسخة
    ${before}=    The User Data
    Reload On The Backup
    Choose The File    ${path}
    Press    backup-restore
    Wait For    backup-undo
    ${kept}=    The File Named In    backup-restored
    ${held}=    Get File    ${kept}
    Should Contain    ${held}    بعد النسخة
    Press    backup-undo
    Wait For Absent    backup-undo
    Text Should Contain    backup-restored    عادت بياناتك كما كانت قبل الاستعادة
    ${now}=    The User Data
    Should Be Equal    ${now}    ${before}
    Theme Should Be    light
    Show    /books
    Wait For Absent    books-recent

The File Of Before A Restore Is A Backup
    [Documentation]    The file that the screen names after a restore is opened as any other: the way back once the app was
    ...    closed, and «تراجع» gone with it.
    ${path}=    Save A Backup
    ${before}=    The User Data
    Choose The File    ${path}
    Press    backup-restore
    Wait For    backup-undo
    ${kept}=    The File Named In    backup-restored
    Empty The App
    Reload On The Backup
    Choose The File    ${kept}
    Press    backup-restore
    Wait For    backup-undo
    ${now}=    The User Data
    Should Be Equal    ${now}    ${before}

Cancelled Nothing Changes
    ${path}=    Save A Backup
    Empty The App
    ${before}=    The User Data
    Choose The File    ${path}
    Press    backup-cancel
    Wait For Absent    backup-ask
    ${now}=    The User Data
    Should Be Equal    ${now}    ${before}

An Older Backup Leaves The Settings As They Are
    [Documentation]    A file without the window's part or a date (an export of 0.8.2): it says so, and restores.
    Choose The File    ${FILES_DIR}/user-data/export.json
    Wait For    backup-ask
    Text Should Contain    backup-ask    نسخة لا يُعرف تاريخها
    Text Should Contain    backup-ask    ليس فيها إعدادات
    Press    backup-restore
    Wait For    backup-restored
    ${now}=    The User Data
    Length Should Be    ${now}[comments]    4
    Theme Should Be    sepia

A Wrong Or Broken File Is Refused In Plain Words
    [Documentation]    Another program's file, one cut short, and one whose records do not fit together (found by the
    ...    restore itself, which then changes nothing).
    [Template]    The File Should Be Refused
    {"name": "x"}    ${False}
    {"categories": [{"id": 1,    ${False}
    {"categories": [], "comments": [{"id": 1, "category_id": 9, "node_id": 5, "label": "", "body": "x"}], "scopes": []}    ${True}

The Screen In The Themes And In A Small Window
    ${width}    ${height}=    Get Window Size
    ${path}=    Save A Backup
    Set Window Size    1024    600
    FOR    ${theme}    IN    light    dark    sepia
        Screenshot In Theme    ${theme}    backup-${theme}.png
    END
    Choose The File    ${path}
    Wait For    backup-ask
    FOR    ${theme}    IN    light    dark    sepia
        Screenshot In Theme    ${theme}    backup-ask-${theme}.png
    END
    Press    backup-cancel
    [Teardown]    Set Window Size    ${width}    ${height}


*** Keywords ***
Open The App With Data
    [Documentation]    The app started; each test makes its own data.
    Open The App On    /comments
    Wait For    comments-screen

Make Some Data
    [Documentation]    A category with a comment, a scope, a theme, a place in a book and a past search, and the
    ...    screen's «النسخ الاحتياطي».
    Empty The App
    ${category}=    Add A Category By The API    فوائد
    Post By The API    comments    {"category": ${category}, "node_id": 6983, "label": "", "body": "تعليق النسخة"}
    # a hadith in a category with no comment on it
    Post By The API    comments    {"category": ${category}, "node_id": 5, "label": "", "body": ""}
    Post By The API    scopes    {"name": "مجال النسخة", "book_kind": 0, "definition": "{\\"books\\": [1]}"}
    Keep In The Window    talib.recent    [${PLACE}]
    Keep In The Window    talib.searches    [${SEARCH}]
    Keep In The Window    talib.prefs    {"theme": "sepia"}
    Reload On The Backup

Reload On The Backup
    [Documentation]    The page read again with what its storage holds, on the backup's part of the screen.
    Execute Javascript    location.hash = "#/comments"; location.reload();
    Wait For    comments-screen
    Press    comments-tab-backup
    Wait For    backup-save

Empty The App
    [Documentation]    As on another computer: nothing in user.db, nothing in the page's storage but the tests' digits.
    Clear The User Data
    Execute Javascript
    ...    for (const k of ["prefs", "recent", "searches", "searchOptions", "narrators"]) localStorage.removeItem("talib." + k);
    ...    localStorage.setItem("talib.prefs", '{"theme": "light"}');
    Reload On The Backup

Keep In The Window
    [Documentation]    What the page keeps under a key of its storage.
    [Arguments]    ${key: str}    ${value: str}
    Execute Javascript    localStorage.setItem(arguments[0], arguments[1])    ARGUMENTS    ${key}    ${value}

Add A Category By The API
    [Documentation]    A category made through the app's own API: its id.
    [Arguments]    ${name: str}
    ${id}=    Post By The API    categories    {"name": "${name}"}
    RETURN    ${id}

Post By The API
    [Documentation]    A record added through the app's own API (POST /v1/user/<what>): its id.
    [Arguments]    ${what: str}    ${body: str}
    ${answer: dict}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/" + arguments[0];
    ...    fetch(user, { method: "POST", headers: { "Content-Type": "application/json" }, body: arguments[1] })
    ...    .then((r) => r.json()).then(done, (e) => done({ error: String(e) }));
    ...    ARGUMENTS    ${what}    ${body}
    Should Not Contain    ${answer}    error    ${answer}
    RETURN    ${answer}[id]

Choose The File
    [Documentation]    The file given to the page's file field, as the system's dialog gives the one chosen in it.
    ...    (Without a remote upload, which WebKit's driver does not have.)
    [Arguments]    ${path: str}
    ${selenium}=    Get Library Instance    SeleniumLibrary
    Evaluate
    ...    setattr($selenium.driver, "file_detector", selenium.webdriver.remote.file_detector.UselessFileDetector())
    ...    modules=selenium.webdriver.remote.file_detector
    ${field}=    Get WebElement    css:[data-robotframework-id="backup-file"]
    Evaluate    $field.send_keys($path)

Save A Backup
    [Documentation]    «حفظ نسخة احتياطية»: the file it says it saved.
    Press    backup-save
    Wait For    backup-saved
    ${path}=    The File Named In    backup-saved
    RETURN    ${path}

The File Named In
    [Documentation]    The file whose path a line of the screen ends with: it is there.
    [Arguments]    ${id: str}
    ${text}=    Text Of    ${id}
    ${path}=    Evaluate    $text.split("في:")[-1].strip()
    File Should Exist    ${path}
    RETURN    ${path}

The Window Should Say What The Backup Holds
    [Documentation]    The day, in the file's name too, and how many of each.
    [Arguments]    ${path: str}
    ${day}=    Get Current Date    result_format=%Y-%m-%d
    Should End With    ${path}    talib-backup-${day}.json
    ${shown}=    Get Current Date    result_format=%-d
    Wait For    backup-ask
    FOR    ${words}    IN    نسخة محفوظة يوم ${shown}${SPACE}    التعليقات: 2    التصنيفات: 1    المجالات: 1
        Text Should Contain    backup-ask    ${words}
    END

Theme Should Be
    [Documentation]    The theme the page is drawn in.
    [Arguments]    ${theme: str}
    ${now}=    Execute Javascript    return document.documentElement.dataset.theme
    Should Be Equal    ${now}    ${theme}

The File Should Be Refused
    [Documentation]    Chosen, it is refused in plain words (at once, or by the restore when `asks`): nothing changes.
    [Arguments]    ${text: str}    ${asks: bool}
    ${before}=    The User Data
    Create File    ${OUTPUT DIR}/refused.json    ${text}
    Choose The File    ${OUTPUT DIR}/refused.json
    IF    ${asks}    Press    backup-restore
    Wait For    app-error
    Text Should Contain    app-error    ليس نسخة احتياطية من هذا البرنامج، أو هو تالف. لم يتغير شيء من بياناتك
    Wait For Absent    backup-ask
    ${now}=    The User Data
    Should Be Equal    ${now}    ${before}
    Theme Should Be    sepia
