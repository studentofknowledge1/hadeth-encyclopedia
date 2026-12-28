*** Settings ***
Documentation       UI: «داكن هادئ», the warm dark theme for long reading: chosen in the settings and by the top bar's
...                 button, kept at the next start, drawn in its own colours on every screen, every text legible on the
...                 ground it stands on (resources/scripts/contrast.js), and printed dark on white, as from the dark
...                 theme. The two older dark and light looks have their own tests.
Library             ../../resources/libraries/Colours.py
Resource            ../../resources/fits.resource
Suite Setup         Open The App With Long Names
Suite Teardown      Close The App With Its User Data
Test Tags           ui    shell    themes


*** Variables ***
# the theme's colours, as the window computes them
${PAGE}             rgb(41, 36, 31)
${GROUND}           rgb(37, 31, 27)
${CARD}             rgb(46, 40, 35)
${TEXT}             rgb(224, 216, 201)
${SECOND}           rgb(197, 189, 171)
${ACCENT}           rgb(143, 206, 175)
${CHOSEN}           rgb(42, 63, 52)
${MATN}             rgb(40, 53, 46)
${MARK}             rgb(79, 61, 20)
${FORMULA}          rgb(235, 175, 132)
${GREEN}            rgb(57, 197, 103)
${YELLOW}           rgb(252, 228, 47)


*** Test Cases ***
It Is Chosen In The Settings, By Its Name Beside The Dark One
    Kept Theme    dark
    Show    /settings
    ${dark}=    Colour Of    css:body    backgroundColor
    Text Should Be    settings-theme-calm    داكن هادئ
    Text Should Be    settings-theme-dark    داكن
    Press    settings-theme-calm
    Element Attribute Value Should Be    css:[data-robotframework-id="settings-theme-calm"]    aria-checked    true
    Colour Should Be    css:body    backgroundColor    ${GROUND}
    Colour Should Be    css:body    color    ${TEXT}
    Colour Should Be    css:[data-robotframework-id="settings-sample"]    backgroundColor    ${PAGE}
    Should Not Be Equal    ${dark}    ${GROUND}
    ${scheme}=    Colour Of    css:html    colorScheme
    Should Be Equal    ${scheme}    dark    the lists and the scroll bars of the system are light

It Is Between The Paper And The Dark On The Top Bar's Button
    Kept Theme    sepia
    FOR    ${name}    ${theme}    IN    داكن هادئ    calm    داكن    dark    حسب النظام    ${None}
        Press    top-theme
        Element Attribute Value Should Be    css:[data-robotframework-id="top-theme"]    aria-label    المظهر: ${name}
        ${shown}=    Execute Javascript    return document.documentElement.dataset.theme
        IF    $theme is not None    Should Be Equal    ${shown}    ${theme}
    END
    Should Be True    $shown in ("light", "dark")    the system's theme is drawn as ${shown}

It Is Kept When The App Starts Again
    Kept Theme    light
    Show    /settings
    Press    settings-theme-calm
    Close The App
    Open The App
    Wait For    app-shell-root
    Colour Should Be    css:body    backgroundColor    ${GROUND}
    Element Attribute Value Should Be    css:[data-robotframework-id="top-theme"]    aria-label    المظهر: داكن هادئ

The Reader Has Its Colours
    Kept Theme    calm
    Show    /node/122877
    Wait For    viewer-content
    Colour Should Be    css:.page.card    backgroundColor    ${PAGE}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .matn    backgroundColor    ${MATN}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .matn    color    ${TEXT}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .who    color    ${ACCENT}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .sigha    color    ${FORMULA}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .gdot.thiqa    backgroundColor    ${GREEN}
    Colour Should Be    css:[data-robotframework-id="viewer-content"] .gdot.saduq    backgroundColor    ${YELLOW}

The Search, A Narrator, The Chain Tree And The Tree Of The Texts Have Its Colours
    Kept Theme    calm
    Show    /search/الصلاة
    Wait For    search-hit
    Colour Should Be    css:[data-robotframework-id="search-hit"] mark    backgroundColor    ${MARK}
    Colour Should Be    css:[data-robotframework-id="search-hit"] mark    color    ${SECOND}
    Show    /narrator/3320
    Wait For    narrator-fields
    Colour Should Be    css:[data-robotframework-id="narrators-row"].on    backgroundColor    ${CHOSEN}
    Show    /chains/122877
    Wait For    chain-tree-node
    Colour Should Be    css:[data-robotframework-id="chain-tree-viewport"]    backgroundColor    ${PAGE}
    Colour Should Be    css:[data-robotframework-id="chain-tree-viewport"] .pill    backgroundColor    ${CARD}
    Colour Should Be    css:[data-robotframework-id="chain-tree-viewport"] .gdot.thiqa    backgroundColor    ${GREEN}
    Show    /takhreej/122877
    Wait For    takhreej-matn
    Colour Should Be    css:[data-robotframework-id="takhreej-ball"].thiqa    backgroundColor    ${GREEN}

A Page Is Printed Dark On White From Both Dark Themes
    [Documentation]    The letters were those of the screen, pale on the paper.
    FOR    ${theme}    IN    dark    calm
        Kept Theme    ${theme}
        Show    /node/122877
        Wait For    viewer-content
        Draw As Printed
        Colour Should Be    css:.page.card    backgroundColor    rgb(255, 255, 255)
        Colour Should Be    css:[data-robotframework-id="viewer-content"] .matn    color    rgb(29, 42, 38)
        Capture Page Screenshot    printed-from-${theme}.png
        Everything Should Be Legible
    END
    [Teardown]    Kept Theme    calm

The Finder Finds A Faint Text
    [Documentation]    The finder itself, on faint words drawn on purpose: without it the tests after it would pass on anything.
    Kept Theme    calm
    Show    /settings
    Draw A Fault    <span style="color:var(--border)">صحيح البخاري</span>
    Run Keyword And Expect Error    *too faint*fault*    Everything Should Be Legible
    Draw A Fault    <span style="opacity:.4">صحيح البخاري</span>
    Run Keyword And Expect Error    *too faint*fault*    Everything Should Be Legible
    Draw A Fault    <span>صحيح البخاري</span>
    Everything Should Be Legible

Every Text Is Legible In The Hadith, Its Services And Its Trees
    Kept Theme    calm
    Show    /node/122877
    Wait For    viewer-content
    The Screen Should Be Legible
    ${kinds}=    Get Element Count    css:[data-robotframework-id="services-kinds"] [role="tab"]
    FOR    ${i}    IN RANGE    ${kinds}
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="services-kinds"] [role="tab"]')[${i}].click()
        The Screen Should Be Legible
    END
    FOR    ${hash}    ${id}    IN
    ...    /node/89054    viewer-content    /node/101201    soundness-scholar    /chains/122877    chain-tree-node
    ...    /takhreej/148001    takhreej-matn
        Show    ${hash}
        Wait For    ${id}
        The Screen Should Be Legible
    END
    Press    takhreej-copy
    Wait For    takhreej-copy-menu
    The Screen Should Be Legible

Every Text Is Legible On The Other Screens
    Kept Theme    calm
    FOR    ${hash}    ${id}    IN
    ...    /books    books-count    /search/الصلاة    search-hit    /narrator/3320    narrator-fields
    ...    /subjects    subjects-cards    /subjects/39709    nodes-item
    ...    /reference/gharib    reference-screen    /reference/classes    reference-class
    ...    /scholars/judgments    scholars-list    /scholars/terms    scholars-list    /statistics    statistics-table
    ...    /comments    comments-comment    /compare    compare-sahihs    /settings    settings-sample
        Show    ${hash}
        Wait For    ${id}
        The Screen Should Be Legible
    END
    Show    /narrator/3320
    FOR    ${tab}    IN    teachers    books    sayings    forms    relations    biography
        Press    narrator-tab-${tab}
        The Screen Should Be Legible
    END

Every Text Is Legible In The Cards, The Menus And The Dialogs
    Kept Theme    calm
    Show    /node/122877
    Wait For    viewer-content
    Mouse Over    css:[data-robotframework-id="viewer-content"] .who
    Wait For    narrator-card-name
    The Screen Should Be Legible
    Put The Pointer Away
    Press    top-report
    Wait For    report-page
    The Screen Should Be Legible
    Press Keys    None    ESCAPE


*** Keywords ***
Kept Theme
    [Documentation]    The theme as the app keeps it, read at its start.
    [Arguments]    ${theme: str}
    Execute Javascript
    ...    localStorage.setItem("talib.prefs", JSON.stringify({ theme: "${theme}", textSize: 28, nav: "rail" }));
    ...    window.talibOld = true; location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Arabic Digits
    Wait For    app-shell-root
    ${shown}=    Execute Javascript    return document.documentElement.dataset.theme
    Should Be Equal    ${shown}    ${theme}

The Screen Should Be Legible
    [Documentation]    In the calm theme, once nothing on the screen is loading or changing.
    Wait Until The Page Is Still
    Colour Should Be    css:body    backgroundColor    ${GROUND}
    ${least}=    Everything Should Be Legible
    Log    ${least}

Colour Of
    [Documentation]    A colour of the first element found, as the window draws it.
    [Arguments]    ${locator: str}    ${property: str}
    ${element}=    Get WebElement    ${locator}
    ${colour}=    Execute Javascript    return getComputedStyle(arguments[0])[arguments[1]]
    ...    ARGUMENTS    ${element}    ${property}
    RETURN    ${colour}

Colour Should Be
    [Documentation]    Once a change of colour has ended (the buttons change theirs in a moment).
    [Arguments]    ${locator: str}    ${property: str}    ${expected: str}
    Wait Until Keyword Succeeds    5s    200 ms    Its Colour Is    ${locator}    ${property}    ${expected}

Its Colour Is
    [Documentation]    The colour now.
    [Arguments]    ${locator: str}    ${property: str}    ${expected: str}
    ${colour}=    Colour Of    ${locator}    ${property}
    Should Be Equal    ${colour}    ${expected}
