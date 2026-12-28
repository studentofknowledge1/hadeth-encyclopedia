*** Settings ***
Documentation       UI: a common word is no narrator (صحيح مسلم 35: «الإيمان بضع وسبعون شعبة» had شعبة
...                 بن الحجاج on the word «شعبة», a branch). The data links 112 such words to men; the texts and the lists
...                 of the men's places are given without them (crates/talib-core/src/not_names.rs).
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/${FAITH}
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# مسلم 35, «بضع وسبعون شعبة»; مسلم 1813, where Jabir says «منعني أبي»; البخاري 10, whose chain has شعبة
${FAITH}            11703
${FATHER}           17156
${CHAIN}            20
${SHUBA}            2779
${INDEX_OF_MEN}     4
${READER: str}      .text.reading


*** Test Cases ***
A Branch Of Faith Is No Narrator
    [Documentation]    No link and no dot, and no card when the pointer rests on it.
    Show The Text    ${FAITH}
    Count Should Be    text-narrator-${SHUBA}    0
    ${word}=    Word Of The Text    شعبة    0
    Mouse Over    ${word}
    Sleep    1s    the card would open by now
    Count Should Be    narrator-card    0

The Word Keeps Its Meaning
    [Documentation]    «شعبة» stands twice in the hadith: both open the same entry of the rare words.
    Show The Text    ${FAITH}
    FOR    ${nth}    IN    0    1
        ${word}=    Word Of The Text    شعبة    ${nth}
        Should Be Equal    ${word.get_attribute("class")}    term
        Click Element    ${word}
        Wait Until Element Is Visible    css:[data-robotframework-id="term-ref"]    timeout=10s
        Press Keys    None    ESCAPE
        Wait Until Element Is Not Visible    css:[data-robotframework-id="term-ref"]
    END

My Father Is Not Ubayy
    [Documentation]    «منعني أبي» was a man of the index of men. The man named after him, his father عبد الله, still is.
    Show The Text    ${FATHER}
    ${word}=    Word Of The Text    منعني أبي    0
    Should Not Be Equal    ${word.get_attribute("class")}    term
    ${man}=    Word Of The Text    قتل عبد الله    0
    Should Be Equal    ${man.get_attribute("class")}    term

The True Shuba Keeps His Link And His Card
    Show The Text    ${CHAIN}
    VAR    ${name: str}=    css:${READER} [data-robotframework-id="text-narrator-${SHUBA}"]
    Wait Until Element Is Visible    ${name}
    Mouse Over    ${name}
    Wait Until Element Is Visible    css:[data-robotframework-id="narrator-card"][data-narrator="${SHUBA}"]    timeout=10s

The Lists Of Shuba And The Index Of Men Leave The Words Out
    [Documentation]    His mentions no longer hold مسلم 35, and «الشقيص» (the share in a slave), whose only place was
    ...    such a word, and «قهرمان», a steward, are no entries of the index.
    ${mentions}=    Api Get    /v1/narrators/${SHUBA}/mentions
    ${nodes}=    Evaluate    [m["node_id"] for m in $mentions["mentioned"] + $mentions["others"]]
    Should Not Contain    ${nodes}    ${{ int($FAITH) }}
    ${men}=    Api Get    /v1/indexes/${INDEX_OF_MEN}/items
    ${titles}=    Evaluate    [m["title"] for m in $men]
    Should Contain    ${titles}    شعبة
    Should Not Contain    ${titles}    الشقيص
    Should Not Contain    ${titles}    قهرمان


*** Keywords ***
Show The Text
    [Documentation]    A hadith in the reader, its matn drawn.
    [Arguments]    ${id: int}
    Show Fresh    /node/${id}
    Wait Until Element Is Visible    css:${READER} .matn

Word Of The Text
    [Documentation]    The element that holds the last letter of the words, at their nth place in the text; the vowel
    ...    marks and the joiners are passed over.
    [Arguments]    ${words: str}    ${nth: int}
    ${element}=    Execute Javascript
    ...    const root = document.querySelector("${READER}"); const letters = [];
    ...    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    ...    while (walker.nextNode()) for (const c of walker.currentNode.data)
    ...    if (!/[\\p{M}\\u200c\\u200d]/u.test(c)) letters.push([c, walker.currentNode.parentElement]);
    ...    const text = letters.map((l) => l[0]).join(""); let at = -1;
    ...    for (let i = 0; i <= Number(arguments[1]); i += 1) at = text.indexOf(arguments[0], at + 1);
    ...    return at < 0 ? null : letters[at + arguments[0].trimEnd().length - 1][1];
    ...    ARGUMENTS    ${words}    ${nth}
    Should Not Be Equal    ${element}    ${None}    «${words}» is not in the text
    RETURN    ${element}
