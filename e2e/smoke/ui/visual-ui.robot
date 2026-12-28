*** Settings ***
Documentation       UI visual: each main screen, with the same data, looks like its baseline (WatchUI, SSIM). Baselines are
...                 (re)written with VISUAL_UPDATE=1 and reviewed as images; one set per operating system. The
...                 pictures show the default Arabic digits ٠١٢٣ and the light theme.
Library             ../../resources/libraries/Visual.py
Resource            ../../resources/ui.resource
Suite Setup         Open The App For Pictures
Suite Teardown      Close The App
Test Tags           ui    visual


*** Variables ***
${BASELINES: str}       ${CURDIR}/../../resources/files-to-compare/visual


*** Test Cases ***
Books
    [Documentation]    The books screen.
    Looks Like Its Baseline    /books    books-count    books

Narrator Panel
    [Documentation]    A narrator's panel.
    Looks Like Its Baseline    /narrator/4424    narrator-fields    narrator-panel

Viewer
    [Documentation]    A hadith in the viewer.
    Looks Like Its Baseline    /node/6983    viewer-content    viewer

Takhreej
    [Documentation]    The takhreej of a hadith.
    Looks Like Its Baseline    /takhreej/122877    takhreej-comparisons    takhreej

Statistics
    [Documentation]    The statistics.
    Looks Like Its Baseline    /statistics    statistics-table    statistics

Comments
    [Documentation]    The empty comments screen.
    Clear The User Data
    Looks Like Its Baseline    /comments    comments-screen    comments

Settings
    [Documentation]    The settings screen.
    Looks Like Its Baseline    /settings    settings-screen    settings

Search
    [Documentation]    The search screen before a search.
    Looks Like Its Baseline    /search    search-screen    search

Subjects
    [Documentation]    The main topics.
    Looks Like Its Baseline    /subjects    subjects-cards    subjects

Subjects Opened
    [Documentation]    The columns down to «بر الوالدين», and its texts.
    Looks Like Its Baseline    /subjects/39709    nodes-item    subjects-opened

Reference
    [Documentation]    المعاجم والفهارس, the first of them.
    Looks Like Its Baseline    /reference    reference-tree    reference

Scholars
    [Documentation]    The scholars screen before a choice.
    Looks Like Its Baseline    /scholars/judgments    scholars-list    scholars

Compare
    [Documentation]    The compare screen before a choice.
    Looks Like Its Baseline    /compare    compare-sahihs    compare

Viewer In The Dark Theme
    [Documentation]    A hadith in the viewer, dark theme.
    Execute Javascript    document.documentElement.dataset.theme = "dark"
    Looks Like Its Baseline    /node/6983    viewer-content    viewer-dark
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

Viewer In The Calm Theme
    [Documentation]    A hadith in the viewer, the warm dark theme for long reading.
    Execute Javascript    document.documentElement.dataset.theme = "calm"
    Looks Like Its Baseline    /node/6983    viewer-content    viewer-calm
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

Takhreej In The Calm Theme
    [Documentation]    The tree of the texts, the grades' dots on the warm dark ground.
    Execute Javascript    document.documentElement.dataset.theme = "calm"
    Looks Like Its Baseline    /takhreej/122877    takhreej-comparisons    takhreej-calm
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"


*** Keywords ***
Open The App For Pictures
    [Documentation]    The app with a fixed look: the default digits, the light theme, the side menu folded, nothing read
    ...    before.
    Open The App
    Execute Javascript
    ...    localStorage.clear(); localStorage.setItem("talib.updateAsked", "1");
    ...    localStorage.setItem("talib.prefs", JSON.stringify({ theme: "light", textSize: 28, nav: "rail" }));
    ...    location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Execute Javascript
    ...    if (document.readyState !== "complete" || localStorage.getItem("talib.test.digits") !== null) throw "loading";
    Wait For    app-shell-root

Looks Like Its Baseline
    [Documentation]    Show the screen, wait for the element, compare the screenshot with the baseline. No field has
    ...    the focus: its edge and caret are drawn only while the window is the system's active one.
    [Arguments]    ${hash: str}    ${wait_for: str}    ${name: str}
    Show Fresh    ${hash}
    Wait For    ${wait_for}
    Execute Javascript    document.activeElement?.blur()
    Wait Until The Screen Is Still
    ${shot: str}=    Capture Page Screenshot    visual-${name}.png
    ${result: str}=    Check Against Baseline    ${shot}    ${BASELINES}    ${name}
    Log    ${result}
