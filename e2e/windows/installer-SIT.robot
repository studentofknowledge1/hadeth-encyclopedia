*** Settings ***
Documentation       The installer on a Windows machine (WIN_HOST, by ssh): it installs for the user alone, the first
...                 start builds the content in the local folder of the profile and keeps user.db in the roaming one, a
...                 newer version with the same data builds nothing again, one with other data builds it anew,
...                 and removed, the program takes the content with it and leaves user.db. The program has its Arabic
...                 name everywhere but in its folder, and a shorter one under its icon on the desktop
...                 (desktop-icon-SIT). The machine must have no copy of the app: the suite stops if it finds one.
...                 Three installers: two of the app's data, one version above the other, and one of a lower version yet
...                 with other data (other-data.sh); and the two folders of packed data, for the numbers:
...                 WIN_HOST=user@host ../.venv/bin/robot -v SETUP_OTHER:<exe> -v SETUP_OLDER:<exe> -v SETUP:<exe>
...                 -v PACKED:<folder> -v PACKED_OTHER:<folder> windows
Library             ../resources/libraries/WindowsMachine.py
Suite Setup         A Machine Without The App
Suite Teardown      Remove The App And    ${WORK}
Test Tags           windows    installer


*** Variables ***
${SETUP: str}           ${EMPTY}
${SETUP_OLDER: str}     ${EMPTY}
${SETUP_OTHER: str}     ${EMPTY}
${PACKED: str}          ${CURDIR}/../../target/packed
${PACKED_OTHER: str}    ${EMPTY}
${WORK: str}            C:\\Temp\\talib-win\\installer
${NAME: str}            موسوعة طالب الحديث
${KEPT_FOLDER: str}     HKCU\\Software\\talib
${UNINSTALL: str}       HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\${NAME}


*** Test Cases ***
The Installer Asks For The Room Of The Content Too
    [Documentation]    The name on its pages, a Latin folder, and the room: its own files and what the first start
    ...    builds, by the manifest of its data (the program itself, some 25 MB, is less than a tenth of a gigabyte).
    ${at: object}=    Places Of The App
    ${texts: list[str]}=    Pages Of The Installer    older
    Should Contain    ${texts}[0]    ${NAME}
    Should Contain    ${texts}    ${at.program}
    ${content: int}=    Room For The Content    ${PACKED}
    ${files: int}=    Size Of The Files    ${PACKED}
    Room Should Be    ${texts}    ${files}    ${content}

It Installs For The User Alone
    [Documentation]    The program and its packed data in the user's folder, its entry in the start menu.
    ${at: object}=    Places Of The App
    Install    other
    FOR    ${file: str}    IN    talib-app.exe    WebView2Loader.dll    uninstall.exe    data\\manifest.json
    ...    licenses\\PrimeIcons-MIT.txt    licenses\\NotoNaskh-OFL.txt
        Should Be There    ${at.program}\\${file}
    END
    Should Be There    ${at.menu}
    ${files: int}=    Files Of The Installed App
    VAR    ${FILES_OF_OTHER: int}=    ${files}    scope=SUITE    # robocop: off=VAR05

It Has Its Arabic Name And A Latin Folder
    [Documentation]    In the start menu, the list of installed programs and the properties of its file. The folder is
    ...    Latin: an Arabic one is not tried under each of Windows' code pages.
    ${at: object}=    Places Of The App
    ${names: object}=    Names Of The App
    Should Be Equal    ${names.listed}    ${NAME}
    Should Be Equal    ${names.described}    ${NAME}
    Should Not Be There    ${at.named}

The First Start Builds The Content In The Local Folder
    [Documentation]    Made again at need: not in the roaming profile, which a managed computer copies over the network;
    ...    user.db is the person's, and there.
    ${at: object}=    Places Of The App
    Start On The Desktop    "${at.program}\\talib-app.exe"
    Wait For There    ${at.local}\\content\\built.json    60
    Should Be There    ${at.roaming}\\user.db
    Should Not Be There    ${at.roaming}\\content

Content Built From Other Data Is No Content For It
    [Documentation]    There is a built.json, of the version before with its own data: the new version builds again, and
    ...    asks for the room of its content, less what it removes first. Its page offers to install over the version
    ...    there: the other choice goes through the uninstaller, whose box deletes the person's data.
    ${texts: list[str]}=    Pages Of The Installer    older
    Should Contain    ${texts}    offered: التثبيت فوقها
    ${content: int}=    Room For The Content    ${PACKED}
    ${freed: int}=    Built Size    ${PACKED_OTHER}
    ${files: int}=    Size Of The Files    ${PACKED}
    Room Should Be    ${texts}    ${files}    ${content}    ${{ -$freed }}

Other Data Is Built Anew, The Person's Kept
    [Documentation]    Over the app as it runs. The content of the version before goes as the build begins: one
    ...    content is on the disk, not two.
    ${at: object}=    Places Of The App
    ${person: str}=    Made At    ${at.roaming}\\user.db
    Install    older
    It Begins By Removing The Content There
    ${seconds: float}=    Wait For There    ${at.local}\\content\\built.json    400
    Log    the build: ${seconds} s    console=True
    On Windows Machine    fc /b "${at.local}\\content\\built.json" "${at.program}\\data\\manifest.json" >nul
    ${again: str}=    Made At    ${at.roaming}\\user.db
    Should Be Equal    ${again}    ${person}

The Same Data Asks For No Room But The Files'
    [Documentation]    Its content is built already.
    ${texts: list[str]}=    Pages Of The Installer    older
    ${files: int}=    Files Of The Installed App
    Room Should Be    ${texts}    ${files}

What It Removes First Is Counted As Free
    [Documentation]    The small content of the other version, where the whole one is.
    ${texts: list[str]}=    Pages Of The Installer    other
    Room Should Be    ${texts}    ${FILES_OF_OTHER}

A Newer Version Builds Nothing Again
    [Documentation]    Over the app as it runs: the installer closes it. A file of the search index that the newer
    ...    version does not have goes: no uninstaller would know it.
    ${at: object}=    Places Of The App
    VAR    ${old_file: str}=    ${at.program}\\data\\index\\of-the-old-version.zst
    On Windows Machine    echo x> "${old_file}"
    ${built: str}=    Time And Size There    ${at.local}\\content\\content.db
    ${old: str}=    On Windows Machine    reg query "${UNINSTALL}" /v DisplayVersion
    Install    newer
    ${new: str}=    On Windows Machine    reg query "${UNINSTALL}" /v DisplayVersion
    Should Not Be Equal    ${old}    ${new}
    Should Not Be There    ${old_file}
    Content Should Be As Built    ${built}

A Version Installed After The Old One Is Removed Builds Nothing Again
    [Documentation]    What the installer's own page offers first: it runs the uninstaller in the program's folder
    ...    (`_?=`), which leaves the content for the version to come.
    ${at: object}=    Places Of The App
    ${built: str}=    Time And Size There    ${at.local}\\content\\content.db
    Run On The Desktop    "${at.program}\\uninstall.exe" /S _?=${at.program}
    Should Not Be There    ${at.program}\\talib-app.exe
    Content Should Be As Built    ${built}
    Install    newer
    Should Be There    ${at.program}\\talib-app.exe

Removed It Takes The Content With It And Leaves The Person's Data
    [Documentation]    The program, its menu entry, its registry entries and the 1.4 GB it built go; user.db stays.
    ${at: object}=    Places Of The App
    Run On The Desktop    "${at.program}\\uninstall.exe" /S
    Wait For There    ${at.program}    60    gone=${True}
    Wait For There    ${at.local}\\content    60    gone=${True}
    Should Not Be There    ${at.roaming}\\content
    Should Not Be There    ${at.menu}
    Should Be There    ${at.roaming}\\user.db
    FOR    ${key: str}    IN    ${UNINSTALL}    ${KEPT_FOLDER}
        ${left: str}=    On Windows Machine    reg query "${key}" >nul 2>&1 && echo there || echo gone
        Should Be Equal    ${left.strip()}    gone    still in the registry: ${key}
    END


*** Keywords ***
A Machine Without The App
    [Documentation]    No copy of the app there (one would be somebody's), and the installers brought.
    The App Should Not Be There
    Copy To Windows    ${SETUP_OTHER}    ${WORK}\\other
    Copy To Windows    ${SETUP_OLDER}    ${WORK}\\older
    Copy To Windows    ${SETUP}    ${WORK}\\newer

Install
    [Documentation]    Run the installer kept in the folder (older or newer) without its windows.
    [Arguments]    ${which: str}
    ${name: str}=    On Windows Machine    dir /b "${WORK}\\${which}"
    Run On The Desktop    "${WORK}\\${which}\\${name}" /S

It Begins By Removing The Content There
    [Documentation]    The app started, building: neither content.db nor its mark is there, but in the build's folder.
    ${at: object}=    Places Of The App
    Start On The Desktop    "${at.program}\\talib-app.exe"
    Wait For There    ${at.local}\\content\\.building\\content.db    60
    Should Not Be There    ${at.local}\\content\\content.db
    Should Not Be There    ${at.local}\\content\\built.json

Pages Of The Installer
    [Documentation]    The texts of the pages of the installer kept in the folder, up to that of the program's folder.
    [Arguments]    ${which: str}
    ${name: str}=    On Windows Machine    dir /b "${WORK}\\${which}"
    ${texts: list[str]}=    Texts Of The Installer    ${WORK}\\${which}\\${name}
    RETURN    ${texts}

Size Of The Files
    [Documentation]    The bytes of the packed data in a folder here.
    [Arguments]    ${folder: str}
    ${bytes: int}=    Evaluate    sum(p.stat().st_size for p in pathlib.Path($folder).rglob("*") if p.is_file())
    ...    modules=pathlib
    RETURN    ${bytes}

Made At
    [Documentation]    When the file was made: another time is another file.
    [Arguments]    ${path: str}
    ${time: str}=    Powershell There    (Get-Item '${path}').CreationTimeUtc.Ticks
    RETURN    ${time}

Should Be There
    [Documentation]    The file or folder is on the machine.
    [Arguments]    ${path: str}
    ${there: bool}=    There Is    ${path}
    Should Be True    ${there}    not there: ${path}

Should Not Be There
    [Documentation]    The file or folder is not on the machine.
    [Arguments]    ${path: str}
    ${there: bool}=    There Is    ${path}
    Should Not Be True    ${there}    there: ${path}

Content Should Be As Built
    [Documentation]    content.db as the first start wrote it: neither removed nor built again.
    [Arguments]    ${built: str}
    ${at: object}=    Places Of The App
    Should Be There    ${at.local}\\content\\built.json
    ${now: str}=    Time And Size There    ${at.local}\\content\\content.db
    Should Be Equal    ${now}    ${built}
