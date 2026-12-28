*** Settings ***
Documentation       UI: the first start on a disk without the room for the content. The app knows it before it writes
...                 anything, by the sizes in the packed data's manifest, and says how much is needed and how much there
...                 is; with the room made, «إعادة المحاولة» builds. Before, the build failed halfway, with a guess at the
...                 reason. The disk's free space is given by a file (TALIB_FREE_FILE, set by run-ui.sh). Run it apart, as
...                 first-start-ui.robot, with TALIB_PACKED set:
...                 TALIB_PACKED=<packed dir> e2e/run-ui.sh first-start/ui/room-ui.robot. Without it, it is skipped.
Library             ../../resources/libraries/DiskRoom.py
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Start On A Disk Too Full
Suite Teardown      Close The App
Test Tags           ui    first-start


*** Test Cases ***
What Is Needed And What There Is Are Said
    [Documentation]    By the manifest (`talib-cli room`), with half of it free: no words of an error, and no guess.
    Wait For    setup-room
    ${room: str}=    Room As Written    ${NEEDED}    up=${True}
    ${free: str}=    Room As Written    ${{ $NEEDED // 2 }}    up=${False}
    Text Should Be
    ...    setup-room
    ...    لا تكفي المساحة الخالية على القرص: يحتاج تجهيز المحتوى إلى ${room}، والمتاح ${free}.
    Page Should Not Contain Element    ${{ 'css:[data-robotframework-id="setup-error"]' }}
    Page Should Not Contain    قد يكون السبب

Nothing Is Written
    ${there: bool}=    Evaluate    os.path.exists(os.path.join(os.environ["TALIB_CONTENT_DIR"], "content.db"))    modules=os
    Should Not Be True    ${there}

Asked Again It Says What There Is Then
    Let The Disk Have    ${{ $NEEDED - 1 }}
    Press    setup-retry
    ${free: str}=    Room As Written    ${{ $NEEDED - 1 }}    up=${False}
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    setup-room    والمتاح ${free}.

With The Room Made It Builds
    Let The Disk Have    ${NEEDED}
    Press    setup-retry
    Wait For Absent    setup-room
    Wait Until Page Does Not Contain Element    ${{ 'css:[data-robotframework-id="setup-screen"]' }}    timeout=5 min
    Show    /books
    Wait For    books-count


*** Keywords ***
Start On A Disk Too Full
    [Documentation]    Skip without packed data; else the disk has half of the room, and the app is started.
    ${packed: str}=    Get Environment Variable    TALIB_PACKED    ${EMPTY}
    Skip If    not $packed    TALIB_PACKED is not set: the first start needs packed data (talib-cli pack)
    ${result: object}=    Run Talib    room    --packed    ${packed}
    Should Be Equal As Integers    ${result.rc}    0    ${result.stderr}
    VAR    ${NEEDED: int}=    ${result.stdout}    scope=SUITE    # robocop: off=VAR05
    Let The Disk Have    ${{ $NEEDED // 2 }}
    Open The App
