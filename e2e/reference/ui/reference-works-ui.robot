*** Settings ***
Documentation       UI: the reference works are walked as a person walks them, by clicks on their tabs. Every one of
...                 them shows something, and an entry shows its own text, with its reference (معجم البلدان
...                 was once empty, a word of معجم الغريب had another word's explanation, a term of المصطلحات another
...                 term's, and a proverb opened an empty reader).
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /reference
Suite Teardown      Close The App
Test Setup          Show Fresh    /reference
Test Tags           ui    reference


*** Test Cases ***
The Places Are Listed After A Click On Their Tab
    Press    reference-tab-places
    ${letters: list}=    Api Get    /v1/trees/lexicon-3/children?parent=0
    ${n: int}=    Get Length    ${letters}
    Should Be True    ${n} == 28
    Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    reference-tree-item    ${n}

The Places Stand Under Their Own Letter
    [Documentation]    The letter «ت» was written «ث» in the data, which has «ث» again after it:
    ...    the 28 letters are each shown once, and تبوك stands under «ت».
    Press    reference-tab-places
    Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    reference-tree-item    28
    ${letters: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="reference-tree-item"]')].map((e) => e.innerText.trim());
    Lists Should Be Equal    ${letters}    ${{ [*"أبتثجحخدذرزسشصضطظعغفقكلمن", "هـ", "و", "ي"] }}
    Pick In The Tree    ت
    Pick In The Tree    تبوك
    First Text Should Contain    تبوك

A Place Has Its Text, Its Reference And The Hadiths That Name It
    Press    reference-tab-places
    Pick In The Tree    أ
    Pick In The Tree    الأبطح
    Wait Until Keyword Succeeds    10s    200 ms    Count Should Be    reference-text    2
    ${text: str}=    Text Of    reference-text
    Should Contain    ${text}    والأبطح يضاف إلى مكة
    ${ref: str}=    Text Of    reference-text-ref
    Should Contain    ${ref}    معجم البلدان 1/74
    ${hadiths: list}=    Api Get    /v1/attribute-nodes?source=hadith&tag=علم_مكان&value=80001371
    ${n: int}=    Get Length    ${hadiths}
    Number Should Be    nodes-total    ${n}
    Wait Until Page Contains Element    css:.word-hadiths mark
    Press    reference-text-ref
    Wait For    viewer-content
    Page Should Contain Stored Text    والأبطح يضاف إلى مكة

The Places Lead To The Book They Are From
    Press    reference-tab-places
    Press    reference-places-book
    Wait For    viewer-screen
    Wait Until Page Contains    معجم البلدان

A Rare Word Has Its Own Explanation
    Press    reference-tab-gharib
    Pick In The Tree    أ
    Pick In The Tree    أبب
    First Text Should Contain    المرعى المتهيئ للرعي
    Pick In The Tree    الأب
    First Text Should Contain    المرعى المتهيئ للرعي
    Pick In The Tree    أبد
    First Text Should Contain    الأوابد جمع آبدة

A Term Has Its Own Texts
    Press    reference-tab-terms
    Open In The Tree    المصطلح
    Pick In The Tree    المرسل الخفي
    Wait Until Keyword Succeeds    10s    200 ms    Bare Text Should Contain    nodes-list    المراسيل الخفي

A Proverb Opens The Text It Stands In
    Press    reference-tab-proverbs
    Press    reference-proverb
    Wait For    viewer-content
    Wait Until Page Contains Element    css:[data-robotframework-id="viewer-content"] mark
    Bare Text Should Contain    viewer-content    إنما مثلي ومثل الأنبياء قبلي

Every Reference Work Shows Something After A Click On Its Tab
    [Template]    Tab Shows
    gharib    reference-tree-item
    places    reference-tree-item
    indexes    reference-items
    proverbs    reference-proverb
    classes    reference-class
    compound    nodes-item
    terms    reference-tree-item
    chains    reference-tree-item
    controversy    reference-tree-item


*** Keywords ***
Tab Shows
    [Documentation]    A click on the tab shows a list with something in it.
    [Arguments]    ${tab: str}    ${list: str}
    Press    reference-tab-${tab}
    Wait For    ${list}
    ${words: str}=    Text Of    ${list}
    Should Not Be Empty    ${words}

Pick In The Tree
    [Documentation]    A click on the item of the tree with exactly this label (its marks aside).
    [Arguments]    ${label: str}
    VAR    ${item: str}=    xpath://button[contains(@class,'tree-label') and normalize-space()='${label}']
    Wait Until Element Is Visible    ${item}    10s
    Scroll Element Into View    ${item}
    Click Element    ${item}

Open In The Tree
    [Documentation]    Opens the branch with exactly this label by its arrow, when it is folded.
    [Arguments]    ${label: str}
    VAR    ${fold: str}=
    ...    xpath://button[contains(@class,'tree-label') and normalize-space()='${label}']/../button[contains(@class,'fold')]
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-tree-item"]
    ${folded: int}=    Get Element Count    ${fold}\[starts-with(@aria-label,'افتح')]
    IF    ${folded}    Click Element    ${fold}

First Text Should Contain
    [Documentation]    The first explanation shown has the words, the marks aside.
    [Arguments]    ${words: str}
    Wait Until Keyword Succeeds    10s    200 ms    Bare Text Should Contain    reference-text    ${words}

Bare Text Should Contain
    [Documentation]    The element's text has the words, both without their marks and joiners.
    [Arguments]    ${id: str}    ${words: str}
    ${text: str}=    Text Of    ${id}
    ${bare: str}=    Evaluate    re.sub("[\\u064b-\\u0652\\u0670]", "", $text)    modules=re
    Should Contain    ${bare}    ${words}
