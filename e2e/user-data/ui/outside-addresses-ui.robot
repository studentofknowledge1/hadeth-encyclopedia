*** Settings ***
Documentation       UI: the addresses outside the program: «فتح صفحة البلاغات» of «بلّغ عن مشكلة» opens the page of the
...                 reports in the system's browser, and the developer's mail, there and in «عن البرنامج», opens in the
...                 mail program; the window stays where it was. Both addresses are also text to select, for a computer
...                 without a network. The browser is stood in for (run-ui.sh's xdg-open writes the address down).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /settings
Suite Teardown      Close The App
Test Tags           ui    settings    not-windows


*** Variables ***
${ISSUES}           https://github.com/studentofknowledge1/hadeth-encyclopedia/issues
${MAIL}             iresearch@tutanota.com


*** Test Cases ***
The Page Of The Reports Opens In The System's Browser
    [Documentation]    From the dialog over a page, and from the settings; also pressed with Ctrl, which asks for a window.
    Forget The Addresses
    Show Fresh    /books
    Press    top-report
    Text Should Be    report-address    ${ISSUES}
    Press    report-open
    Should Have Been Opened    ${ISSUES}
    Element Should Be Visible    css:[data-robotframework-id="report-open"]
    Press Keys    None    ESCAPE
    Wait For Absent    report-page
    Element Should Be Visible    css:[data-robotframework-id="books-screen"]
    Show Fresh    /settings
    Press    settings-report-open
    Should Have Been Opened    ${ISSUES}    ${ISSUES}
    Click Element    css:[data-robotframework-id="settings-report-open"]    modifier=CTRL
    Should Have Been Opened    ${ISSUES}    ${ISSUES}    ${ISSUES}
    Only The App's Window Is There

The Developer's Mail Opens In The Mail Program
    Show Fresh    /settings
    Forget The Addresses
    Text Should Be    settings-developer    للتواصل مع المطوّر: ${MAIL}
    Click The Mail    settings-developer
    Should Have Been Opened    mailto:${MAIL}
    Press    top-report
    Text Should Be    report-developer    للتواصل مع المطوّر: ${MAIL}
    Click The Mail    report-developer
    Should Have Been Opened    mailto:${MAIL}    mailto:${MAIL}
    Press Keys    None    ESCAPE
    Wait For Absent    report-page
    Only The App's Window Is There

The Addresses Can Be Selected
    [Documentation]    The pointer dragged over an address selects it, and the mail's end of the selection is no click.
    Show Fresh    /settings
    Forget The Addresses
    FOR    ${address}    ${css}    IN
    ...    ${ISSUES}    [data-robotframework-id="settings-report-address"]
    ...    ${MAIL}    [data-robotframework-id="settings-developer"] a
        Execute Javascript    document.querySelector('${css}').scrollIntoView({ block: "center" });
        Drag And Drop By Offset    css:${css}    60    0
        ${selected}=    Execute Javascript    return getSelection().toString()
        Should Not Be Empty    ${selected}
        Should Contain    ${address}    ${selected}
        Capture Page Screenshot    selected-{index}.png
    END
    Sleep    1s    a click would have opened the mail by now
    ${opened}=    Addresses Opened
    Should Be Empty    ${opened}

The Two Places In The Themes And In A Small Window
    [Documentation]    At 1024x600, in the three themes: nothing of the report or of «عن البرنامج» is cut or runs over.
    ${width}    ${height}=    Get Window Size
    Set Window Size    1024    600
    Show Fresh    /settings
    FOR    ${theme}    IN    light    dark    sepia
        FOR    ${place}    IN    settings-report-open    settings-developer
            Execute Javascript    document.querySelector('[data-robotframework-id="${place}"]').scrollIntoView({ block: "center" });
            Screenshot In Theme    ${theme}    outside-${place}-${theme}.png
        END
        Press    top-report
        Wait For    report-open
        Whole In Its Dialog    report-open
        Whole In Its Dialog    report-developer
        Screenshot In Theme    ${theme}    outside-dialog-${theme}.png
        Press Keys    None    ESCAPE
        Wait For Absent    report-page
    END
    [Teardown]    Set Window Size    ${width}    ${height}


*** Keywords ***
Click The Mail
    [Documentation]    A click on the address of «للتواصل مع المطوّر» in the given place.
    [Arguments]    ${place: str}
    Execute Javascript    document.querySelector('[data-robotframework-id="${place}"]').scrollIntoView({ block: "center" });
    Click Element    css:[data-robotframework-id="${place}"] a

Should Have Been Opened
    [Documentation]    The addresses given to the system are these, in this order, and no other.
    [Arguments]    @{addresses: str}
    ${expected}=    Catenate    SEPARATOR=\n    @{addresses}
    Wait Until Keyword Succeeds    10s    200 ms    Opened Is    ${expected}

Opened Is
    [Documentation]    The lines written down for the system's browser, as given.
    [Arguments]    ${expected: str}
    ${opened}=    Addresses Opened
    Should Be Equal    ${opened.strip()}    ${expected}

Only The App's Window Is There
    [Documentation]    No second window, and the first still on the settings.
    ${windows}=    Get Window Handles
    Length Should Be    ${windows}    1
    Element Should Be Visible    css:[data-robotframework-id="settings-screen"]

Whole In Its Dialog
    [Documentation]    The element is seen whole, inside the window, with nothing over its middle.
    [Arguments]    ${id: str}
    ${whole}=    Execute Javascript
    ...    const e = document.querySelector('[data-robotframework-id="${id}"]'), r = e.getBoundingClientRect();
    ...    const top = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    ...    return e.contains(top) && r.top >= 0 && r.bottom <= innerHeight && e.scrollWidth <= e.clientWidth;
    Should Be True    ${whole}    ${id} is cut or covered
