*** Settings ***
Documentation       UI: a long hadith is read in paragraphs, not as one block (البخاري 7: «the text of
...                 the hadeeth is just a big blob»): the edition has one break in its 7,000 letters. Each paragraph begins
...                 after a stop or a comma of the edition, a turn of the dialogue on a line of its own
...                 (app/ui/src/prose.ts). No word is added, lost or moved, and «انسخ» copies the source's text.
Resource            ../../resources/copy.resource
Resource            ../../resources/paragraphs.resource
Resource            ../../resources/search-ui.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/${LONG}
Suite Teardown      Close The App
Test Tags           ui    books


*** Variables ***
# البخاري 7, the letter to هرقل; البخاري 2435, whose text has a heading, its chain and a short matn
${LONG}             11
${SHORT}            3942
${READER: str}      .text.reading
# the letters of a paragraph, without its spaces and marks: about eight lines
${MOST: int}        600


*** Test Cases ***
A Long Hadith Is Shown In Paragraphs
    [Documentation]    More than the source marks, and none too long to be read as one.
    Show The Hadith    ${LONG}
    ${source}=    Paragraphs Of The Hadith    ${LONG}
    ${shown}=    Paragraphs Copied From    ${READER}
    Should Be True    len($shown) >= 15 > len($source)    ${{ len($shown) }} paragraphs, ${{ len($source) }} in the source
    ${longest: int}=    Evaluate    max(len(p) for p in $shown)
    Should Be True    ${longest} <= ${MOST}    a paragraph of ${longest} letters

The Words Shown Are The Source's, In Their Order
    [Documentation]    The letters of all the paragraphs, one after the other; and the source's own breaks are kept.
    Show The Hadith    ${LONG}
    ${source}=    Paragraphs Of The Hadith    ${LONG}
    ${shown}=    Paragraphs Copied From    ${READER}
    Should Be Equal    ${{ "".join($shown) }}    ${{ "".join($source) }}
    ${ends}=    Evaluate    [set(__import__("itertools").accumulate(len(p) for p in x)) for x in ($source, $shown)]
    Should Be True    $ends[0] <= $ends[1]    a break of the source is lost

A Question And Its Answer Have A Line Of Their Own
    [Documentation]    «قال: فهل يغدر؟ قلت: لا. …» stands on one line, with no other turn of the dialogue on it.
    Show The Hadith    ${LONG}
    ${shown}=    Paragraphs Copied From    ${READER}
    ${turn}=    Evaluate    [p for p in $shown if "فهليغدر" in p]
    Length Should Be    ${turn}    1
    Should Start With    ${turn}[0]    قالفهليغدرقلتلا
    Should Not Contain    ${turn}[0]    فهلقاتلتموه
    ${line}=    Line Of The Words    فهل يغدر
    Should Start With    ${line}    قال: فهل يغدر؟ قلت: لا.
    Should Not Contain    ${line}    تتهمونه
    Should Not Contain    ${line}    ولم تمكني

The Copy Of A Long Hadith Is The Source's Text
    [Documentation]    «انسخ» gives it as before: in the lines of the edition, not in the paragraphs shown.
    Show The Hadith    ${LONG}
    ${source}=    Paragraphs Of The Hadith    ${LONG}
    ${copied: str}=    Copied By    viewer-copy    text    نُسخ الحديث
    ${text}=    Evaluate    $copied.rsplit("\\n\\n(", 1)[0]
    ${lines}=    Evaluate    [x for x in ("".join(c for c in p if c.isalpha()) for p in $text.splitlines()) if x]
    Lists Should Be Equal    ${lines}    ${source}

A Short Hadith Is Not Divided
    Show The Hadith    ${SHORT}
    ${source}=    Paragraphs Of The Hadith    ${SHORT}
    ${shown}=    Paragraphs Copied From    ${READER}
    Lists Should Be Equal    ${shown}    ${source}

The Card Of A Long Hadith Is Laid Out Alike
    [Documentation]    Found by «فهل يغدر», in the card over the result: the same paragraphs, the words found marked.
    Show The Hadith    ${LONG}
    ${shown}=    Paragraphs Copied From    ${READER}
    Show Fresh    /search
    Choose The Search    exact    nearest    ${True}
    Enter    search-text    ونحن منه في مدة لا ندري ما هو فاعل فيها
    Press    search-run
    Wait Until Element Is Visible    css:[data-robotframework-id="search-hit"]    timeout=20s
    Mouse Over    css:[data-robotframework-id="search-text"]
    Mouse Over    css:[data-robotframework-id="search-hit"]
    Wait Until Element Is Visible    css:[data-robotframework-id="reference-card-text"] mark    timeout=10s
    ${card}=    Paragraphs Copied From    [data-robotframework-id="reference-card-text"] .text
    Lists Should Be Equal    ${card}    ${shown}
    Should Be True    len($card) >= 15    ${{ len($card) }} paragraphs in the card


*** Keywords ***
Show The Hadith
    [Documentation]    The hadith in the reader, its matn drawn.
    [Arguments]    ${id: int}
    Show Fresh    /node/${id}
    Wait Until Element Is Visible    css:${READER} .matn

Paragraphs Of The Hadith
    [Documentation]    The paragraphs its source marks: the letters of each.
    [Arguments]    ${id: int}
    ${node}=    Api Get    /v1/nodes/${id}
    ${paragraphs}=    Paragraphs Of The Source    ${node}[content]
    RETURN    ${paragraphs}

Line Of The Words
    [Documentation]    The whole line of the reader the words are drawn on, without vowel marks and joiners.
    [Arguments]    ${words: str}
    ${line: str}=    Execute Javascript
    ...    const root = document.querySelector("${READER}"); const letters = [];
    ...    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    ...    while (walker.nextNode()) [...walker.currentNode.data].forEach((c, i) => {
    ...    if (!/[\\p{M}\\u200c\\u200d]/u.test(c)) letters.push({ c, n: walker.currentNode, i }); });
    ...    const at = letters.map((l) => l.c).join("").indexOf(arguments[0]);
    ...    const top = (l) => { const r = document.createRange(); r.setStart(l.n, l.i); r.setEnd(l.n, l.i + 1);
    ...    return r.getBoundingClientRect(); };
    ...    const on = top(letters[at]);
    ...    return letters.slice(Math.max(0, at - 200), at + 300).filter((l) => { const r = top(l);
    ...    return r.width > 0 && Math.abs(r.top - on.top) < on.height / 2; }).map((l) => l.c).join("").trim();
    ...    ARGUMENTS    ${words}
    RETURN    ${line}
