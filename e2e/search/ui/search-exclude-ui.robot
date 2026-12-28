*** Settings ***
Documentation       UI: «لا يحتوي على» of بحث نصي: words that no result has, as one more condition of the search, and
...                 the tools of its form, which say what they do. The counts are the real data's by talib-cli: those
...                 with the words, less those with both.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/search.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /search
Suite Teardown      Close The App
Test Setup          Empty Search
Test Teardown       Execute Javascript    document.documentElement.dataset.theme = "light"
Test Tags           ui    search


*** Variables ***
&{ZAKAT}    mode=exact    combine=any    misspell=${False}    text=الزكاة


*** Test Cases ***
The Texts With A Word Are Left Out, In The Matching Chosen
    [Documentation]    «الصلاة» without «الزكاة»: as many as have the first less those that have both; by the root, the
    ...    words of both roots; the condition taken away, all of them again.
    ${all: int}=    Total Of    exact    الصلاة
    ${both: int}=    Total Of    exact    الصلاة    extra=${{ [$ZAKAT] }}
    Should Be True    0 < ${both} < ${all}
    Search For    الصلاة
    Total Should Become    ${all}
    Leave Out    الزكاة
    Total Should Become    ${{ $all - $both }}
    Text Should Contain    search-excluded    دون: الزكاة
    Element Should Contain    css:.summary    دون «الزكاة»
    Press    search-mode-root
    ${by_root: int}=    Total Of    root    الصلاة
    ${both_roots: int}=    Total Of    root    الصلاة    extra=${{ [{**$ZAKAT, "mode": "root"}] }}
    Should Be True    ${both_roots} > ${both}
    Total Should Become    ${{ $by_root - $both_roots }}
    Press    search-mode-exact
    Press    search-excluded-drop
    Total Should Become    ${all}
    Wait For Absent    search-excluded

A Phrase Is Left Out Whole, Or Any Of Its Words
    ${all: int}=    Total Of    exact    الجمعة
    ${phrase: int}=    Total Of    exact    الجمعة    extra=${{ [{**$ZAKAT, "combine": "phrase", "text": "يوم الجمعة"}] }}
    ${word: int}=    Total Of    exact    الجمعة    extra=${{ [{**$ZAKAT, "text": "يوم"}] }}
    Search For    الجمعة
    Leave Out    يوم الجمعة
    Total Should Become    ${{ $all - $phrase }}
    Press    search-excluded-drop
    Leave Out    يوم غسل
    ${any: int}=    Total Of    exact    الجمعة    extra=${{ [{**$ZAKAT, "text": "يوم غسل"}] }}
    Should Be True    ${any} > ${word}
    Press    search-excluded-any
    Total Should Become    ${{ $all - $any }}

No Other Word Is Left Out Unseen
    [Documentation]    With misspellings forgiven, «الايمان» finds «الإيمان» and «الأيمان»; «الإيمان» left out leaves
    ...    the texts of «الأيمان», the oaths.
    ${oaths: int}=    Total Of    exact    الأيمان    misspell=${False}
    ${both: int}=    Total Of    exact    الأيمان    misspell=${False}
    ...    extra=${{ [{**$ZAKAT, "text": "الإيمان"}] }}
    Search For    الايمان
    Leave Out    الإيمان
    Total Should Become    ${{ $oaths - $both }}

A Topic Without A Word
    [Documentation]    «تبليغ العلم» (12) with the topics under it, alone, less the texts that have «الله».
    VAR    ${topic: dict}=    ${{ {"id": 12} }}
    ${all: int}=    Total Of    exact    ${EMPTY}    subjects=${{ [$topic] }}
    ${with: int}=    Total Of    exact    الله    subjects=${{ [$topic] }}
    Leave Out    الله
    Enter    search-topic-find    تبليغ العلم
    Wait For    search-topic-option
    Press Keys    css:[data-robotframework-id="search-topic-find"]    ENTER
    Total Should Become    ${{ $all - $with }}

Words To Leave Out Are No Search By Themselves
    Leave Out    الزكاة
    Wait For    search-only-excluded
    Id Should Be Disabled    search-run
    Count Should Be    search-hit    0
    Page Should Not Contain Element    css:[data-robotframework-id="search-total"]
    Search For    الصلاة
    Wait For Absent    search-only-excluded
    Wait For    search-hit
    Count Should Be    search-excluded    1

They Are Kept With The Search
    [Documentation]    After a result opened and on another screen, in the name of the tab, and among the past searches.
    Search For    الصلاة
    Leave Out    الزكاة
    Wait For    search-hit
    ${total: str}=    Text Of    search-total
    Element Should Contain    css:[data-robotframework-id="tab-0-show"]    دون: الزكاة
    Press    search-hit
    Wait For    viewer-content
    Press    tab-0-show
    Wait For    search-hit
    Text Should Contain    search-excluded    الزكاة
    Press    search-clear
    Wait For Absent    search-excluded
    Text Should Contain    search-past-item    دون: الزكاة
    Press    search-past-item
    Wait For    search-hit
    Text Should Be    search-total    ${total}

The Tools Of The Form Say What They Do, And Are Clearly Seen
    [Documentation]    A word on what empties the search and on what opens the options; each, and the cross of a condition, with
    ...    a contrast of 4.5 for its words or sign and 3 for its edge in the three themes.
    Enter    search-text    الصلاة
    Text Should Be    search-clear    امسح
    Text Should Be    search-options-toggle    خيارات
    Search Also    الزكاة
    Leave Out    الزكاة
    FOR    ${theme}    IN    light    dark    calm    sepia
        Screenshot In Theme    ${theme}    search-exclude-${theme}.png
        FOR    ${tool}    IN    [data-robotframework-id="search-options-toggle"]    [data-robotframework-id="search-clear"]
        ...    [data-robotframework-id="search-criterion"] .x
        ...    [data-robotframework-id="search-excluded-drop"]
            Should Be Clearly Seen    ${tool}
        END
    END

The Tools Of The Form Are Reached By The Keyboard
    Enter    search-text    الصلاة
    Press Keys    css:[data-robotframework-id="search-text"]    TAB    TAB
    Focus Should Be On    search-clear
    Press Keys    None    TAB
    Focus Should Be On    search-options-toggle
    Press Keys    None    TAB
    Focus Should Be On    search-also
    Press Keys    None    الزكاة    ENTER
    Wait For    search-criterion
    Focus Should Be On    search-also
    Click Element    css:[data-robotframework-id="search-text"]
    Press Keys    None    TAB    TAB    TAB
    Focus Should Be On    search-options-toggle
    Press Keys    None    TAB
    ${title: str}=    Execute Javascript    return document.activeElement.title
    Should Be Equal    ${title}    احذف هذا الشرط
    Press Keys    None    ENTER
    Wait For Absent    search-criterion


*** Keywords ***
Empty Search
    [Documentation]    The search's tab shown alone, its form and hits cleared (they are kept from screen to screen), its
    ...    options those of a first start (another suite may have left its own).
    ${tabs}=    Count Of Tabs
    FOR    ${_}    IN RANGE    ${tabs - 1}
        Press    tab-1-close
    END
    Show Fresh    /search
    Wait For Absent    search-unavailable
    ${kept: int}=    Count Of    search-clear
    IF    ${kept}    Click Element    css:[data-robotframework-id="search-clear"]
    Open The Search Options
    Press    search-mode-exact
    Press    search-combine-nearest
    ${on: bool}=    Execute Javascript
    ...    return document.querySelector('[data-robotframework-id="search-misspell"]').checked
    IF    not ${on}    Press    search-misspell

Search For
    [Documentation]    The words typed and searched with «بحث».
    [Arguments]    ${text: str}
    Enter    search-text    ${text}
    Press    search-run

Leave Out
    [Documentation]    The words typed in the field of what the results do not have, and Enter.
    [Arguments]    ${text: str}
    Enter    search-exclude    ${text}
    Press Keys    css:[data-robotframework-id="search-exclude"]    ENTER
    Wait For    search-excluded

Total Should Become
    [Documentation]    The count of the results, once the search is made.
    [Arguments]    ${total: int}
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    search-total    ${total}

Focus Should Be On
    [Documentation]    The element with the id has the keyboard.
    [Arguments]    ${id: str}
    ${on: str}=    Execute Javascript    return document.activeElement.dataset.robotframeworkId ?? ""
    Should Be Equal    ${on}    ${id}

Should Be Clearly Seen
    [Documentation]    The contrast (WCAG) of the words or sign of the element with what is behind it, and of its edge.
    [Arguments]    ${css: str}
    ${seen: list}=    Execute Javascript
    ...    const e = document.querySelector('${css}');
    ...    const rgb = (c) => {
    ...    const x = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
    ...    x.fillStyle = c; x.fillRect(0, 0, 1, 1);
    ...    return [...x.getImageData(0, 0, 1, 1).data];
    ...    };
    ...    const ground = (n) => {
    ...    for (; n; n = n.parentElement) {
    ...    const c = rgb(getComputedStyle(n).backgroundColor);
    ...    if (c[3] === 255) return c;
    ...    }
    ...    return [255, 255, 255, 255];
    ...    };
    ...    const light = (c) => c.slice(0, 3).map((v) => v / 255)
    ...    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    ...    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
    ...    const contrast = (a, b) => {
    ...    const [x, y] = [light(a), light(b)].sort((p, q) => q - p);
    ...    return (x + 0.05) / (y + 0.05);
    ...    };
    ...    const s = getComputedStyle(e);
    ...    return [contrast(rgb(s.color), ground(e)), contrast(rgb(s.borderTopColor), ground(e.parentElement))];
    Should Be True    ${seen}[0] >= 4.5 and ${seen}[1] >= 3    ${css}: ${seen}
