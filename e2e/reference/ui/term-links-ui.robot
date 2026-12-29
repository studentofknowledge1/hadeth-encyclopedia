*** Settings ***
Documentation       UI: a term of the science of hadith is explained where it is met: «يدلس» in the
...                 words of the Taqrib on a narrator's card and on his page, «منكر» in a ruling under a hadith. A click
...                 opens its entry in «المصطلحات» in a tab of its own, picked and in view in the tree. Of a man, «منكر
...                 الحديث» is no link. Resting on it shows what the books of the science say it is; of several
...                 definitions the person chooses one (TermCard.vue).
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/phone.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /reference/terms
Suite Teardown      Close The App
Test Tags           ui    reference


*** Variables ***
# الأعمش: «ثقة حافظ , عارف بالقراءات ورع لكنه يدلس», and a hadith of صحيح مسلم whose isnad has him
${AMASH: str}           2638
${WITH AMASH: str}      11583
# جامع الترمذي 2254: الترمذي «هذا حديث حسن غريب», أبو حاتم الرازي «هذا حديث منكر»
${MUNKAR: str}          100222
# سنن سعيد بن منصور 6: الدارقطني «... عن أبي الأحوص موقوفا أيضا ... عن عبد الله مرفوعا»
${MAWQUF: str}          113988
# عطاء بن السائب, in the chain of the same hadith: «صدوق اختلط»; of المختلط there is one definition
${CONFUSED: str}        4389
${CARD: str}            css:[data-robotframework-id="term-card"]


*** Test Cases ***
The Terms Are Under Their Name
    Wait For    reference-tab-terms
    Text Should Be    reference-tab-terms    المصطلحات

Every Term Linked Has Its Entry
    [Documentation]    The numbers are those of the data (terms.ts): each opens the entry of its name.
    [Template]    The Entry Should Open
    26    المدلس
    48    المختلط
    14    المنكر
    13    الشاذ
    71    المضطرب
    60    المعلل
    23    المرسل
    25    المنقطع
    24    المعضل
    58    الموضوع
    67    المقلوب
    61    المدرج
    9    الغريب
    3    المتواتر
    56    الموقوف
    54    المرفوع
    38    مجهول حال
    37    مجهول عين

A Term On A Narrator's Card Opens Its Entry
    Show The Card    ${AMASH}    ${WITH AMASH}
    Wait For    term-26
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-links-card-${theme}.png
    END
    Text Should Be    term-26    يدلس
    Click Element    css:[data-robotframework-id="narrator-card"] [data-robotframework-id="term-26"]
    The Entry Should Be Shown    26    المدلس
    Wait For Absent    narrator-card
    Capture Page Screenshot    term-links-entry.png

A Term On A Narrator's Page Opens Its Entry
    Show    /narrator/${AMASH}
    Wait For    term-26
    Capture Page Screenshot    term-links-page.png
    Press    term-26
    The Entry Should Be Shown    26    المدلس

A Term In A Ruling Opens Its Entry
    Show    /node/${MUNKAR}
    Wait For    soundness-ruling
    Wait For    term-14
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-links-ruling-${theme}.png
    END
    Text Should Be    term-14    منكر
    Text Should Be    term-9    غريب
    Press    term-14
    The Entry Should Be Shown    14    المنكر

A Term In A Ruling Has Its Definitions
    [Documentation]    «موقوفا» and «مرفوعا» in the words of الدارقطني: more than one book defines each, so the card
    ...    asks which; the one chosen is shown whole with its place, and the others are a click away.
    Show The Ruling Of    ${MAWQUF}
    Rest On The Term    56    موقوفا    الموقوف
    Text Should Be    term-card-ask    عرّفه أكثر من كتاب، فاختر:
    Count Should Be    term-card-choice    3
    Each Choice Should Be On One Line
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-card-choices-${theme}.png
    END
    Click Element    ${CARD} [data-node="746343"]
    Definition Should Contain    الموقوف وهو ما يروى عن الصحابة رضي الله عنهم من أقوالهم أو أفعالهم ونحوها
    Text Should Be    term-card-ref    مقدمة ابن الصلاح 1/46
    Card Should Not Cover    56
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-card-definition-${theme}.png
    END
    Press    term-card-back
    Count Should Be    term-card-choice    3
    [Teardown]    Light Theme And Latin Digits

Another Term Of The Same Words Has Its Own
    [Documentation]    «مرفوعا» in the same ruling: its card takes the place of that of «موقوفا».
    Show The Ruling Of    ${MAWQUF}
    Rest On The Term    56    موقوفا    الموقوف
    Rest On The Term    54    مرفوعا    المرفوع
    Click Element    ${CARD} [data-node="746645"]
    Definition Should Contain    وهو ما تنتهي إليه غاية الإسناد – هو المرفوع

A Definition Opens In Its Book
    [Documentation]    The place under the term's name opens the book there in a new tab, the definition marked.
    Show The Ruling Of    ${MAWQUF}
    Rest On The Term    56    موقوفا    الموقوف
    Click Element    ${CARD} [data-node="746645"]
    Press    term-card-ref
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/746645/56
    Wait For Absent    term-card
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-passage"]    timeout=10s
    ${passage: str}=    Get Text    css:[data-robotframework-id="viewer-passage"]
    Should Start With    ${{ __import__("re").sub("[\u064b-\u065f\u0670\u200c]", "", $passage) }}    الموقوف
    Wait Until Keyword Succeeds    10s    300 ms    Passage Should Be In View

The Definitions Are Read By The Keyboard
    [Documentation]    The term has the keyboard: its card opens; the arrow down goes into it and over the choices, Enter
    ...    shows one, Escape closes and the term has the keyboard again.
    Show The Ruling Of    ${MAWQUF}
    Mouse Over    css:[data-robotframework-id="top-search"]
    Press Keys    None    TAB
    Execute Javascript    document.querySelector('[data-robotframework-id="term-56"]').focus();
    Wait For    term-card-choice
    Press Keys    None    ARROW_DOWN
    Press Keys    None    ARROW_DOWN
    Focus Should Be On    746645
    Press Keys    None    RETURN
    Definition Should Contain    الموقوف ، وهو ما انتهى إلى الصحابي
    Focus Should Be On    term-card-back
    Press Keys    None    ESCAPE
    Wait For Absent    term-card
    Focus Should Be On    term-56

A Term With One Definition Shows It At Once, In The Narrator's Card Too
    [Documentation]    «اختلط» in the grade on the card of a narrator: the definition comes over that card, which stays
    ...    while the pointer is in the definition's.
    Show The Card    ${CONFUSED}    ${MAWQUF}
    Mouse Over    css:[data-robotframework-id="narrator-card-name"]
    Rest On The Term    48    اختلط    المختلط
    Definition Should Contain    فهذا هو المختلط
    Count Should Be    term-card-choice    0
    Count Should Be    term-card-back    0
    Mouse Over    css:[data-robotframework-id="term-card-text"]
    Sleep    0.6 s    the time a card left by the pointer closes in, and more
    Element Should Be Visible    css:[data-robotframework-id="narrator-card"]
    FOR    ${theme}    IN    light    dark
        Screenshot In Theme    ${theme}    term-card-in-narrator-card-${theme}.png
    END
    Mouse Over    css:[data-robotframework-id="top-search"]
    Wait For Absent    term-card
    Wait For Absent    narrator-card
    [Teardown]    Light Theme And Latin Digits

The Card Fits A Phone
    [Documentation]    At 360 px: the choices and a definition whole in the window, beside the term and not over it.
    Open The App On A Phone    ${360}    ${728}    /node/${MAWQUF}
    Show The Ruling Of    ${MAWQUF}
    Rest On The Term    56    موقوفا    الموقوف
    Card Should Not Cover    56
    Each Choice Should Be On One Line
    Capture Page Screenshot    term-card-phone-choices.png
    Click Element    ${CARD} [data-node="746343"]
    Definition Should Contain    الموقوف
    Card Should Not Cover    56
    Capture Page Screenshot    term-card-phone.png
    [Teardown]    Put The Phone Away

Every Definition Named Is In Its Text
    [Documentation]    The texts named in terms.ts are those of the data: each holds a marked definition of its term.
    ${terms}=    Terms Of The App
    FOR    ${term}    IN    @{terms}
        FOR    ${node}    IN    @{term}[defs]
            ${text}=    Api Get    /v1/nodes/${node}
            Should Match Regexp    ${text}[content]    <شرح_مصطلح ربط="[^"]*\\b${term}[node]\\b
            ...    ${term}[name] is not defined in ${node}
        END
    END

An Entry Has The Texts That Define Its Term
    [Documentation]    «المرسل»: the data lists مقدمة ابن الصلاح alone for it; نخبة الفكر and فتح المغيث define it too.
    Show Fresh    /reference/terms/23
    The Entry Should Be Shown    23    المرسل
    ${texts: list}=    Api Get    /v1/topics/23/hits
    Lists Should Be Equal    ${texts}    ${{ [746347, 746610, 832698, 832738] }}
    Number Should Be    nodes-total    4
    Page Should Contain    نخبة الفكر
    Page Should Contain    فتح المغيث
    Capture Page Screenshot    term-links-entry-texts.png


*** Keywords ***
Show The Ruling Of
    [Documentation]    «الحكم على الحديث» open beside the hadith, the pointer away from its terms.
    [Arguments]    ${hadith: str}
    Show Fresh    /node/${hadith}
    Mouse Over    css:[data-robotframework-id="top-search"]
    Press    services-grade
    Wait For    judgment-critic

Rest On The Term
    [Documentation]    The pointer on the first link of a term, with its words (when given): its card, by its name, read.
    [Arguments]    ${node: str}    ${words: str}    ${name: str}
    Bring To Rest    css:[data-robotframework-id="term-${node}"]
    IF    $words    Text Should Be    term-${node}    ${words}
    Mouse Over    css:[data-robotframework-id="term-${node}"]
    Wait Until Element Is Visible    ${CARD}\[data-term="${node}"]    timeout=10s
    Text Should Be    term-card-name    ${name}
    Wait Until Page Contains Element    ${CARD} .body    timeout=10s

Terms Of The App
    [Documentation]    The terms of terms.ts: each one's entry, its name and the texts that define it.
    ${source: str}=    Get File    ${CURDIR}/../../../app/ui/src/terms.ts
    ${terms: list}=    Evaluate
    ...    [{"node": n, "name": a, "defs": d.split(", ")} for n, a, d in re.findall(r'node: (\\d+), name: "([^"]+)", defs: \\[([^\\]]+)\\]', $source)]
    ...    modules=re
    Should Not Be Empty    ${terms}
    RETURN    ${terms}

Definition Should Contain
    [Documentation]    The definition shown has the words, its vowel marks and lines left out.
    [Arguments]    ${words: str}
    Wait For    term-card-text
    ${text: str}=    Text Of    term-card-text
    Should Contain
    ...    ${{ " ".join(__import__("re").sub("[\u064b-\u065f\u0670\u200c\u200e\u200f]", "", $text).split()) }}    ${words}

Each Choice Should Be On One Line
    [Documentation]    The first words of each definition take one line.
    ${lines: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('.tcard .words')].map((w) => Math.round(w.getBoundingClientRect().height / parseFloat(getComputedStyle(w).lineHeight)));
    Should Be Equal    ${lines}    ${{ [1] * len($lines) }}

Card Should Not Cover
    [Documentation]    The card is whole in the window and beside the term.
    [Arguments]    ${node: str}
    ${fits: bool}=    Execute Javascript
    ...    const c = document.querySelector('.tcard').getBoundingClientRect();
    ...    const t = document.querySelector('[data-robotframework-id="term-${node}"]').getBoundingClientRect();
    ...    return c.left >= 0 && c.top >= 0 && c.right <= innerWidth && c.bottom <= innerHeight && (c.top >= t.bottom || c.bottom <= t.top);
    Should Be True    ${fits}    the card is out of the window, or over its term

Focus Should Be On
    [Documentation]    The keyboard is on the element with the id, or the choice of the text.
    [Arguments]    ${id: str}
    ${on: list}=    Execute Javascript
    ...    const a = document.activeElement; return [a.dataset.robotframeworkId, a.dataset.node];
    Should Contain    ${on}    ${id}

The Entry Should Open
    [Documentation]    The address of a term shows its entry.
    [Arguments]    ${node: int}    ${name: str}
    Show Fresh    /reference/terms/${node}
    The Entry Should Be Shown    ${node}    ${name}

The Entry Should Be Shown
    [Documentation]    The term is the one chosen in the tree, in view, and what the books say of it stands beside it.
    [Arguments]    ${node: int}    ${name: str}
    Wait Until Keyword Succeeds    15s    300 ms    The Chosen Term Should Be    ${name}
    Location Should Contain    \#/reference/terms/${node}
    Wait For    nodes-total

The Chosen Term Should Be
    [Documentation]    The name of the row chosen in the tree, whole in the tree's view.
    [Arguments]    ${name: str}
    ${chosen}=    Execute Javascript
    ...    const tree = document.querySelector('[data-robotframework-id="reference-tree"]')?.getBoundingClientRect();
    ...    const row = document.querySelector('[data-robotframework-id="reference-tree"] .chosen .tree-label');
    ...    if (!tree || !row) return null;
    ...    const r = row.getBoundingClientRect();
    ...    return r.top >= tree.top - 1 && r.bottom <= tree.bottom + 1 ? row.textContent.trim() : "not in view";
    Should Contain    ${chosen}    ${name}
