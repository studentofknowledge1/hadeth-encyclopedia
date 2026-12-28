*** Settings ***
Documentation       UI: the books' own numbers, stored in the Latin 0123, are drawn in the digits the app's numbers are
...                 drawn in: under the Arabic ٠١٢٣, the default, Fath al-Bari's first heading
...                 under Bukhari's first text reads «( ١ ) كِتَاب» and a search's snippet its numbers in ٠١٢٣; a copy
...                 of either gives the text as stored, its digits Latin (app/ui/src/text.ts). The tooltip of a row of
...                 the reader's contents (its whole heading, an attribute and not drawn text) says the heading in the
...                 same digits (app/ui/src/screens/TreeLevel.vue). The suites' Latin hook is taken away here, and put
...                 back at the end.
Resource            ../../resources/ui.resource
Suite Setup         Open The App With Arabic Digits
Suite Teardown      Run Keywords    Use Latin Digits    AND    Close The App
Test Tags           ui    hadith


*** Test Cases ***
Fath Al-Bari's First Heading Is Drawn In Arabic Digits And Copied As Stored
    Show Fresh    /node/5
    Press    services-sharh
    Wait For    services-commentary
    Press    services-commentary
    Wait Until Keyword Succeeds    15s    300 ms    Services Should Show    ( ١ ) كِتَاب بدْءِ الْوحْيِ
    ${copied: str}=    Copy Of The Words In Services    ( ١ ) كِتَاب
    Should Be Equal    ${copied}    ( 1 ) كِتَاب
    # the copy drew nothing in other digits: the text reads as before
    Services Should Show    ( ١ ) كِتَاب بدْءِ الْوحْيِ
    Services Should Not Show    ( 1 ) كِتَاب

A Search's Snippet Is Drawn In Arabic Digits And Copied As Stored
    # a chapter of صحيح ابن خزيمة, whose title has the book's own number: «( 217 ) باب ذكر الخبر المفسر للدليل»
    Show Fresh    /search
    Enter    top-search    باب ذكر الخبر المفسر للدليل
    Press Keys    css:[data-robotframework-id="top-search"]    RETURN
    Wait Until Keyword Succeeds    15s    300 ms    A Snippet Has Arabic Digits
    ${latin: int}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"] .snippet')]
    ...    .filter((s) => /[0-9]/.test(s.textContent)).length
    Should Be Equal As Integers    ${latin}    0    a snippet drawn with Latin digits
    ${copy: dict}=    Copy Of The First Snippet With Digits
    Should Match Regexp    ${copy}[copied]    [0-9]
    Should Not Match Regexp    ${copy}[copied]    [٠-٩]
    Should Be Equal    ${copy}[copied]    ${{ $copy['drawn'].translate(str.maketrans("٠١٢٣٤٥٦٧٨٩", "0123456789")) }}

A Row's Tooltip In The Reader's Contents Says Its Number In Arabic Digits
    # the Siyar's entry of Abu Salama (node 721858) heads its row in the contents with the book's number «8 - »: the
    # row is drawn, and its tooltip says it, as «٨ - »
    Show Fresh    /node/721858
    Wait Until Keyword Succeeds    15s    300 ms    Contents Row Is Drawn In Arabic Digits    721858
    ${row: dict}=    Contents Row    721858
    Should Be Equal    ${row}[title]    ${row}[drawn]
    Should Match Regexp    ${row}[title]    ^٨ - أَبُو سَلَمَةَ
    Should Not Match Regexp    ${row}[title]    [0-9]


*** Keywords ***
Open The App With Arabic Digits
    [Documentation]    The app as a reader starts it: without the suites' Latin hook.
    Open The App On    /books
    Execute Javascript    localStorage.removeItem("talib.test.digits"); location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Arabic Digits

Page Is Reloaded With Arabic Digits
    [Documentation]    The page after the reload: its root is drawn and the Latin hook is gone.
    ${ready: bool}=    Execute Javascript
    ...    return document.readyState === "complete" && localStorage.getItem("talib.test.digits") === null
    ...    && document.querySelector('[data-robotframework-id="app-shell-root"]') !== null
    Should Be True    ${ready}

Services Should Show
    [Documentation]    The services' panel shows the words (compared as stored: see Text Of).
    [Arguments]    ${words: str}
    ${text: str}=    Text Of    services-content
    Should Contain    ${text}    ${words}

Services Should Not Show
    [Documentation]    The services' panel does not show the words.
    [Arguments]    ${words: str}
    ${text: str}=    Text Of    services-content
    Should Not Contain    ${text}    ${words}

Copy Of The Words In Services
    [Documentation]    Select the given words (as stored, found in the drawn text without its joiners, across the
    ...    elements they are drawn in) in the services' panel, as a mouse would, and copy them: what the app puts on
    ...    the clipboard.
    [Arguments]    ${words: str}
    ${copied: str}=    Execute Javascript
    ...    const words = arguments[0];
    ...    const root = document.querySelector('[data-robotframework-id="services-content"]');
    ...    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    ...    let text = ""; const at = [];
    ...    while (walker.nextNode()) {
    ...    const n = walker.currentNode;
    ...    for (let i = 0; i < n.data.length; i++) if (n.data[i] !== "\u200c") { text += n.data[i]; at.push([n, i]); }
    ...    }
    ...    const from = text.indexOf(words);
    ...    if (from < 0) return "not found";
    ...    const [first, i] = at[from];
    ...    const [last, j] = at[from + words.length - 1];
    ...    getSelection().setBaseAndExtent(first, i, last, j + 1);
    ...    const e = new ClipboardEvent("copy", { clipboardData: new DataTransfer(), bubbles: true, cancelable: true });
    ...    document.dispatchEvent(e);
    ...    getSelection().removeAllRanges();
    ...    return e.clipboardData.getData("text/plain");
    ...    ARGUMENTS    ${words}
    RETURN    ${copied}

A Snippet Has Arabic Digits
    [Documentation]    A snippet of the first page of hits has a number drawn in the Arabic digits.
    ${n: int}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="search-hit"] .snippet')]
    ...    .filter((s) => /[٠-٩]/.test(s.textContent)).length
    Should Be True    ${n} > 0    no snippet with a number on the first page

Copy Of The First Snippet With Digits
    [Documentation]    Select the first snippet that has a number whole and copy it: the text drawn (without the
    ...    joiners) and the text the app puts on the clipboard.
    ${copy: dict}=    Execute Javascript
    ...    const s = [...document.querySelectorAll('[data-robotframework-id="search-hit"] .snippet')]
    ...    .find((e) => /[٠-٩]/.test(e.textContent));
    ...    const range = document.createRange();
    ...    range.selectNodeContents(s);
    ...    getSelection().removeAllRanges();
    ...    getSelection().addRange(range);
    ...    const drawn = getSelection().toString().replace(/\\u200c/g, "");
    ...    const e = new ClipboardEvent("copy", { clipboardData: new DataTransfer(), bubbles: true, cancelable: true });
    ...    document.dispatchEvent(e);
    ...    getSelection().removeAllRanges();
    ...    return { drawn, copied: e.clipboardData.getData("text/plain") || drawn };
    RETURN    ${copy}

Contents Row
    [Documentation]    The row of the node in the reader's contents: its drawn label (without the joiners) and its
    ...    tooltip.
    [Arguments]    ${id: str}
    ${row: dict}=    Execute Javascript
    ...    const label = document.querySelector('[data-robotframework-id="viewer-tree-item"][data-id="' + arguments[0] + '"]');
    ...    if (!label) return { drawn: null, title: null };
    ...    return { drawn: label.textContent.replace(/\\u200c/g, "").trim(), title: label.getAttribute("title") };
    ...    ARGUMENTS    ${id}
    RETURN    ${row}

Contents Row Is Drawn In Arabic Digits
    [Documentation]    The node's row is in the contents, its label drawn with a number in the Arabic digits.
    [Arguments]    ${id: str}
    ${row: dict}=    Contents Row    ${id}
    Should Not Be Equal    ${row}[drawn]    ${None}    no row of node ${id} in the contents
    Should Match Regexp    ${row}[drawn]    [٠-٩]
