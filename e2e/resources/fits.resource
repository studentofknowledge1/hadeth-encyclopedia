*** Settings ***
Documentation       Keywords of the suites that look for texts that do not fit (shell/ui/fits-ui.robot,
...                 hadith/ui/fits-hadith-ui.robot): the app filled with the longest names, a screen looked at
...                 once it is still.
Library             libraries/Fits.py
Resource            ui.resource


*** Variables ***
# a topic of the longest (98 letters)
${LONG NAME: str}
...    مما يحرم على الرضيع من جهة المرضع إخوة وأخوات المرضع من النسب أو الرضاع (أخواله وخالاته من الرضاع)


*** Keywords ***
Open The App With Long Names
    [Documentation]    The app with a category, a comment and a scope of long names, in Arabic digits, as the
    ...    reader sees them. Nothing an earlier suite of the run read, searched or chose is left: its past searches
    ...    stood under the open list of the narrators, where no pointer reaches them.
    Open The App
    Execute Javascript    localStorage.clear(); localStorage.setItem("talib.updateAsked", "1")
    Use Latin Digits
    Show    /books
    Use Arabic Digits
    Clear The User Data
    ${result: str}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const user = window.__TAURI_INTERNALS__.convertFileSrc("", "talib") + "v1/user/";
    ...    const name = "${LONG NAME}";
    ...    const add = (what, body) => fetch(user + what, {
    ...    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body),
    ...    }).then((r) => { if (!r.ok) throw new Error(what + ": " + r.status); return r.json(); });
    ...    (async () => {
    ...    const made = await add("categories", { parent: null, name });
    ...    const category = typeof made === "object" ? made.id : made;
    ...    await add("categories", { parent: category, name: "حج" });
    ...    await add("comments", { category, node_id: 122877, label: name, body: (name + ". ").repeat(6) });
    ...    await add("scopes", { name, book_kind: 0, definition: JSON.stringify({ books: [1, 2, 3, 45] }) });
    ...    })().then(() => done("ok"), (e) => done(String(e)));
    Should Be Equal    ${result}    ok

Close The App With Its User Data
    [Documentation]    The user data of these suites is taken away, as user.db is shared by a run.
    Run Keyword And Ignore Error    Clear The User Data
    Close The App

The Screen Should Fit
    [Documentation]    Once nothing on it is loading or changing, the screen is looked at in each font, size, window.
    Put The Pointer Away
    Wait Until The Page Is Still
    Everything Should Fit

Wait Until The Page Is Still
    [Documentation]    Nothing is loading, and what the page holds is the same for a while.
    ${still: bool}=    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    const now = () => document.querySelector(".pi-spinner") ? "" : document.body.innerHTML;
    ...    let last = "";
    ...    let same = 0;
    ...    const end = Date.now() + 15000;
    ...    const look = () => {
    ...    const at = now();
    ...    same = at !== "" && at === last ? same + 1 : 0;
    ...    last = at;
    ...    if (same >= 4) done(true); else if (Date.now() > end) done(false); else setTimeout(look, 80);
    ...    };
    ...    look();
    Should Be True    ${still}    the page was still changing after 15 s

Find And Pick
    [Documentation]    Type in a finder of the search (a topic, a narrator) and pick the first it offers.
    [Arguments]    ${id: str}    ${text: str}
    Enter    ${id}-find    ${text}
    Wait For    ${id}-option
    Click Element    css:[data-robotframework-id="${id}-option"]

Keep Places In The Books
    [Documentation]    Places as the reader keeps them, in a book with volumes and in one of a long title, with a second
    ...    place and long opening words, and one kept by an older version (no volume, no page).
    Execute Javascript
    ...    const title = "بَابُ مَنْ قَالَ لَا يَقْطَعُ الصَّلَاةَ شَيْءٌ وَمَا جَاءَ فِي ذَلِكَ مِنَ الْأَحَادِيثِ";
    ...    const also = { id: 348441, number: "", title };
    ...    localStorage.setItem("talib.recent", JSON.stringify([
    ...    { id: 348439, number: "", title, book: "فتح الباري شرح صحيح البخاري", bookId: 34, also },
    ...    { id: 3401, number: "3401", title, book: "صحيح البخاري", bookId: 1 },
    ...    ]));
    ...    window.talibOld = true; location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Arabic Digits

Draw A Fault
    [Documentation]    Draws a piece of a page in the place of the settings.
    [Arguments]    ${html: str}
    Execute Javascript
    ...    const page = document.querySelector('[data-robotframework-id="settings-screen"]');
    ...    let box = page.querySelector('[data-robotframework-id="fault"]');
    ...    if (box === null) {
    ...    box = document.createElement("div");
    ...    box.dataset.robotframeworkId = "fault";
    ...    page.prepend(box);
    ...    }
    ...    box.innerHTML = '<div style="width:300px;padding:20px">' + arguments[0] + '</div>';
    ...    ARGUMENTS    ${html}

The Detector Should Find
    [Documentation]    Among what the detector finds in the piece drawn there is a fault of this kind.
    [Arguments]    ${kind: str}
    ${kinds: list}=    Kinds Found In The Fault
    Should Contain    ${kinds}    ${kind}

The Detector Should Find Nothing
    [Documentation]    The detector finds no fault in the piece drawn.
    ${kinds: list}=    Kinds Found In The Fault
    Should Be Empty    ${kinds}

Kinds Found In The Fault
    [Documentation]    The kinds of the faults the detector finds in the piece drawn.
    ${found: list}=    Faults Of The Screen
    ${kinds: list}=    Evaluate    [f["kind"] for f in $found if f["where"].startswith("fault |")]
    RETURN    ${kinds}
