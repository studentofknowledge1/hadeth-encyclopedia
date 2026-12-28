*** Settings ***
Documentation       UI: every text fits the box it is drawn in (a place once ran over
...                 the next card, and a ح and a م were cut in a list). Each screen is walked with the detector of
...                 resources/scripts/fits.js, in the three fonts of the text, at the smallest, the normal and the
...                 largest size of the interface, in a window of 1024x600 and of 1920x1080: no text cut without a sign, no
...                 «…» whose whole is told nowhere, no top or bottom of a letter cut, nothing out of its card, its
...                 column or the window, no text over another, nothing to scroll sideways. What is meant to be so is
...                 listed with its reason in resources/libraries/Fits.py. The hadith's services, the cards and the
...                 dialogs: fits-hadith-ui.robot.
Resource            ../../resources/fits.resource
Resource            ../../resources/search-ui.resource
Suite Setup         Open The App With Long Names
Suite Teardown      Close The App With Its User Data
Test Tags           ui    shell    fits


*** Variables ***
# وائل بن حجر, whose lineage is a paragraph (405 letters)
${LONG LINEAGE: str}    /narrator/6760


*** Test Cases ***
The Detector Finds A Cut Letter, A Cut Text, A Text Over Another And One Out Of Its Card
    [Documentation]    The detector itself, on faults drawn on purpose in an empty corner of the app: without it the other
    ...    tests would pass on anything.
    Show    /settings
    Draw A Fault    <div style="overflow:hidden;height:10px;line-height:10px">صحيح مسلم</div>
    The Detector Should Find    ink
    Draw A Fault    <div style="overflow:hidden;white-space:nowrap">${LONG NAME}</div>
    The Detector Should Find    side
    Draw A Fault    <div style="background:#eee;width:60px;white-space:nowrap">${LONG NAME}</div>
    The Detector Should Find    out
    Draw A Fault    <div style="height:20px">صحيح البخاري</div><div style="margin-top:-20px">صحيح مسلم</div>
    The Detector Should Find    overlap
    Draw A Fault    <select style="height:10px;padding:0;border:0;appearance:none;line-height:1"><option>صحيح</option></select>
    The Detector Should Find    ink
    Draw A Fault    <div style="overflow-x:auto;width:90px;white-space:nowrap">${LONG NAME}</div>
    The Detector Should Find    sideways
    Draw A Fault    <div style="line-height:1.8">صحيح مسلم</div>
    The Detector Should Find Nothing

The Books, With Places To Go On From
    [Documentation]    The place ran out of its card, over «من أوله» and the next card.
    Show    /books
    Keep Places In The Books
    Wait For    books-recent
    The Screen Should Fit
    Press    books-tab-services
    Wait For    book-34-place
    The Screen Should Fit

The Compared Books In Their Fields
    [Documentation]    صحيح and مسلم lost the bottoms of their ح and م in the two fields.
    Show Fresh    /compare
    Choose Option    compare-book    صحيح البخاري
    Check Books    compare-others    صحيح مسلم
    Wait For    compare-matn
    The Screen Should Fit
    Press    compare-mode-additions
    Wait For    nodes-item
    The Screen Should Fit

The Hadiths Of Many Books Side By Side
    [Documentation]    Three columns or one, the row of the books, the places of a hadith a book has often, a long matn
    ...    unfolded.
    Show Fresh    /compare
    Choose Option    compare-book    مسند أحمد
    Check Books    compare-others    صحيح البخاري    صحيح مسلم    سنن أبي داود    جامع الترمذي    سنن النسائي
    Wait For    compare-matn
    Wait For    compare-beside
    Press    compare-whole
    The Screen Should Fit

The Compared Books' Lists, Open
    Show Fresh    /compare
    Click Element    css:[data-robotframework-id="compare-others"] button
    Wait Until Element Is Visible    css:[data-robotframework-id="compare-others"] label
    The Screen Should Fit
    Press Keys    None    ESCAPE

The Narrators Of The Books Compared
    Show Fresh    /compare
    Press    compare-tab-narrators
    Check Books    compare-narrator-books    صحيح مسلم
    Wait For    compare-narrator
    The Screen Should Fit
    Press    compare-tab-extra
    Wait For    compare-extra
    The Screen Should Fit

The Search, Its Conditions With Long Names
    Show Fresh    /search
    Open The Search Options
    Enter    search-text    إنما الأعمال بالنيات
    Search Also    ${LONG NAME}
    Find And Pick    search-topic    ${LONG NAME}
    Find And Pick    search-narrator    وائل بن حجر
    Enter    search-exclude    ${LONG NAME}
    Press Keys    css:[data-robotframework-id="search-exclude"]    RETURN
    Wait For    search-excluded
    The Screen Should Fit
    Press    search-clear
    Wait For    search-past-item
    Enter    search-exclude    يوم الجمعة
    Press Keys    css:[data-robotframework-id="search-exclude"]    RETURN
    Wait For    search-only-excluded
    The Screen Should Fit

The Books A Search Is In, And Their List Open
    Show    /search/السواك
    Wait For    search-hit
    Search In    ${LONG NAME}
    The Screen Should Fit
    Press    search-books
    Wait For    search-books-find
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    search-books-clear
    Wait Until Page Contains Element    css:[data-robotframework-id="search-run"][aria-busy="false"]

The Results Of A Search, And None
    Show    /search/الصلاة
    Wait For    search-hit
    The Screen Should Fit
    Show    /search/ككككككك
    Wait For    search-advice
    The Screen Should Fit

The Narrators' List And A Long Lineage
    Show    ${LONG LINEAGE}
    Wait For    narrator-fields
    The Screen Should Fit

A Narrator's Tabs
    Show    /narrator/3320
    FOR    ${tab}    IN    teachers    books    sayings    forms    relations    biography
        Press    narrator-tab-${tab}
        The Screen Should Fit
    END

The Lexicons And The Indexes
    FOR    ${kind}    IN    subjects    gharib    places    proverbs    classes    compound    terms    chains    controversy
        Show    ${{ "/subjects" if $kind == "subjects" else "/reference/" + $kind }}
        The Screen Should Fit
    END
    Show    /reference/indexes
    Wait Until Element Is Visible    css:[data-robotframework-id="reference-items"] a    20s
    Click Element    css:[data-robotframework-id="reference-items"] a
    Wait For    nodes-item
    The Screen Should Fit

The Topics, Their Longest Way And Their Longest Level
    [Documentation]    The cards, 16 levels in columns, and 268 topics in one.
    Show    /subjects
    Wait For    subjects-cards
    The Screen Should Fit
    FOR    ${topic}    IN    20364    38135
        Show    /subjects/${topic}
        Wait For    nodes-item
        The Screen Should Fit
    END

The Search Inside A Section, What It Found And One Opened
    [Documentation]    Long names under long paths in the narrow column of a section, a page of them, one opened in the
    ...    tree, and words found nowhere.
    [Template]    The Section's Search Should Fit
    subjects    بر الوالدين
    gharib    وا
    places    الم
    terms    المرسل
    chains    عبد الرحمن بن
    controversy    الوضوء
    classes    محمد بن عبد

The Scholars' Sayings
    FOR    ${kind}    IN    judgments    critics    sciences
        Show    /scholars/${kind}
        Press    scholars-row
        Wait For    scholars-item
        The Screen Should Fit
    END
    Show    /scholars/terms
    The Screen Should Fit

The Statistics And The Settings
    FOR    ${screen}    IN    /statistics    /settings
        Show    ${screen}
        The Screen Should Fit
    END

The Tree Of The Texts, Its Choices And Its Lists
    [Documentation]    A tree of long matns, one of three groups with every grade, the choices of «انسخ», the additions and
    ...    the takhreej books of a hadith.
    FOR    ${hadith}    IN    5412    148001    122877
        Show Fresh    /takhreej/${hadith}
        Wait For    takhreej-matn
        The Screen Should Fit
    END
    Press    takhreej-copy
    Wait For    takhreej-copy-menu
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    takhreej-view-additions
    Wait For    takhreej-addition
    The Screen Should Fit
    Press    takhreej-view-books
    Wait For    takhreej-books-section
    The Screen Should Fit

The Comments And The Scopes With Long Names
    Show Fresh    /comments
    Wait For    comments-comment
    The Screen Should Fit
    Press    comments-edit
    Wait For    comments-category-pick
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    comments-tab-scopes
    Wait For    comments-scopes
    Click Element    css:[data-robotframework-id="comments-scope-books"] button
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    comments-tab-backup
    The Screen Should Fit

The Side Menu Open, And A Row Of Tabs
    Show    /search/الصلاة
    Wait For    search-hit
    FOR    ${i}    IN RANGE    6
        Execute Javascript    document.querySelectorAll('[data-robotframework-id="search-hit"]')[${i}].click()
        Wait For    viewer-content
        Execute Javascript    document.querySelector('[data-robotframework-id="tab-0-show"]').click()
        Wait For    search-hit
    END
    ${folded}=    Get Element Attribute    css:[data-robotframework-id="nav-toggle"]    aria-expanded
    IF    "${folded}" == "false"    Press    nav-toggle
    The Screen Should Fit


*** Keywords ***
The Section's Search Should Fit
    [Documentation]    What is typed in a section, found, opened, and not found.
    [Arguments]    ${section: str}    ${typed: str}
    Show    ${{ "/subjects" if $section == "subjects" else "/reference/" + $section }}
    Enter    reference-filter    ${typed}
    Wait For    reference-hit
    The Screen Should Fit
    Press    reference-hit
    The Screen Should Fit
    Enter    reference-filter    ككككككككك
    Wait For    no-match
    The Screen Should Fit
    Press    reference-filter-clear
