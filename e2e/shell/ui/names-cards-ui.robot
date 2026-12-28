*** Settings ***
Documentation       UI: wherever a narrator's or a scholar's name is shown, resting on it opens his card, and wherever a
...                 text is linked, its reference's card (رواة الكتب of مقارنة
...                 المصنفات, and تصنيفات الرواة of المعاجم والفهارس, once showed names that said nothing). Every screen is
...                 walked with resources/scripts/names.js: one name of each kind of place is rested on with the
...                 pointer and entered with the keyboard, and a name of the data that no card knows of fails too, so a
...                 new list cannot be without it. What is meant to have none is listed with its reason in
...                 resources/libraries/Names.py.
Library             ../../resources/libraries/Names.py
Resource            ../../resources/fits.resource
Resource            ../../resources/search-ui.resource
Suite Setup         Open The App With Long Names
Suite Teardown      Close The App With Its User Data
Test Tags           ui    shell    narrators


*** Variables ***
${COMPARED}         css:[data-robotframework-id="compare-screen"] a[href^="#/narrator/"]


*** Test Cases ***
The Finder Finds A Name Without A Card
    [Documentation]    The finder itself, on a name drawn in the open: without it the other tests would pass on anything.
    Show    /settings
    Draw A Fault    <p>عن <b>عبد الرزاق الصنعاني</b> قال</p>
    ${told}=    Run Keyword And Expect Error    *a name without a card at fault*    Every Name Should Have Its Card
    Should Contain    ${told}    عبد الرزاق الصنعاني
    Draw A Fault    <p>عن <a href="#/narrator/3447">عبد الرزاق الصنعاني</a> قال</p>
    Every Name Should Have Its Card

The Narrators Of The Books Compared
    [Documentation]    The user's first place.
    Show Fresh    /compare
    Press    compare-tab-narrators
    Check Books    compare-narrator-books    صحيح مسلم
    Wait Until Element Is Visible    ${COMPARED}    20s
    The Names Should Have Their Cards
    A Name Should Open His Card    ${COMPARED}

The Narrators Who Added To The Books They Transmit
    [Documentation]    زوائد الرواة عن المصنفين.
    Show    /compare
    Press    compare-tab-extra
    Wait Until Element Is Visible    ${COMPARED}    20s
    The Names Should Have Their Cards

The Hadiths Of The Books Compared
    Show Fresh    /compare
    Choose Option    compare-book    صحيح البخاري
    Check Books    compare-others    صحيح مسلم
    Wait For    compare-matn
    The Names Should Have Their Cards
    Press    compare-mode-additions
    Wait For    nodes-item
    The Names Should Have Their Cards

The Narrators By Their Classes
    [Documentation]    The user's second place: تصنيفات الرواة, الاختلاط first and then each other class.
    Show Fresh    /reference/classes
    Wait For    reference-class
    Click Element    xpath://*[@data-robotframework-id="reference-class" and contains(., "الاختلاط")]
    Wait For    reference-class-narrator
    The Names Should Have Their Cards
    A Name Should Open His Card    css:[data-robotframework-id="reference-class-narrator"]
    ${classes}=    Count Of    reference-class
    FOR    ${i}    IN RANGE    ${classes}
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="reference-class"]')[${i}].click()
        The Names Should Have Their Cards
    END

The Other Reference Works
    FOR    ${kind}    IN    subjects    gharib    places    proverbs    compound    terms    chains    controversy
        Show    ${{ "/subjects" if $kind == "subjects" else "/reference/" + $kind }}
        The Names Should Have Their Cards
    END

The Narrators Found Inside A Section
    [Documentation]    Found in the chains, with those above each, and in all the classes.
    FOR    ${section}    IN    chains    classes
        Show Fresh    /reference/${section}
        Enter    reference-filter    عطاء
        Wait For    reference-hit
        The Names Should Have Their Cards
        A Name Should Open His Card    css:[data-robotframework-id="reference-hit"] [data-card-of]
        Press    reference-filter-clear
    END

The Scholars, Those They Spoke Of And The Terms They Used
    FOR    ${kind}    IN    judgments    critics    sciences
        Show    /scholars/${kind}
        Press    scholars-row
        Wait For    scholars-item
        The Names Should Have Their Cards
    END
    Show    /scholars/terms
    Press    scholars-row
    Wait For    scholars-term-saying
    The Names Should Have Their Cards

The List Of The Narrators, And Those Opened Last
    Show    /narrator/3447
    Wait For    narrator-fields
    Show    /narrator/3320
    Wait For    narrators-recent-item
    The Names Should Have Their Cards

The List Moving Under The Pointer Opens No Card
    [Documentation]    At a click on the second narrator the first is added over the list, in «فُتح مؤخرًا», and the list goes
    ...    down: the one who came under the pointer had his card opened, though the person had not moved to him.
    Show    /settings
    Execute Javascript    localStorage.removeItem("talib.narrators"); window.talibOld = true; location.reload()
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Arabic Digits
    Show    /narrators
    Press    narrators-row
    Page Should Not Contain Element    css:[data-robotframework-id="narrators-recent-item"]
    Wait Until The Page Is Still
    ${row}=    Get WebElement    xpath:(//*[@data-robotframework-id="narrators-row"])[5]
    ${clicked}=    Get Element Attribute    ${row}    href
    Click Element    ${row}
    Wait For    narrators-recent-item
    ${under}=    Execute Javascript
    ...    const r = arguments[0]; return r.closest("a:hover")?.getAttribute("href") ?? "";    ARGUMENTS    ${row}
    Should Not Be Equal    ${under}    ${clicked}    the list did not move: the test proves nothing
    Sleep    900ms    longer than a card takes to open
    Page Should Not Contain Element    css:[data-robotframework-id="narrator-card"]
    Mouse Over    css:li:has(> .on[data-robotframework-id="narrators-row"]) + li [data-robotframework-id="narrators-row"]
    Wait For    narrator-card

A Narrator's Teachers, Students, Sayings, Classes And Biography
    Show    /narrator/3320
    FOR    ${tab}    IN    teachers    students    books    sayings    forms    relations    biography
        Press    narrator-tab-${tab}
        The Names Should Have Their Cards
    END
    Show    /narrator/3320
    Press    narrator-tab-teachers
    Press    narrator-person-count
    Wait For    nodes-item
    The Names Should Have Their Cards

The Search, Its Conditions, What It Offers And What It Found
    Show Fresh    /search
    Open The Search Options
    Enter    search-narrator-find    عبد الرزاق
    Wait For    search-narrator-option
    The Names Should Have Their Cards
    Click Element    css:[data-robotframework-id="search-narrator-option"]
    Wait For    search-narrator
    Wait For    search-hit
    The Names Should Have Their Cards
    Show Fresh    /search
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Press    search-clear
    Wait For    search-past-tag
    The Names Should Have Their Cards

A Hadith, Its Services And Its Chains
    Show    /node/122877
    Wait For    viewer-content
    The Names Should Have Their Cards
    ${kinds}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-kinds"] [data-robotframework-id]')].map((e) => e.dataset.robotframeworkId);
    Should Not Be Empty    ${kinds}
    FOR    ${kind}    IN    @{kinds}
        Press    ${kind}
        The Names Should Have Their Cards
    END
    Show    /chains/122877
    Wait For    chain-tree-node
    The Names Should Have Their Cards

The Critics Of A Hadith, In Its Services And In Its Line Of Soundness
    Show    /node/89054
    Press    services-grade
    Wait For    judgment-critic-link
    The Names Should Have Their Cards
    Show    /node/101201
    Wait For    soundness-scholar
    The Names Should Have Their Cards

The Takhreej, The Books, The Statistics, The Comments And The Settings
    [Documentation]    The balls of the tree of the texts say whose they are as a name does.
    Show Fresh    /takhreej/122877
    Wait For    takhreej-matn
    The Names Should Have Their Cards
    A Name Should Open His Card    css:[data-robotframework-id="takhreej-ball"]
    FOR    ${screen}    IN    /books    /statistics    /comments    /settings
        Show    ${screen}
        The Names Should Have Their Cards
    END

A Click On A Name Shows Him, Not His Card
    [Documentation]    In the list of the narrators the one clicked opens beside the list: his card does not come over
    ...    him while the pointer is still on his name; the card of the next one stands beside the list, not over it.
    Show    /narrator/3320
    Wait Until The Page Is Still
    ${row}=    Get WebElement    css:[data-robotframework-id="narrators-row"]:not(.on)
    Click Element    ${row}
    Sleep    700ms    longer than a card takes to open
    Page Should Not Contain Element    css:[data-robotframework-id="narrator-card"]
    Mouse Over    css:li:has(> .on[data-robotframework-id="narrators-row"]) + li [data-robotframework-id="narrators-row"]
    Wait For    narrator-card
    ${over}=    Execute Javascript
    ...    const card = document.querySelector('[data-robotframework-id="narrator-card"]').getBoundingClientRect();
    ...    const table = document.querySelector('[data-robotframework-id="narrators-table"]');
    ...    const list = table.getBoundingClientRect();
    ...    // the list's scroll bar, at its left, takes 15 px on Windows and none on Linux
    ...    return card.right > list.left + table.offsetWidth - table.clientWidth && card.left < list.right;
    Should Not Be True    ${over}    the card is over the list


*** Keywords ***
The Names Should Have Their Cards
    [Documentation]    Once nothing on the screen is loading or changing.
    Wait Until The Page Is Still
    Every Name Should Have Its Card

A Name Should Open His Card
    [Documentation]    The first name found by the locator: the pointer resting on it shows his name, his grade, and the
    ...    dot beside the name, where it has one, has that grade.
    [Arguments]    ${name: str}
    ${id}=    Get Element Attribute    ${name}    data-card-of
    IF    $id is None
        ${href}=    Get Element Attribute    ${name}    href
        ${id}=    Evaluate    int($href.split("/")[-1])
    END
    ${n}=    Api Get    /v1/narrators/${id}
    Mouse Over    ${name}
    Wait For    narrator-card-name
    Text Should Be    narrator-card-name    ${{ $n["short_name"] or $n["name"] }}
    ${dot}=    Get Element Count    ${name} .gdot
    IF    ${dot}
        Element Attribute Value Should Be    ${name} .gdot    data-grade    ${n}[grade][grade]
    END
    Element Attribute Value Should Be    css:[data-robotframework-id="narrator-card"] .gdot    data-grade    ${n}[grade][grade]
    Put The Pointer Away
    Wait For Absent    narrator-card
