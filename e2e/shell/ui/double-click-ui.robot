*** Settings ***
Documentation       UI: a double click on a link does what one click does (it once went back to the
...                 first screen on the same tab). The second click fell on what the new screen has under the pointer, and
...                 a row of a tree or a narrator of the chain tree had an action of its own for it: both are gone
...                 (clicks.ts). An empty address («#») is no way back to the first screen (router.ts).
Library             ../../resources/libraries/Pointer.py
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Setup          Only The Home Tab
Test Tags           ui    shell


*** Test Cases ***
A Double Click On A Book Opens It At Its First Text
    [Documentation]    المعجم الكبير of إحصائيات opens in a tab at node 299889; the second click fell on «التالي» there
    ...    (299890).
    Show    /statistics
    Wait Until Element Is Visible    css:[data-robotframework-id="statistics-screen"] a[href="\#/book/12"]    timeout=20s
    Click Twice    css:[data-robotframework-id="statistics-screen"] a[href="\#/book/12"]
    Wait For    viewer-content
    Sleep    1s    a second click would have gone on by now
    Location Hash Should Be    \#/node/299889
    Tabs Should Be    2

A Double Click On A Narrator Of A Text Opens Him Once
    [Documentation]    عبد الله بن مسلمة in Abu Dawud 1: his page in one tab; the second click opened a search of his
    ...    hadiths in another.
    Set Window Size    1280    800
    Show    /node/89054
    Click Twice    css:[data-robotframework-id="text-narrator-3919"]
    Wait For    narrator-tab-teachers
    Sleep    1s    a second click would have opened its tab by now
    Location Hash Should Be    \#/narrator/3919
    Tabs Should Be    2

A Double Click On A Narrator Opened Lately Opens Him And Not Another
    [Documentation]    The narrator opened goes to the head of the list, so the second click fell on another one.
    FOR    ${id}    IN    4    128    822
        Show    /narrator/${id}
        Wait For    narrator-tab-teachers
        Show    /narrators
        Wait Until Element Is Visible    css:[data-robotframework-id="narrators-recent-item"][href="\#/narrator/${id}"]    10s
    END
    VAR    ${second}=    css:[data-robotframework-id="narrators-recent-item"][href="\#/narrator/128"]
    Click Twice    ${second}
    Sleep    1s    a second click would have opened another by now
    Location Hash Should Be    \#/narrator/128

A Double Click In The Chain Tree Shows The Narrator's Card And Folds Nothing
    Show    /chains/7
    Wait For    chain-tree-node
    ${before}=    Count Of    chain-tree-node
    # the second narrator with a branch open under him (the first is the Companion, at the edge of the tree)
    ${i}=    Execute Javascript
    ...    return document.querySelectorAll('.node:has([data-robotframework-id="chain-tree-fold"][aria-expanded="true"])')[1].dataset.i
    Click Twice    css:.node[data-i="${i}"] [data-robotframework-id="chain-tree-node"]    0.05
    Wait For    chain-tree-card-chains
    ${after}=    Count Of    chain-tree-node
    Should Be Equal As Integers    ${after}    ${before}

A Double Click On A Heading Of The Contents Reads It And Folds Nothing
    Show    /node/89054
    Show The Contents
    Wait For    viewer-tree-fold
    Click Twice    css:[data-robotframework-id="viewer-tree-item"]
    ${once}=    Open Branches After A Second
    Show    /node/89054
    Show The Contents
    Click Element    css:[data-robotframework-id="viewer-tree-item"]
    ${single}=    Open Branches After A Second
    Should Be Equal    ${once}    ${single}

The Same Button Pressed Twice Quickly Is Asked Twice
    [Documentation]    «التالي» from the hadith 7: two presses 150 ms apart go two texts on.
    ${first}=    Api Get    /v1/nodes/7
    ${second}=    Api Get    /v1/nodes/${first}[next_paragraph]
    Show    /node/7
    Wait For    viewer-next
    Click Twice    css:[data-robotframework-id="viewer-next"]    0.4
    Wait Until Keyword Succeeds    5s    200 ms    Location Hash Should Be    \#/node/${second}[next_paragraph]

An Empty Address Leaves The Tab Where It Is
    Show    /node/7
    Execute Javascript    location.hash = "#";
    Sleep    0.5s    the address is heard
    Element Should Be Visible    css:[data-robotframework-id="viewer-content"]
    Location Hash Should Be    \#/node/7


*** Keywords ***
Only The Home Tab
    [Documentation]    Close every tab but home, which shows the books.
    Execute Javascript
    ...    const all = document.querySelector('[data-robotframework-id="tabs-close-all"]')
    ...    ?? document.querySelector('[data-robotframework-id="tab-1-close"]');
    ...    all?.click();
    Show Fresh    /books
    Wait For    books-screen

Tabs Should Be
    [Documentation]    The tab bar shows so many tabs.
    [Arguments]    ${expected: int}
    ${n}=    Get Element Count    css:[data-robotframework-id="tabs"] [role="tab"]
    Should Be Equal As Integers    ${n}    ${expected}

Open Branches After A Second
    [Documentation]    The headings of the contents that are open, once the text is read.
    Sleep    1s    the heading's text is read and its branch shown
    ${open}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="viewer-tree"] [aria-expanded="true"]')]
    ...    .map((li) => li.querySelector("[data-id]").dataset.id).join(",")
    RETURN    ${open}
