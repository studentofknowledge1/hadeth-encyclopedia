*** Settings ***
Documentation       UI: «انسخ», one button for the three copies of a hadith: the hadith whole,
...                 its matn alone, its takhreej: each narration a line, with the author, his book, the part, the page and
...                 the number. It is in the reader's header, over «التخريج» of the services and on the tree of the texts.
...                 No text has the numbers of the editions, which the screen hides. The
...                 clipboard's writer is recorded, not called: the desktop's clipboard is the user's.
Resource            ../../resources/copy.resource
Suite Setup         Open The App On    /books
Suite Teardown      Close The App
Test Tags           ui    hadith    copy


*** Variables ***
# صحيح البخاري 3401; شرح معاني الآثار 684, «مثله», whose matn the data does not tag; a heading of صحيح البخاري
${TAGGED}           /node/5412
${UNTAGGED}         /node/282389
${HEADING}          /node/3
${TOLD}             /node/15752
${WHY}              لم يُميَّز المتن في هذا النص: انسخ النص كاملًا


*** Test Cases ***
The Matn Is Copied With Its Reference
    Show    ${TAGGED}
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    Should Not Contain    ${matn}    حدثنا علي
    Should Match Regexp    ${matn}    ^\\w[^<>]+\\n\\n\\(صحيح البخاري، حديث 3401، جزء \\d+ صفحة \\d+\\)$

The Matn Begins With Who Tells It
    [Documentation]    «المتن وحده» did not say who said it: from the Companion on, in the words of
    ...    the text. Sahih Muslim 1437; Sahih al-Bukhari 772, whose narrator says he heard him.
    Show    ${TOLD}
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    Should Start With    ${matn}    عن أبي سعيد الخدري
    Should Contain    ${matn}    قال رسول الله صلى الله عليه وسلم
    Should Contain    ${matn}    أعظم الأمانة عند الله يوم القيامة
    Show    /node/1281
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    Should Start With    ${matn}    عن أبي هريرة رضي الله عنه قال

A Saying Of A Companion Is Not Given Another Teller
    [Documentation]    Muwatta Malik 316, Ibn Umar's own words: the matn alone, as the data marks it, and no word of the
    ...    Prophet's name.
    Show    /node/20870
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    Should Start With    ${matn}    إذا شك أحدكم في صلاته
    Should Not Contain    ${matn}    رسول الله

The Takhreej Sets Apart The Places With Other Words
    [Documentation]    Sahih Ibn Hibban 194, «لا إيمان لمن لا أمانة له»: سنن أبي داود 1585 has only
    ...    «المعتدي في الصدقة كمانعها», and was the first named. All 26 are there.
    Show    /node/30510
    ${text}=    Copied By    viewer-copy    takhreej    نُسخ التخريج
    The Takhreej Should Be    ${text}    30510
    ${same}    ${others}=    Evaluate    $text.split("ومنها 10 مواضع بلفظ مختلف")
    Should Contain    ${same}    ابن حبان
    Should Not Contain    ${same}    أبو داود
    Should Contain    ${others}    أبو داود في «سننه»

A Ruling Is Copied In The Scholar's Words With Its Source
    [Documentation]    جامع الترمذي 1187, over which the card says «الترمذي: هذا حديث حسن».
    Show    /node/98283
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    ${lines}=    Split To Lines    ${matn}
    Should Be Equal    ${lines}[-2]    (جامع الترمذي، حديث 1187، جزء 2 صفحة 478)
    Should Be Equal    ${lines}[-1]    الترمذي: «هذا حديث حسن» (جامع الترمذي، حديث 1187، جزء 2 صفحة 478)
    ${text}=    Copied By    viewer-copy    text    نُسخ الحديث
    Should End With    ${text}    \n${lines}[-1]

Scholars Who Differ Are Copied Both
    [Documentation]    مسند أحمد 15101: sound to al-Bukhari, not sound to Ibn Abd al-Barr. Neither goes out alone.
    Show    /node/165381
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    ${lines}=    Split To Lines    ${matn}
    Should Be Equal    ${lines}[-2]    البخاري: «حديث صحيح» (نصب الراية لأحاديث الهداية، جزء 2 صفحة 102)
    Should Start With    ${lines}[-1]    ابن عبد البر: «أن هذا الحديث لا يصح» (البدر المنير
    Should End With    ${lines}[-1]    جزء 2 صفحة 307)

Nothing Is Said Of A Hadith Without A Ruling Of Its Own
    [Documentation]    سنن ابن ماجه 2018: seven sayings, all criticism and none quoted by the card: the reference is last.
    Show    /node/110696
    ${matn}=    Copied By    viewer-copy    matn    نُسخ المتن
    Should Match Regexp    ${matn}    \\(سنن ابن ماجه، حديث 2018، جزء \\d+ صفحة \\d+\\)$
    Should Not Contain    ${matn}    نقد

The Whole Text Is Copied Without The Hidden Numbers
    Show    ${TAGGED}
    ${text}=    Copied By    viewer-copy    text    نُسخ الحديث
    Should Match Regexp    ${text}    ^حدثنا علي [^<>]+\\n\\n\\(صحيح البخاري، حديث 3401، جزء \\d+ صفحة \\d+\\)$

The Takhreej Is Copied, A Narration A Line
    [Documentation]    Of Sahih al-Bukhari 1: a line that says which hadith and in how many places, then the 54 narrations
    ...    talib-cli gives, in its order (that of the books in the app): 41 with his words, and under their own line the
    ...    13 that are worded otherwise.
    Show    /node/5
    ${text}=    Copied By    viewer-copy    takhreej    نُسخ التخريج
    The Takhreej Should Be    ${text}    5
    ${lines}=    Split To Lines    ${text}
    Should Be Equal    ${lines}[0]    تخريج حديث «إنما الأعمال بالنيات» (صحيح البخاري، حديث 1)، في 54 موضعا:
    Should Be Equal    ${lines}[2]    البخاري في «صحيحه» (1/6) برقم (1)
    Length Should Be    ${lines}    59

The Takhreej Is Copied In The Digits The Reader Sees
    [Setup]    Use Arabic Digits
    Show    /node/5
    ${text}=    Copied By    viewer-copy    takhreej    نُسخ التخريج
    ${lines}=    Split To Lines    ${text}
    Should Be Equal    ${lines}[2]    البخاري في «صحيحه» (١/٦) برقم (١)
    [Teardown]    Use Latin Digits

The Longest Takhreej Is Copied Whole
    [Documentation]    703 narrations of three groups, each once.
    Show    /node/148001
    ${text}=    Copied By    viewer-copy    takhreej    نُسخ التخريج
    The Takhreej Should Be    ${text}    148001

A Hadith With No Number Has None In Its Line
    [Documentation]    198247 has no number in its edition: its line ends with the part and the page.
    Show    /node/198247
    ${text}=    Copied By    viewer-copy    takhreej    نُسخ التخريج
    The Takhreej Should Be    ${text}    198247
    Should Not Contain    ${text}    ()
    Should Not Contain    ${text}    null

The Panel's Button And The Tree's Offer The Takhreej First
    [Documentation]    Two clicks, or the button and Enter, from where the takhreej is looked at.
    Show    /node/5
    Press    services-takhreej
    Wait For    services-link
    ${panel}=    Copied By    services-copy    takhreej    نُسخ التخريج
    The Takhreej Should Be    ${panel}    5
    ${first}=    First Choice Of    services-copy
    Should Be Equal    ${first}    services-copy-takhreej
    Show    /takhreej/5
    Wait For    takhreej-matn
    ${first}=    First Choice Of    takhreej-copy
    Should Be Equal    ${first}    takhreej-copy-takhreej
    ${tree}=    Copied By    takhreej-copy    takhreej    نُسخ التخريج
    Should Be Equal    ${tree}    ${panel}

A Text Whose Matn Is Not Tagged Says So
    Show    ${UNTAGGED}
    Open The Menu    viewer-copy
    Element Should Be Disabled    css:[data-robotframework-id="viewer-copy-matn"]
    Text Should Contain    viewer-copy-matn    ${WHY}
    Press Keys    None    ESCAPE
    ${text}=    Copied By    viewer-copy    text    نُسخ الحديث
    Should Start With    ${text}    حدثنا محمد

The Menu Is Walked With The Keyboard
    [Documentation]    Enter opens it on its first choice, the arrows go along the choices and around.
    Show    /node/5
    Wait For    viewer-copy
    Execute Javascript    document.querySelector('[data-robotframework-id="viewer-copy"]').focus()
    Press Keys    None    ENTER
    Wait For    viewer-copy-menu
    Focus Should Be On    viewer-copy-text
    Press Keys    None    ARROW_DOWN
    Focus Should Be On    viewer-copy-matn
    Press Keys    None    ARROW_DOWN    ARROW_DOWN
    Focus Should Be On    viewer-copy-text
    Press Keys    None    ARROW_UP
    Focus Should Be On    viewer-copy-takhreej
    [Teardown]    Press Keys    None    ESCAPE

Escape Closes The Menu And Copies Nothing, Enter Copies
    [Documentation]    The keyboard is on the button again after both.
    Show    /node/5
    Open The Menu    viewer-copy
    Record The Clipboard
    Press Keys    None    ESCAPE
    Wait For Absent    viewer-copy-menu
    Focus Should Be On    viewer-copy
    ${none}=    Execute Javascript    return window.__copied === null
    Should Be True    ${none}
    Press Keys    None    ENTER
    Wait For    viewer-copy-menu
    Press Keys    None    ARROW_DOWN    ENTER
    Wait Until Keyword Succeeds    3s    100 ms    Text Should Be    viewer-copy-said    نُسخ المتن
    Wait For Absent    viewer-copy-menu
    Focus Should Be On    viewer-copy

The Menu Closes At A Click Elsewhere, And At Its Button
    Show    /node/5
    Open The Menu    viewer-copy
    Click Element    css:[data-robotframework-id="viewer-copy"]
    Wait For Absent    viewer-copy-menu
    Open The Menu    viewer-copy
    Click Element    css:[data-robotframework-id="viewer-screen"]
    Wait For Absent    viewer-copy-menu

A Heading Is Copied At Once
    [Documentation]    It is no hadith: there is nothing to choose from.
    Show    ${HEADING}
    Wait For    viewer-copy
    Record The Clipboard
    Press    viewer-copy
    Wait Until Keyword Succeeds    3s    100 ms    Text Should Be    viewer-copy-said    نُسخ النص
    Page Should Not Contain Element    css:[data-robotframework-id="viewer-copy-menu"]
