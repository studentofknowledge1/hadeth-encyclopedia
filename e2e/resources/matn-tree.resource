*** Settings ***
Documentation       Keywords of the tree of the texts (التخريج): what it draws, read from the window and from talib-cli.
Resource            ui.resource


*** Variables ***
# of the takhreej of Sahih al-Bukhari 1 (node 5)
${MADAR: str}            6932
${HUMAYDI: str}          183428
${SHORT: str}            25323
${THIRD: str}            137133
${WITHOUT CHAIN: str}    6920


*** Keywords ***
Hadiths Drawn
    [Documentation]    The hadiths whose text the tree holds, in its order.
    ${ids: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="takhreej-text"]')]
    ...    .map((r) => Number(r.dataset.hadith))
    RETURN    ${ids}

Hadiths Listed
    [Documentation]    The hadiths of the page of «التخريج» shown under a hadith.
    ${ids: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-link"]')]
    ...    .map((a) => Number(a.hash.split("/")[2]))
    RETURN    ${ids}

Hadiths Drawn Should Be
    [Documentation]    The tree holds the text of each of these hadiths, once.
    [Arguments]    ${expected: set}
    ${drawn: list}=    Hadiths Drawn
    Should Be Equal    ${{ sorted($drawn) }}    ${{ sorted($expected) }}

The Tree Should Hold The Narrations Of
    [Documentation]    The narrations, their number and the lines of the tree are talib-cli's for the hadith.
    [Arguments]    ${hadith: str}
    ${all: list}=    Api Get    /v1/hadith/${hadith}/takhreej
    ${tree: dict}=    Api Get    /v1/hadith/${hadith}/chain-tree?scope=takhreej
    Show Fresh    /takhreej/${hadith}
    ${ids: set}=    Evaluate    {n["id"] for n in $all}
    Wait Until Keyword Succeeds    20s    300 ms    Hadiths Drawn Should Be    ${ids}
    Number Should Be    takhreej-count    ${{ len($ids) }}
    ${ends: int}=    Evaluate    sum(len(n["ends"]) for n in $tree["nodes"])
    ${without: int}=    Evaluate    len($ids - {h for n in $tree["nodes"] for h in n["ends"]})
    ${lines: int}=    Get Element Count    css:.mtree .mrow
    Should Be Equal As Integers    ${lines}    ${{ $ends + $without }}

Matn Shown
    [Documentation]    The matn the tree draws of the hadith, as stored, without vowel marks.
    [Arguments]    ${hadith: str}
    ${text: str}=    Get Text    css:.mrow[data-hadith="${hadith}"] [data-robotframework-id="takhreej-matn"]
    RETURN    ${{ " ".join(__import__("re").sub("[\u064b-\u0652\u200c\u200e\u200f]", "", $text).split()) }}

Matn Of The Data
    [Documentation]    The words the data tags as the matn of the hadith, without vowel marks.
    [Arguments]    ${hadith: str}
    ${node: dict}=    Api Get    /v1/nodes/${hadith}
    ${text: str}=    Evaluate
    ...    __import__("re").sub("<[^>]+>", "", __import__("re").search("(?s)<متن[ >].*</متن>", $node["content"])[0])
    RETURN    ${{ " ".join(__import__("re").sub("[\u064b-\u0652\u200c\u200e\u200f]", "", $text).split()) }}

Underlined In
    [Documentation]    The runs of words underlined in the text of the hadith, without vowel marks.
    [Arguments]    ${hadith: str}
    ${runs: list}=    Execute Javascript
    ...    const differs = '.mrow[data-hadith="${hadith}"] [data-robotframework-id="takhreej-differs"]';
    ...    return [...document.querySelectorAll(differs)]
    ...    .map((d) => d.textContent)
    RETURN    ${{ [" ".join(__import__("re").sub("[\u064b-\u0652\u200c\u200e\u200f]", "", r).split()) for r in $runs] }}

The Texts Are Compared With
    [Documentation]    The bar over the texts names the hadith as the one they are compared with.
    [Arguments]    ${hadith: str}
    Element Attribute Value Should Be    css:[data-robotframework-id="takhreej-base"]    data-hadith    ${hadith}

Open From The Tree
    [Documentation]    The hadith of a line of the tree (its key) opened by a click on its reference, in a tab of its
    ...    own; the tab of the tree is kept for Go Back To The Tree.
    [Arguments]    ${key: str}
    ${tab: int}=    Execute Javascript
    ...    const tabs = [...document.querySelectorAll('.tabbar [role="tab"]')];
    ...    const tree = tabs.findIndex((t) => t.ariaSelected === "true");
    ...    const row = document.querySelector('.mrow[data-key="${key}"]');
    ...    row.querySelector('[data-robotframework-id="takhreej-member"]').click();
    ...    return tree
    VAR    ${TREE TAB: int}=    ${tab}    scope=TEST    # robocop: off=VAR06
    Wait For    viewer-screen

Go Back To The Tree
    [Documentation]    The tab of the tree again, from that of the hadith opened from it.
    Execute Javascript    document.querySelectorAll('.tabbar [role="tab"]')[${TREE TAB}].click()
    Wait For    takhreej-tree
    Wait For    takhreej-matn

Scroll The Tree To The Text
    [Documentation]    The line of the tree with this number at the top of the view, and what is near it drawn.
    [Arguments]    ${line: int}
    Execute Javascript    document.querySelectorAll(".mtree .mrow")[${line}].scrollIntoView()
    Sleep    700ms    the texts near it are drawn, and its place is kept    # robocop: off=KW01

Text At The Top
    [Documentation]    The first line of the tree under its bar (or under the top of the screen, where the bar went up
    ...    with the texts): its key, its hadith and where it is.
    ${top: dict}=    Execute Javascript
    ...    const s = document.querySelector('[data-robotframework-id="takhreej-screen"]');
    ...    const at = (e) => e.getBoundingClientRect();
    ...    const under = Math.max(at(s).top, at(s.querySelector(".tools")).bottom);
    ...    const row = [...s.querySelectorAll(".mrow")].find((r) => r.getBoundingClientRect().bottom > under + 40);
    ...    return { key: row.dataset.key, hadith: row.dataset.hadith,
    ...    top: Math.round(row.getBoundingClientRect().top - under) }
    RETURN    ${top}

The Text At The Top Should Be
    [Documentation]    The same line is at the top of the view, at the same height.
    [Arguments]    ${before: dict}
    ${now: dict}=    Text At The Top
    Should Be Equal    ${now}[key]    ${before}[key]
    Should Be True    abs($now["top"] - $before["top"]) <= 3    ${before} was at the top, now ${now}

Focus Should Be On Text
    [Documentation]    The keyboard is on the reference of the text of this hadith.
    [Arguments]    ${hadith: str}
    ${at: str}=    Execute Javascript
    ...    return document.activeElement.closest(".mrow")?.dataset.hadith
    ...    ?? document.activeElement.outerHTML
    Should Be Equal As Strings    ${at}    ${hadith}
