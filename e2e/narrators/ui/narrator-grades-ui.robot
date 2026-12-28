*** Settings ***
Documentation       UI: the dot of a narrator's grade by Ibn Hajar's words in the Taqrib, and what it says on hover.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Setup          Show Fresh    /narrators
Test Tags           ui    narrators


*** Test Cases ***
The Narrators Decided By Id Show The Colour And Rank Decided
    [Documentation]    The decisions of taqrib.rs `DECIDED_BY_ID`, for the named narrators only: the dot in the
    ...    narrator's header and the rank it names on hover. قبيصة بن عقبة (5178, «صدوق ربما خالف») yellow, not orange;
    ...    الحارث الأعور (1227) red at rank 8, not black at 12; ابن سمعان (3662) still black, at rank 11 now; جويبر
    ...    (1190, «ضعيف جدا») still black at 10.
    [Template]    Header Dot Should Be
    5178    saduq    الخامسة
    1227    weak    الثامنة
    3662    rejected    الحادية عشرة
    1190    rejected    العاشرة

The Narrators The Taqrib Grades Are Not Shown Without A Grade
    [Documentation]    Men Ibn Hajar grades were once shown with «؟».
    ...    سالم بن عبد الله بن عمر (2249, «كان ثبتا عابدا فاضلا»): a wording not read; عباس العنبري (3133, «ثقة
    ...    حافظ»): his words were not in the narrator's record; عمر بن رؤبة (4683, «صدوق»): not linked to his entry; عم
    ...    النبي ﷺ العباس (3138): described, without the word «صحابي».
    [Template]    Header Dot Should Be
    2249    thiqa    الثالثة
    3133    thiqa    الثانية
    4683    saduq    الرابعة
    3138    companion    الأولى

A Man The Taqrib Has Without A Rank Is Not Said To Be Missing From It
    [Documentation]    عبد الله بن عكيم (3797) has an entry that gives him no rank («مخضرم، من الثانية»): the words on the
    ...    dot say so, and not «لم يذكره ابن حجر في التقريب».
    Show Fresh    /narrator/3797
    Wait For    narrator-panel
    VAR    ${dot: str}=    css:[data-robotframework-id="narrator-grade"] .gdot
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be    ${dot}    data-grade    none
    ${title: str}=    Get Element Attribute    ${dot}    title
    Should Contain    ${title}    ذكره ابن حجر في التقريب بلا مرتبة

His Page Says His Grade First, As His Card Does
    [Documentation]    ابن لهيعة's card says «ضعيف», and his page began with «صدوق» beside a red
    ...    dot.
    Show Fresh    /narrator/3868
    Wait For    narrator-grade
    Text Should Be    narrator-grade    ضعيف، المرتبة الخامسة في التقريب
    Page Should Contain Element    css:[data-robotframework-id="narrator-grade"] .gdot.weak
    Page Should Not Contain Element    css:header.who .chip .gdot

The Words Of Ibn Hajar Go On Under His Name At The Largest Size
    [Documentation]    At 1024x600 and 150% «ابن حجر:» broke in two beside the lines of his words.
    Show Fresh    /narrator/3868
    Wait For    narrator-panel
    Set Window Size    1024    600
    Interface At    150
    ${lines}=    Execute Javascript
    ...    const words = document.querySelector('[data-robotframework-id="narrator-rank-ibn-hajar"]');
    ...    const name = document.createRange();
    ...    name.selectNodeContents(words.previousSibling);
    ...    const lines = [...words.getClientRects()];
    ...    return { name: name.getClientRects().length, lines: lines.length,
    ...    under: lines.at(-1).right - name.getBoundingClientRect().right };
    Should Be Equal As Integers    ${lines}[name]    1
    Should Be True    ${lines}[lines] > 1    his words are on one line: nothing is seen of how they go on
    Should Be True    abs(${lines}[under]) < 2    his second line begins ${lines}[under] px from the first
    Screenshot In Theme    light    narrator-grade-small-light.png
    Screenshot In Theme    dark    narrator-grade-small-dark.png
    [Teardown]    Run Keywords    Interface At    100    AND    Set Window Size    1280    820


*** Keywords ***
Header Dot Should Be
    [Documentation]    The narrator's header shows his dot by Ibn Hajar's words with this grade, and its words on hover
    ...    name this Taqrib rank («المرتبة … في التقريب»).
    [Arguments]    ${id: str}    ${grade: str}    ${rank: str}
    Show Fresh    /narrator/${id}
    Wait For    narrator-panel
    VAR    ${dot: str}=    css:[data-robotframework-id="narrator-grade"] .gdot
    Wait Until Keyword Succeeds    10s    300 ms    Element Attribute Value Should Be    ${dot}    data-grade    ${grade}
    ${title: str}=    Get Element Attribute    ${dot}    title
    Should Contain    ${{ $title.replace(chr(0x200c), '') }}    المرتبة ${rank} في التقريب
