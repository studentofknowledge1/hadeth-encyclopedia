*** Settings ***
Documentation       Smoke: the app starts and shows its root element, in a window within the screen.
Resource            ../../resources/app.resource
Suite Setup         Open The App
Suite Teardown      Close The App
Test Tags           ui    smoke


*** Test Cases ***
App Shows Its Root Element
    [Documentation]    After start, the element app-shell-root is visible.
    Element With ID Should Be Visible    ${ROOT_ELEMENT_ID}

The Window Is Within The Screen
    [Documentation]    As it opens, the title bar and the last line are over the taskbar: on Windows it stood where the
    ...    system put it, its foot under the taskbar, and on a screen of 1366x768 it was higher than the screen.
    ${box: list}=    Execute Javascript
    ...    return [screenX - screen.availLeft, screenY - screen.availTop, outerWidth, outerHeight, screen.availWidth, screen.availHeight];
    Log    ${box}    console=True
    # Windows counts the shadow at the sides and the foot, 8 px, in the window
    Should Be True    $box[1] >= 0 and $box[1] + $box[3] <= $box[5] + 8    the window's height: ${box}
    Should Be True    $box[0] >= -8 and $box[0] + $box[2] <= $box[4] + 8    the window's width: ${box}
