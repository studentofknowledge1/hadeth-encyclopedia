*** Settings ***
Documentation       UI: the settings screen shows the state of the databases and changes the theme and the font size; it offers no digits choice (Arabic only).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /settings
Suite Teardown      Close The App
Test Setup          Show Fresh    /settings
Test Tags           ui    settings


*** Test Cases ***
The Databases Are Open At Start
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    settings-status    مفتوحة

The Search Index Is Open Too
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    settings-status    مع الفهرس

The Theme Can Be Changed
    Press    settings-theme-dark
    ${theme}=    Execute Javascript    return document.documentElement.dataset.theme
    Should Be Equal    ${theme}    dark
    Press    settings-theme-sepia
    ${theme}=    Execute Javascript    return document.documentElement.dataset.theme
    Should Be Equal    ${theme}    sepia

There Is No Digits Choice
    [Documentation]    The reader sees the Arabic digits ٠١٢٣ only; the suites' Latin digits are a stored test hook.
    Wait For    settings-theme
    ${n}=    Count Of    settings-digits
    Should Be Equal As Integers    ${n}    0

The Text Size Slider Changes The Sample
    [Documentation]    Moving the slider to its end (56) draws the sample at that size, live.
    ${before}=    Sample Size
    Press Keys    css:[data-robotframework-id="settings-text-size"]    END
    Wait Until Keyword Succeeds    5s    200 ms    Sample Size Should Be    56
    Should Be True    56 > ${before}
    Press Keys    css:[data-robotframework-id="settings-text-size"]    HOME
    Wait Until Keyword Succeeds    5s    200 ms    Sample Size Should Be    18
    [Teardown]    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="settings-text-size"]');
    ...    e.value = "28"; e.dispatchEvent(new Event("input", { bubbles: true }));

The Default Digits Are Arabic
    [Documentation]    Without the suites' Latin hook the numbers are drawn in the Arabic digits ٠١٢٣ (with ٬ between
    ...    thousands): the books count reads as its data-value written in those digits.
    Execute Javascript    localStorage.removeItem("talib.test.digits"); location.reload();
    Show    /books
    ${value}=    Wait Until Keyword Succeeds    20s    300 ms    Number Of    books-count
    ${expected}=    Evaluate    f"{int($value):,}".replace(",", "٬").translate(str.maketrans("0123456789", "٠١٢٣٤٥٦٧٨٩"))
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Be    books-count    ${expected}
    [Teardown]    Use Latin Digits

The About Text Names The License
    Text Should Contain    settings-about    GPL

The About Names The Version And The Build
    [Documentation]    The version, and the build of scripts/build.sh after it (the git tree's commits
    ...    and commit it was built from): as the API says them.
    ${status}=    Api Get    /v1/status
    Should Match Regexp    ${status}[build]    ^r\\d+\\.g[0-9a-f]{7,}$
    Text Should Be    settings-version-number    ${status}[version].${status}[build]
    Text Should Contain    settings-version    الإصدار

The About Tells What A Reader Needs To Know
    [Documentation]    What the app is, the known faults, the shortcuts, and the fonts and icons with their licences
    ...    unfolded.
    Text Should Contain    settings-about    موسوعة طالب الحديث برنامج لدراسة الحديث وعلومه.
    Text Should Contain    settings-about    بعض الرواة مكرر
    Press    settings-about-keys
    Text Should Contain    settings-about-keys-list    الحديث التالي، والسابق
    Press    settings-about-fonts
    Wait For Absent    settings-about-keys-list
    FOR    ${name}    IN    Noto Naskh Arabic    Amiri    Kitab    Nazli    PrimeIcons
        Text Should Contain    settings-about-fonts-list    ${name}
    END

The About In The Themes And In A Small Window
    ${width}    ${height}=    Get Window Size
    Set Window Size    1024    600
    FOR    ${part}    IN    keys    fonts
        Press    settings-about-${part}
        Wait For    settings-about-${part}-list
        FOR    ${theme}    IN    light    dark    sepia
            Execute Javascript
            ...    document.querySelector('[data-robotframework-id="settings-about"]').scrollIntoView({ block: "end" });
            Screenshot In Theme    ${theme}    about-${part}-${theme}.png
        END
    END
    [Teardown]    Set Window Size    ${width}    ${height}

The Navigation Is Always Present
    Wait For    nav
    Press    nav-books
    Wait For    books-screen

The Theme And The Text Size Are Kept When The App Starts Again
    Press    settings-theme-dark
    Press Keys    css:[data-robotframework-id="settings-text-size"]    END
    Wait Until Keyword Succeeds    5s    200 ms    Sample Size Should Be    56
    Close The App
    Open The App On    /settings
    Wait For    settings-sample
    ${theme}=    Execute Javascript    return document.documentElement.dataset.theme
    Should Be Equal    ${theme}    dark
    Element Attribute Value Should Be    css:[data-robotframework-id="settings-theme-dark"]    aria-checked    true
    Sample Size Should Be    56
    [Teardown]    Back To The Default Look


*** Keywords ***
Sample Size
    [Documentation]    The font size of the sample, in px.
    ${px}=    Execute Javascript
    ...    return parseFloat(getComputedStyle(document.querySelector('[data-robotframework-id="settings-sample"]')).fontSize)
    RETURN    ${px}

Sample Size Should Be
    [Documentation]    The sample is drawn at that size (px).
    [Arguments]    ${expected: int}
    ${px}=    Sample Size
    Should Be Equal As Numbers    ${px}    ${expected}

Back To The Default Look
    [Documentation]    The theme that follows the system and the text size of 28 px.
    Press    settings-theme-auto
    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="settings-text-size"]');
    ...    e.value = "28"; e.dispatchEvent(new Event("input", { bubbles: true }));
