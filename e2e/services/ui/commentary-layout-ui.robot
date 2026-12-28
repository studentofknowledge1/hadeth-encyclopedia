*** Settings ***
Documentation       UI: a commentary is read in the paragraphs of its source, not as one block («الشرح» of البخاري 2435):
...                 the source marks their ends (<نه/>), and each begins a line of its own, with a
...                 space before it. The words of the hadith it explains («قوله : ( … )») are bold, the halves of a line of
...                 poetry stand side by side, and the edition's notes stand after the text (app/ui/src/prose.ts).
...                 No word is added, lost or moved: what is copied is the source's text in the source's lines.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/paragraphs.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/${HADITH}
Suite Teardown      Close The App
Test Tags           ui    services


*** Variables ***
# البخاري 2435, and the text of فتح الباري on it as the book's own page
${HADITH}               3942
${FATH}                 348624
# the introduction of مسلم, whose commentary المفهم cites poetry; مسند أحمد 14351, a hadith with one note
${WITH_POETRY}          11563
${WITH_A_NOTE}          164636
${FIRST_COMMENTARY}     css:[data-robotframework-id="services-text"] .text
${READER}               css:.text.reading


*** Test Cases ***
A Commentary Is Shown In The Paragraphs Of Its Source
    [Documentation]    Every commentary of the hadith: the lines it is copied in are the source's paragraphs, all of them
    ...    and no other, in their order.
    ${texts}=    Show The Commentaries Of    ${HADITH}
    Length Should Be    ${texts}    2
    FOR    ${i}    ${text}    IN ENUMERATE    @{texts}
        ${source}=    Paragraphs Of The Source    ${text}[content]
        Should Be True    len($source) > 5    ${text}[book_title] has ${{ len($source) }} paragraphs
        ${shown}=    Paragraphs Copied From    [data-robotframework-id="services-text"] .text    ${i}
        Lists Should Be Equal    ${shown}    ${source}    ${text}[book_title]
    END

Each Paragraph Begins Its Own Line, With A Space Before It
    [Documentation]    «قوله : ( عن نافع )», «قوله : ( لا يحلبن )»… of فتح الباري each at the start of a line, lower than
    ...    the end of the paragraph before by more than a line.
    Show The Commentaries Of    ${HADITH}
    ${starts}=    Places Of The Explained Words
    Should Be True    len($starts) > 10    ${{ len($starts) }} paragraphs that explain words
    # one has its page's number before it («ص 107»), a pill with a margin
    ${off}=    Evaluate    [s for s in $starts if s["right"] > 8 or s["down"] < s["size"] * 1.15]
    Should Be Empty    ${off}

The Words A Commentary Explains Are Bold
    [Documentation]    «قوله : ( عن نافع )» is bold, what the commentator says of it is not.
    Show The Commentaries Of    ${HADITH}
    ${bold}=    Bold Words In    ${FIRST_COMMENTARY}
    Should Contain    ${bold}    قوله : ( عن نافع )
    Should Contain    ${bold}    قوله : ( لا يحلبن )
    ${said}=    Evaluate    [b for b in $bold if not b.startswith("قوله")]
    Should Be Empty    ${said}

The Heading Of A Chapter Is Not Spread Over Its Line
    [Documentation]    «8 - باب لا تحتلب ماشية أحد بغير إذنه», alone on its line, has the spaces of any words.
    Show The Commentaries Of    ${HADITH}
    ${width}=    Execute Javascript
    ...    const root = document.querySelector('[data-robotframework-id="services-text"] .text');
    ...    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT); walker.nextNode();
    ...    const r = document.createRange(); r.selectNodeContents(walker.currentNode);
    ...    return r.getBoundingClientRect().width / root.clientWidth;
    Should Be True    ${width} < 0.6    the heading takes ${width} of the line

The Book Itself And The Card On A Reference Are Laid Out Alike
    [Documentation]    فتح الباري opened as a book, and the passage in the card of its reference: the same paragraphs.
    ${texts}=    Show The Commentaries Of    ${HADITH}
    ${source}=    Paragraphs Of The Source    ${texts}[0][content]
    # from the panel's heading: the line of a text open stays at the top wherever the page is
    Execute Javascript    document.querySelector(".services h3").scrollIntoView({block: "center"});
    Sleep    500 ms    reason=a card closes on a scroll: it ends before the pointer comes
    Mouse Over    css:.services h3
    Reference Card Should Show    css:[data-robotframework-id="services-text-ref"]
    ...    ${texts}[0][book_title] ${texts}[0][part]/${texts}[0][page]
    ${shown}=    Paragraphs Copied From    [data-robotframework-id="reference-card-text"] .text
    Lists Should Be Equal    ${shown}    ${source}
    Show Fresh    /node/${FATH}
    Wait Until Element Is Visible    ${READER}
    ${shown}=    Paragraphs Copied From    .text.reading
    Lists Should Be Equal    ${shown}    ${source}

The Halves Of A Line Of Poetry Stand Side By Side
    [Documentation]    «ألم تر ما لاقيت والدهر أعصر» and «ومن يتمن العيش يرأى ويسمع» on one line, no other word on it.
    Show The Commentaries Of    ${WITH_POETRY}
    ${lines}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="services-text"] .bayt')].map((b) => {
    ...    const halves = [...b.children].map((x) => x.getBoundingClientRect());
    ...    return { text: b.textContent.replace(/[\\p{M}\\u200c]/gu, ""), n: halves.length,
    ...    level: halves.length === 2 && Math.abs(halves[0].top - halves[1].top) < 2, apart: halves.length === 2 && halves[1].right <= halves[0].left }; });
    ${line}=    Evaluate    [x for x in $lines if "ألم تر ما لاقيت" in x["text"]]
    Length Should Be    ${line}    1
    Should Contain    ${line}[0][text]    ومن يتمن العيش
    Should Be True    ${line}[0][level] and ${line}[0][apart]    ${line}

The Notes Of The Edition Stand After The Text
    [Documentation]    مسند أحمد 14351: «كذا في طبعة جمعية المكنز» is no words of the hadith: under it, with the number
    ...    its place in the text has.
    Show Fresh    /node/${WITH_A_NOTE}
    Wait For    text-note
    Count Should Be    text-note    1
    Element Text Should Be    css:.text.reading .note-at    1
    ${note: str}=    Text Of    text-note
    Should Start With    ${note}    1 كذا في طبعة
    ${below}=    Execute Javascript
    ...    const note = document.querySelector('[data-robotframework-id="text-note"]');
    ...    return note.getBoundingClientRect().top >= document.querySelector(".text.reading .matn").getBoundingClientRect().bottom;
    Should Be True    ${below}


*** Keywords ***
Show The Commentaries Of
    [Documentation]    The hadith with «الشرح» chosen, its own commentaries opened (an only one is open already): their
    ...    texts as the API gives them.
    [Arguments]    ${hadith: str}
    ${texts}=    Api Get    /v1/hadith/${hadith}/service-texts?types=6
    ${all}=    Api Get    /v1/hadith/${hadith}/commentaries
    Show Fresh    /node/${hadith}
    Press    services-sharh
    IF    len($all) > 1
        FOR    ${text}    IN    @{texts}
            VAR    ${line: str}=    //a[@data-robotframework-id="services-text-ref"][@data-node="${text}[id]"]
            Wait Until Element Is Visible    xpath:${line}    timeout=15s
            Click Element    xpath:${line}/following-sibling::button
        END
    END
    Wait Until Keyword Succeeds    15s    300 ms    Count Should Be    services-text    ${{ len($texts) }}
    RETURN    ${texts}

Places Of The Explained Words
    [Documentation]    For each «قوله» that begins a run of text in the first commentary: how far from the start of the
    ...    lines, and how far under the line drawn before it; the height of a line.
    ${starts}=    Execute Javascript
    ...    const root = document.querySelector('[data-robotframework-id="services-text"] .text');
    ...    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    ...    const plain = (t) => t.replace(/[\\p{M}\\u200c]/gu, "");
    ...    const right = root.getBoundingClientRect().right - parseFloat(getComputedStyle(root).paddingRight);
    ...    const out = []; let before = null;
    ...    while (walker.nextNode()) {
    ...    const n = walker.currentNode; if (!plain(n.data).trim() || n.parentElement.closest(".pg")) continue;
    ...    const r = document.createRange(); r.selectNodeContents(n);
    ...    const rects = r.getClientRects(); if (!rects.length) continue;
    ...    const mark = n.parentElement.previousElementSibling;
    ...    const first = mark?.matches(".pg") ? mark.getBoundingClientRect() : rects[0];
    ...    if (/^قوله\\s/.test(plain(n.data))) out.push({ right: right - first.right, down: rects[0].top - before.top, size: parseFloat(getComputedStyle(root).lineHeight) });
    ...    before = rects[rects.length - 1];
    ...    }
    ...    return out;
    RETURN    ${starts}

Bold Words In
    [Documentation]    The runs of bold words of the element, without vowel marks and joiners.
    [Arguments]    ${locator: str}
    ${el}=    Get WebElement    ${locator}
    ${bold}=    Execute Javascript
    ...    return [...arguments[0].querySelectorAll("*")]
    ...    .filter((x) => Number(getComputedStyle(x).fontWeight) >= 600 && Number(getComputedStyle(x.parentElement).fontWeight) < 600)
    ...    .map((x) => x.textContent.replace(/[\\p{M}\\u200c]/gu, "").trim());
    ...    ARGUMENTS    ${el}
    RETURN    ${bold}
