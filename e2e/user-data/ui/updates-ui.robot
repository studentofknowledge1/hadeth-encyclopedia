*** Settings ***
Documentation       UI: «التحقق من التحديثات», beside «بلّغ عن مشكلة» in the top bar: a press asks GitHub for the versions
...                 published, and a dialog says whether this is the latest, or what is new in every later one and where to
...                 download it; a check that fails says so and can be made again. GitHub is stood in for in the page
...                 (resources/updates.resource), the browser by run-ui.sh's xdg-open. The check that the first start
...                 makes by itself: first-start/ui/first-check-ui.robot.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Resource            ../../resources/updates.resource
Suite Setup         Open The App And Read Its Version
Suite Teardown      Close The App
Test Teardown       Close The Dialog
Test Tags           ui    settings    not-windows


*** Variables ***
${DOWNLOAD}     https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest


*** Test Cases ***
Nothing Is Asked Before The Press
    GitHub Answers    NONE
    Show    /books
    Show    /settings
    GitHub Was Asked    0
    Page Should Not Contain Element    css:[data-robotframework-id="update"]

The Latest Version Is Said To Be The Latest
    ${releases}=    Releases    0.9.0    ${VERSION}
    GitHub Answers    ${releases}
    Press    top-update
    Text Should Be    update-latest    لديك أحدث إصدار: ${VERSION}
    GitHub Was Asked    1
    Page Should Not Contain Element    css:[data-robotframework-id="update-download"]
    Capture Page Screenshot    update-latest.png

A Newer Version Is Offered With The Changes Of All Since
    ${releases}=    Releases    ${VERSION}    98.0.9    98.0.10
    GitHub Answers    ${releases}
    Forget The Addresses
    Press    top-update
    Text Should Be    update-newer    صدر الإصدار 98.0.10 يوم 5 يناير 2027، وإصدارك ${VERSION}.
    ${order}=    Execute Javascript
    ...    const parts = document.querySelectorAll('[data-robotframework-id="update-changes"] :is(h4, li)');
    ...    return [...parts].map((e) => e.innerText.trim());
    Should Be Equal    ${order}    ${{ ["الجديد في الإصدار 98.0.10", "تغيير 98.0.10", "<b>آخر</b>", "الجديد في الإصدار 98.0.9", "تغيير 98.0.9", "<b>آخر</b>"] }}
    Text Should Contain    update-arch    yay -Syu
    Press    update-download
    Wait Until Keyword Succeeds    10s    200 ms    Was Opened    ${DOWNLOAD}
    ${windows}=    Get Window Handles
    Length Should Be    ${windows}    1
    Element Should Be Visible    css:[data-robotframework-id="update-download"]

A Check That Fails Says So And Is Made Again
    GitHub Answers    NONE
    Press    top-update
    Text Should Contain    update-failed    تعذّر التحقق من التحديثات
    Page Should Not Contain Element    css:[data-robotframework-id="update-latest"]
    Page Should Not Contain Element    css:[data-robotframework-id="app-error"]
    Element Should Be Visible    css:[data-robotframework-id="update-download"]
    Capture Page Screenshot    update-failed.png
    ${releases}=    Releases    ${VERSION}
    GitHub Answers    ${releases}
    Press    update-again
    Text Should Be    update-latest    لديك أحدث إصدار: ${VERSION}

The Button Is Whole In The Bar In Every Window
    [Documentation]    Clear of its neighbours, from the narrowest window on, the side menu open and folded, the interface
    ...    at its largest too.
    FOR    ${width}    ${height}    ${scale}    IN    820    560    1    820    560    1.5    1024    600    1
    ...    1280    820    1    1280    820    1.5
        Set Window Size    ${width}    ${height}
        FOR    ${menu}    IN    first    other
            # each time: the menu's toggle writes the preferences, and the size with them
            Execute Javascript    document.documentElement.style.setProperty("--ui-scale", "${scale}")
            The Bar Is Whole    ${width} at ${scale}, the menu's ${menu} way
            Capture Page Screenshot    update-bar-${width}-${scale}-${menu}.png
            Press    nav-toggle
        END
    END
    [Teardown]    Run Keywords    Execute Javascript    document.documentElement.style.setProperty("--ui-scale", "1")
    ...    AND    Set Window Size    1280    820

The Dialog Is Whole In A Small Window
    [Documentation]    At 1024x600 in the themes, with more changes than it has room for.
    ${many}=    Evaluate    [f"98.0.{n}" for n in range(1, 30)]
    ${releases}=    Releases    @{many}
    GitHub Answers    ${releases}
    Set Window Size    1024    600
    Press    top-update
    FOR    ${theme}    IN    light    dark    calm    sepia
        Wait For    update-download
        ${whole}=    Execute Javascript
        ...    const d = document.querySelector('[data-robotframework-id="update-dialog"]'), r = d.getBoundingClientRect();
        ...    return r.top >= 0 && r.bottom <= innerHeight && d.scrollHeight <= d.clientHeight && d.scrollWidth <= d.clientWidth;
        Should Be True    ${whole}    the dialog is cut or has to be scrolled
        Screenshot In Theme    ${theme}    update-newer-${theme}.png
    END
    [Teardown]    Run Keywords    Set Window Size    1280    820    AND    Close The Dialog


*** Keywords ***
Open The App And Read Its Version
    [Documentation]    The version as GET /v1/status gives it, for the suite.
    Open The App On    /books
    ${status}=    Api Get    /v1/status
    VAR    ${VERSION}=    ${status}[version]    scope=SUITE    # robocop: off=VAR05

Close The Dialog
    [Documentation]    Escape closes it.
    Press Keys    None    ESCAPE
    Wait For Absent    update

Was Opened
    [Documentation]    The one address given to the system's browser.
    [Arguments]    ${address: str}
    ${opened}=    Addresses Opened
    Should Be Equal    ${opened.strip()}    ${address}

The Bar Is Whole
    [Documentation]    Each thing in the top bar is inside it and uncut, none over another, and the search can be typed in.
    ...    Its box is 78 px wide at the least, in the smallest window with the largest interface and the menu open.
    [Arguments]    ${where: str}
    ${fault}=    Execute Javascript
    ...    const bar = document.querySelector("header.top"), b = bar.getBoundingClientRect();
    ...    const all = [...bar.children].map((e) => [e.className, e.getBoundingClientRect(), e.scrollWidth > e.clientWidth]);
    ...    for (const [name, r, cut] of all) {
    ...    if (cut || r.left < b.left || r.right > b.right || r.top < b.top || r.bottom > b.bottom) return name + " is cut";
    ...    if (all.some(([other, o]) => other !== name && o.left < r.right - 1 && r.left < o.right - 1)) return name + " is covered";
    ...    }
    ...    const search = bar.querySelector("input").getBoundingClientRect().width;
    ...    return search < 75 ? "the search is " + search + " px wide" : "";
    Should Be Empty    ${fault}    ${where}: ${fault}
