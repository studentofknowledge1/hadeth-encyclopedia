*** Settings ***
Documentation       The program's icon on the desktop of a Windows machine (WIN_HOST, by ssh): one, under the short
...                 name, which Windows does not break inside a word, however the program is installed; none where the
...                 person wants none; the one a version before left under the full name becomes it; and it goes with
...                 the program.
...                 The machine must have no copy of the app and no icon of it: the suite stops if it finds one.
...                 One installer, best the small one of other-data.sh. The program is not started:
...                 WIN_HOST=user@host ../.venv/bin/robot -v SETUP_OTHER:<exe> windows/desktop-icon-SIT.robot
Library             Collections
Library             ../resources/libraries/WindowsMachine.py
Suite Setup         A Machine Without The App
Suite Teardown      Remove The App And    ${WORK}
Test Setup          Remove The Program And Its Icons
Test Tags           windows    installer


*** Variables ***
${SETUP_OTHER: str}     ${EMPTY}
${WORK: str}            C:\\Temp\\talib-win\\icon
${NAME: str}            موسوعة طالب الحديث
${ICON: str}            طالب الحديث
${NOTEPAD: str}         C:\\Windows\\notepad.exe


*** Test Cases ***
A New Install Without Windows Makes One Icon With The Short Name
    [Documentation]    Silent, and with the bar of its progress alone.
    [Template]    A New Install Should Make One Icon
    /S
    /P

A New Install Asked For No Icon Makes None
    [Documentation]    /NS is the installer's own word for it.
    Install    /S /NS
    Icons Should Be

The Box Of The Last Page Makes One Icon With The Short Name
    [Documentation]    It is made after everything else the installer does.
    Go Through The Installer    ${SETUP}    icon=${True}
    Icons Should Be    ${ICON}

The Box Of The Last Page Left Empty Makes None
    [Documentation]    As a person who clears it.
    Go Through The Installer    ${SETUP}    icon=${False}
    Icons Should Be

The Icon Of A Version Before Gets The Short Name
    [Documentation]    Under the full name, as the versions before made it: updated by each way, one icon is left.
    [Template]    The Icon With The Full Name Should Become The Short One
    /S /UPDATE
    /S
    /P
    the windows, the box ticked
    the windows, the box empty

An Icon The Person Deleted Does Not Come Back
    [Documentation]    By an update, or by the windows with the box empty.
    Install    /S /NS
    Install    /S /UPDATE
    Icons Should Be
    Go Through The Installer    ${SETUP}    icon=${False}
    Icons Should Be

An Icon With The Short Name Stays One
    [Documentation]    By each way over the version there.
    Install    /S
    FOR    ${way: str}    IN    /S /UPDATE    /S    the windows, the box ticked    the windows, the box empty
        Install By    ${way}
        Icons Should Be    ${ICON}
    END

A Version Installed After The Old One Is Removed Has One Icon
    [Documentation]    The uninstaller run in the program's folder (`_?=`), as the installer's own page runs it.
    ${at: object}=    Places Of The App
    Install    /S
    Run On The Desktop    "${at.program}\\uninstall.exe" /S _?=${at.program}
    Icons Should Be
    Install    /S
    Icons Should Be    ${ICON}

An Update That Removes The Old Version First Keeps One Icon
    [Documentation]    Told that it is an update, the uninstaller leaves the icon for the version to come.
    ${at: object}=    Places Of The App
    Install    /S
    An Icon With The Full Name Only
    Run On The Desktop    "${at.program}\\uninstall.exe" /S /UPDATE _?=${at.program}
    Icons Should Be    ${NAME}
    Install    /S /UPDATE
    Icons Should Be    ${ICON}

Removed It Takes Its Icons With It
    [Documentation]    The one with the short name, and one with the full name beside it.
    ${at: object}=    Places Of The App
    Install    /S
    Put An Icon On The Desktop    ${NAME}    ${at.program}\\talib-app.exe
    Icons Should Be    ${ICON}    ${NAME}
    Remove The Program
    Icons Should Be

An Icon Of Another Program Stays
    [Documentation]    It has the short name, but does not point to this program: not removed with it.
    Install    /S /NS
    Put An Icon On The Desktop    ${ICON}    ${NOTEPAD}
    Install    /S /UPDATE
    Icons Should Be    ${ICON}
    Remove The Program
    Icons Should Be    ${ICON}


*** Keywords ***
A Machine Without The App
    [Documentation]    No copy of the app there (one would be somebody's), and the installer brought.
    The App Should Not Be There
    ${setup: str}=    Copy To Windows    ${SETUP_OTHER}    ${WORK}\\setup
    VAR    ${SETUP: str}=    ${setup}    scope=SUITE    # robocop: off=VAR05

Install
    [Documentation]    Run the installer with these words of its command line.
    [Arguments]    ${options: str}
    Run On The Desktop    "${SETUP}" ${options}

Install By
    [Documentation]    By words of the command line, or by the windows with the last page's box ticked or empty.
    [Arguments]    ${way: str}
    IF    $way.startswith('/')
        Install    ${way}
    ELSE
        Go Through The Installer    ${SETUP}    icon=${{ $way.endswith('ticked') }}
    END

A New Install Should Make One Icon
    [Documentation]    On a machine without the program.
    [Arguments]    ${options: str}
    Remove The Program And Its Icons
    Install    ${options}
    Icons Should Be    ${ICON}

The Icon With The Full Name Should Become The Short One
    [Documentation]    A version there with its icon under the full name, then another over it.
    [Arguments]    ${way: str}
    Install    /S
    An Icon With The Full Name Only
    Install By    ${way}
    Icons Should Be    ${ICON}

An Icon With The Full Name Only
    [Documentation]    As the versions before left the desktop.
    ${at: object}=    Places Of The App
    Remove The Icons
    Put An Icon On The Desktop    ${NAME}    ${at.program}\\talib-app.exe
    Icons Should Be    ${NAME}

Icons Should Be
    [Documentation]    The icons of the program on the desktop, by their names; none when no name is given.
    [Arguments]    @{names: str}
    ${there: list[str]}=    Icons On The Desktop
    Lists Should Be Equal    ${there}    ${names}    ignore_order=${True}

Remove The Program
    [Documentation]    As a person removes it: the uninstaller goes on in a copy of itself after it has returned.
    ${at: object}=    Places Of The App
    Run On The Desktop    "${at.program}\\uninstall.exe" /S
    Wait For There    ${at.program}    60    gone=${True}
    Wait Until Keyword Succeeds    30x    1s    The Uninstaller Has Ended

The Uninstaller Has Ended
    [Documentation]    The key of the program's folder is the last thing it removes, after the icon.
    On Windows Machine    reg query "HKCU\\Software\\talib" >nul 2>&1 && exit 1 || exit 0

Remove The Program And Its Icons
    [Documentation]    The desktop and the machine as before the suite.
    ${at: object}=    Places Of The App
    ${there: bool}=    There Is    ${at.program}\\uninstall.exe
    IF    ${there}    Remove The Program
    Remove The Icons
