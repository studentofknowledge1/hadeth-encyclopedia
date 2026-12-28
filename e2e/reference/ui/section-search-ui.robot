*** Settings ***
Documentation       UI: المواضيع and every section of المعاجم والفهارس with a list longer than a glance is searched by one field, in
...                 the same place, that behaves the same (only some had one).
...                 The trees are searched at all their levels; what is found says where it is, and opens there.
Resource            ../../resources/subjects.resource
Resource            ../../resources/tree.resource
Suite Setup         Open The App On    /subjects
Suite Teardown      Close The App
Test Setup          Show Fresh    /subjects
Test Teardown       Empty The Field
Test Tags           ui    reference


*** Variables ***
@{TREES}        subjects    gharib    places    terms    chains    controversy
@{SECTIONS}     @{TREES}    indexes    proverbs    classes    compound


*** Test Cases ***
Every Section Has The Same Field In The Same Place
    [Documentation]    One field in each section, over its list, at the same start (within the padding of a card) and
    ...    without a scroll; it says what it searches. That of المواضيع, a page of its own, is beside its title.
    VAR    @{starts: list}=    @{EMPTY}
    FOR    ${section}    IN    @{SECTIONS}
        Go To Section    ${section}
        Wait For    reference-filter
        Count Should Be    reference-filter    1
        ${at}=    Execute Javascript
        ...    const f = document.querySelector('[data-robotframework-id="reference-filter"]');
        ...    const r = f.getBoundingClientRect();
        ...    const page = f.closest(".page").getBoundingClientRect();
        ...    return [Math.round(page.right - r.right), r.bottom < window.innerHeight, f.placeholder.startsWith("ابحث")];
        Should Be True    ${at}[1] and ${at}[2]    ${section}
        IF    $section != "subjects"    Append To List    ${starts}    ${at}[0]
    END
    Should Be True    max($starts) - min($starts) <= 20    ${starts}

A Topic Deep In The Tree Is Found With Its Place And Opened There
    Enter    reference-filter    بر الوالدين
    ${hits: dict}=    Api Get    /v1/trees/subject/search?q=بر الوالدين
    Found Should Be    ${hits}[total]
    ${where: str}=    Text Of    reference-hit-where
    ${path: str}=    Evaluate    " › ".join(a["label"].strip() for a in $hits["hits"][0]["above"][1:])
    ${path: str}=    Stored    ${path}
    Should Be Equal    ${where}    ${path}
    Press    reference-hit
    ${texts: list}=    Api Get    /v1/subjects/${hits}[hits][0][item][id]/hits
    ${n: int}=    Get Length    ${texts}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    ${n}
    The Columns Should Be Open At    ${hits}[hits][0][item][id]
    Press    reference-hits-back
    Wait For    reference-hit

Harakat, Hamza, Ya And Ta Marbuta Make No Difference
    [Template]    The Two Should Find The Same
    subjects    الصلاة    الصلاه
    subjects    الْإِيمَانُ    الايمان
    gharib    أوابد    اوابد
    chains    البيهقي    البيهقى
    proverbs    الأنبياء    الانبياء
    classes    إسحاق    اسحاق
    compound    الأعمال    الاعمال

A Word As It Stands In A Text Is Found As The Index Has It
    [Documentation]    «الجعظري» was said to have no results, and the lexicon has «جعظري». What
    ...    holds nothing as typed is looked for without what is joined to the word, and that is said by the count.
    [Template]    Should Be Found As
    gharib    الجَعْظَرِيُّ    جعظري
    gharib    والجواظ    جواظ
    places    قباء    قبا
    proverbs    والأنبياء    أنبياء

A Place Is Found And Its Text Shown
    Go To Section    places
    Enter    reference-filter    تبوك
    Wait For    reference-hit
    Press Keys    css:[data-robotframework-id="reference-filter"]    ENTER
    Wait For    reference-text
    ${head: str}=    Get Text    css:.word-head h3
    Should Contain    ${head}    تبوك

A Narrator Is Found In The Chains
    Go To Section    chains
    Enter    reference-filter    ابو هريرة
    ${hits: dict}=    Api Get    /v1/trees/asaned/search?q=ابو هريرة
    Found Should Be    ${hits}[total]
    Press    reference-hit
    Wait For    reference-chain
    ${path: str}=    Evaluate    ",".join(str(a["rawy_id"]) for a in [*$hits["hits"][0]["above"], $hits["hits"][0]["item"]])
    ${texts: list}=    Api Get    /v1/hadith/by-chain?narrators=${path}
    ${n: int}=    Get Length    ${texts}
    Wait Until Keyword Succeeds    15s    200 ms    Number Should Be    nodes-total    ${n}

A Narrator Is Found In All His Classes
    Go To Section    classes
    Enter    reference-filter    عطاء بن السائب
    Wait For    reference-hit
    ${n: int}=    Count Of    reference-hit
    Press    reference-hit
    Wait For    reference-class-narrator
    Wait Until Page Contains Element    css:[data-robotframework-id="reference-class-narrator"].opened
    ${name: str}=    Get Text    css:[data-robotframework-id="reference-class-narrator"].opened
    Should Contain    ${name}    عطاء بن السائب
    ${still: int}=    Count Of    reference-hit
    Should Be Equal    ${still}    ${n}

A Compound Text Is Found By Its Words
    Go To Section    compound
    Enter    reference-filter    الاعمال بالني
    ${ids: list}=    Api Get    /v1/hadith/compound?q=الاعمال بالني
    ${n: int}=    Get Length    ${ids}
    Should Be True    ${n} > 0
    Found Should Be    ${n}
    Number Should Be    nodes-total    ${n}

Nothing Found Is Said, And The Emptied Field Gives The List Back
    [Documentation]    In every section: words found nowhere are said in plain words; by the cross or by Escape the
    ...    list the section starts with is back.
    FOR    ${section}    IN    @{SECTIONS}
        Go To Section    ${section}
        Wait For    reference-filter
        Wait Until Keyword Succeeds    15s    200 ms    The List Should Be Shown    ${section}
        ${before: str}=    The List
        Enter    reference-filter    ككككك
        Wait For    no-match
        Press    reference-filter-clear
        Wait For Absent    no-match
        Wait Until Keyword Succeeds    10s    200 ms    The List Should Be    ${before}
        Enter    reference-filter    ككككك
        Wait For    no-match
        Press Keys    css:[data-robotframework-id="reference-filter"]    ESCAPE
        Wait Until Keyword Succeeds    10s    200 ms    The List Should Be    ${before}
    END

What Was Typed And Found Is Kept
    [Documentation]    A text opened from what was found, and another screen gone to: back in the section, the words,
    ...    what was picked and its place in the tree are as they were left.
    Enter    reference-filter    بر الوالدين
    Press    reference-hit
    Press    nodes-item
    Wait For    viewer-screen
    ${tabs: int}=    Get Element Count    css:[data-robotframework-id^="tab-"][data-robotframework-id$="-show"]
    IF    ${tabs} > 1    Press    tab-0-show    ELSE    Go Back
    Wait For    subjects-screen
    ${typed: str}=    Value Of    reference-filter
    Should Be Equal    ${typed}    بر الوالدين
    Wait For    nodes-item
    Press    reference-hits-back
    Wait For    reference-hit
    Show    /books
    Show    /subjects
    ${typed: str}=    Value Of    reference-filter
    Should Be Equal    ${typed}    بر الوالدين
    Wait For    reference-hit

The Keyboard Alone Finds And Opens
    [Documentation]    The arrows choose among what is found, Enter opens the one chosen.
    Enter    reference-filter    العلم
    Wait For    reference-hit
    ${hits: dict}=    Api Get    /v1/trees/subject/search?q=العلم
    Press Keys    css:[data-robotframework-id="reference-filter"]    ARROW_DOWN    ARROW_DOWN    ENTER
    The Columns Should Be Open At    ${hits}[hits][2][item][id]

The Name Of A Book Typed Among The Terms Opens The Book
    [Documentation]    مقدمة ابن الصلاح is a book of the terms, and no term.
    Go To Section    terms
    Enter    reference-filter    مقدمة ابن الصلاح
    Wait For    book-offer-open
    Element Should Contain    css:[data-robotframework-id="book-offer"]    وهذا اسم كتاب
    Capture Page Screenshot    section-search-book.png
    Press    book-offer-open
    Wait For    viewer-content
    Show The Contents
    Element Should Contain    css:[data-robotframework-id="viewer-title"]    ابن الصلاح
    [Teardown]    NONE


*** Keywords ***
Go To Section
    [Documentation]    By a click: المواضيع in the side menu, another by its tab in المعاجم والفهارس.
    [Arguments]    ${section: str}
    IF    $section == "subjects"
        Press    nav-subjects
        Wait For    subjects-screen
    ELSE
        ${there: int}=    Count Of    reference-screen
        IF    not ${there}    Press    nav-reference
        Press    reference-tab-${section}
    END

Empty The Field
    [Documentation]    The words typed go with the tab: each test starts with an empty field.
    FOR    ${section}    IN    @{SECTIONS}
        Go To Section    ${section}
        ${full: int}=    Count Of    reference-filter-clear
        IF    ${full}    Press    reference-filter-clear
    END

Found Should Be
    [Documentation]    The count under the field, once the answer is there.
    [Arguments]    ${n: int}
    Wait Until Keyword Succeeds    10s    100 ms    Number Should Be    reference-filter-found    ${n}

Should Be Found As
    [Documentation]    The word typed is found by the other, and what is found holds it; the other alone is said by nothing.
    [Arguments]    ${section: str}    ${typed: str}    ${as: str}
    Go To Section    ${section}
    Enter    reference-filter    ${typed}
    Wait Until Keyword Succeeds    10s    100 ms    Text Should Be    found-as    «${as}»
    ${n: int}=    Settled Count
    Should Be True    ${n} > 0
    Enter    reference-filter    ${as}
    Wait For Absent    found-as
    Wait For    reference-filter-found

The Two Should Find The Same
    [Documentation]    Typed in the section the one way and the other, as many are found, and some.
    [Arguments]    ${section: str}    ${one: str}    ${other: str}
    Go To Section    ${section}
    Enter    reference-filter    ${one}
    ${n: int}=    Settled Count
    Should Be True    ${n} > 0
    Enter    reference-filter    ${other}
    ${m: int}=    Settled Count
    Should Be Equal    ${n}    ${m}

Settled Count
    [Documentation]    The count of what is found once the typing's pause and the answer are over.
    Wait For    reference-filter-found
    VAR    ${last: int}=    ${-1}
    FOR    ${_}    IN RANGE    20
        Sleep    0.4s
        ${n: int}=    Number Of    reference-filter-found
        IF    ${n} == ${last}    RETURN    ${n}
        VAR    ${last: int}=    ${n}
    END
    Fail    the count did not settle

The List
    [Documentation]    The words of the list a section starts with.
    ${words: str}=    Execute Javascript
    ...    const ids = ["subjects-cards", "reference-tree", "reference-items", "reference-class", "reference-proverb", "nodes-item"];
    ...    return ids.flatMap((i) => [...document.querySelectorAll("[data-robotframework-id=" + i + "]")])
    ...    .filter((e) => e.offsetParent !== null).map((e) => e.innerText).join("|").trim();
    RETURN    ${words}

The List Should Be Shown
    [Documentation]    The section has read its list.
    [Arguments]    ${section: str}
    ${words: str}=    The List
    Should Not Be Empty    ${words}    ${section}

The List Should Be
    [Documentation]    The list is as it was read before.
    [Arguments]    ${before: str}
    ${words: str}=    The List
    Should Be Equal    ${words}    ${before}
