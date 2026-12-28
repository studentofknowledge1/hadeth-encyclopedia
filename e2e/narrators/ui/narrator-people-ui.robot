*** Settings ***
Documentation       UI: a narrator's «روى عن» and «روى عنه», his teachers and students: each row
...                 with the الشهرة and الكنية after the name and the
...                 الطبقة in a column of its own; the classifications between the narrator and the man of the row as tags,
...                 a tag opening the sayings that establish it with their
...                 references; the forms of transmission of a pair over its hadiths, as a
...                 filter.
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Variables ***
# الأعمش: 284 teachers, 309 students
${AMASH: int}       2638
# his biggest teacher إبراهيم النخعي: 2,020 hadiths, 25 forms, «عن» 1,880, «حدثني» (345) 23
${IBRAHIM: int}     128
# his teacher ذكوان السمان: الشهرة «الزيات», الكنية «أبو صالح», «الثالثة»
${DHAKWAN: int}     1906
# his teacher الحكم بن عتيبة: a kunya with its variants, «الخامسة»
${HAKAM: int}       1580
# his teacher أنس بن مالك: 4 types between them, «الإرسال» first, with المزي's saying in تهذيب الكمال 12/76
${ANAS: int}        822
${SAYING: str}      وأنس بن مالك ( د ت ) - ولم يثبت له سماع منه
# عطاء بن السائب, who mixed, and his student سفيان الثوري, who heard from him before (28 sayings of «الاختلاط»)
${ATA: int}         4389
${SUFYAN: int}      2472
# إسماعيل بن عياش and his student بقية بن الوليد: «المفاضلة بين الرواة» both ways, 8 sayings in his biography, 10 in Baqiyya's
${ISMAIL: int}      684
${BAQIYYA: int}     968


*** Test Cases ***
A Teacher's Row Has His Shuhra, Kunya And Tabaqa
    [Documentation]    al-A'mash's 284 teachers; ذكوان السمان's row reads «الزيات، أبو صالح» after his name and
    ...    «الثالثة» under «الطبقة», as the narrator's record (talib-cli's view) has them; a kunya given with its
    ...    variants is written whole; the row of ذكوان is one line.
    ${view}=    Api Get    /v1/views/RawiShyoukhSP?p1=${AMASH}&limit=2000
    ${row}=    Evaluate    next(r for r in $view["rows"] if r[0] == ${DHAKWAN})
    Lists Should Be Equal    ${{ [$row[2], $row[3], $row[5]] }}    ${{ ["الزيات", "أبو صالح", "الثالثة"] }}
    Show Fresh    /narrator/${AMASH}
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Count    narrator-tab-teachers    روى عن    284
    Press    narrator-tab-teachers
    Wait For    narrator-person
    ${dhakwan}=    Person Row    ${DHAKWAN}
    Should Be Equal    ${dhakwan}[aka]    الزيات، أبو صالح
    Should Be Equal    ${dhakwan}[tabaqa]    الثالثة
    Should Be True    ${dhakwan}[lines] == 1    the row of ذكوان is ${dhakwan}[lines] lines
    ${hakam}=    Person Row    ${HAKAM}
    Should Be Equal    ${hakam}[aka]    أبو محمد، ويقال: أبو عبد الله، ويقال: أبو عمر
    Should Be Equal    ${hakam}[tabaqa]    الخامسة

The Lists Say Who Narrates From Whom And Not Who Is A Teacher
    [Documentation]    «روى عن» holds those al-A'mash narrates from (إبراهيم النخعي), «روى عنه» those who narrate from
    ...    him (سفيان الثوري), as the API's links have them; nothing on the page of the app's own says شيخ or تلميذ (a
    ...    man narrates from his student too). A man who is in both lists is in both.
    ${from}=    Api Get    /v1/narrators/${AMASH}/teachers
    ${to}=    Api Get    /v1/narrators/${AMASH}/students
    Should Be True    ${IBRAHIM} in [t["teacher_id"] for t in $from]
    Should Be True    ${SUFYAN} in [t["student_id"] for t in $to]
    Show Al-A'mash's Teachers
    Tab Should Count    narrator-tab-teachers    روى عن    ${{ len($from) }}
    Tab Should Count    narrator-tab-students    روى عنه    ${{ len($to) }}
    Text Should Contain    narrator-people-what    الرواة الذين روى عنهم
    Page Should Contain Element    css:[data-robotframework-id="narrator-person"][data-id="${IBRAHIM}"]
    The App's Words Should Not Say Teachers
    Press    narrator-tab-students
    Wait Until Keyword Succeeds    5s    200 ms    Text Should Contain    narrator-people-what    الرواة الذين رووا عن
    Page Should Contain Element    css:[data-robotframework-id="narrator-person"][data-id="${SUFYAN}"]
    The App's Words Should Not Say Teachers

The Rows Keep Their Columns With Long Names
    [Documentation]    The columns are named, «الطبقة» among them; the first rows, long names and kunyas with their
    ...    variants among them, read in light and dark (screenshots kept).
    Show Al-A'mash's Teachers
    ${head}=    Execute Javascript    return document.querySelector('.people-head').textContent;
    Should Contain    ${head}    الطبقة
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-people-what"]').scrollIntoView({block: "start"});
    Mouse Over    css:[data-robotframework-id="narrator-people-what"]
    Screenshot In Theme    light    narrator-people-light.png
    Screenshot In Theme    dark    narrator-people-dark.png
    [Teardown]    Light Theme And Latin Digits

A Teacher Is Found By His Kunya
    [Documentation]    The list's filter finds a teacher by his kunya, as the chains often name him: «أبو صالح» finds
    ...    ذكوان السمان, whose name does not hold it, among the few teachers who are so called (of 284).
    ${view}=    Api Get    /v1/views/RawiShyoukhSP?p1=${AMASH}&limit=2000
    ${called}=    Evaluate    sorted(r[0] for r in $view["rows"] if "أبو صالح" in " ".join(str(c or "") for c in r[1:4]))
    Should Contain    ${called}    ${DHAKWAN}
    Show Al-A'mash's Teachers
    Input Text    css:[data-robotframework-id="narrator-people-filter"]    أبو صالح
    Wait Until Keyword Succeeds    10s    300 ms    People Shown Should Hold    ${called}

A Student Is Found By His Lineage
    [Documentation]    The list shows each man by the name he is known by and finds him by his lineage too:
    ...    «سليمان بن مهران» finds al-A'mash among al-Sha'bi's students, whose row has nothing of it.
    ${view}=    Api Get    /v1/views/RawiTalamizSP?p1=3071&limit=2000
    ${called}=    Evaluate
    ...    sorted(r[0] for r in $view["rows"] if all(w in " ".join(str(r[i] or "") for i in (1, 2, 3, 7)) for w in "سليمان بن مهران".split()))
    Should Contain    ${called}    ${AMASH}
    Show    /narrator/3071
    # his record read turns the panel to «الترجمة»: the tab is pressed after it
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Be    narrator-name    الشعبي
    Press    narrator-tab-students
    Wait For    narrator-people-filter
    Input Text    css:[data-robotframework-id="narrator-people-filter"]    سليمان بن مهران
    Wait Until Keyword Succeeds    10s    300 ms    People Shown Should Hold    ${called}

Al-A'mash's Row For Anas Has The Four Relation Tags
    [Documentation]    Anas's row among al-A'mash's teachers has a tag for each of the 4 types between them, in
    ...    talib-cli's order («الإرسال»، «الإدراك»، «التدليس»، «إثبات سماع الراوي»), each the type's
    ...    whole name on hover; a teacher with none has no tag.
    ${pairs}=    Api Get    /v1/narrators/${AMASH}/relations/pairs
    ${types}=    Evaluate    next([t["name"] for t in p["types"]] for p in $pairs if p["narrator_id"] == ${ANAS})
    Lists Should Be Equal    ${types}    ${{ ["الإرسال", "الإدراك", "التدليس", "إثبات سماع الراوي"] }}
    Show Al-A'mash's Teachers
    ${tags}=    Tags Of    ${ANAS}
    Lists Should Be Equal    ${tags}[text]    ${{ ["إرسال", "إدراك", "تدليس", "إثبات سماع"] }}
    FOR    ${title}    ${type}    IN ZIP    ${tags}[title]    ${types}
        Should Start With    ${title}    ${type}:
    END
    ${none}=    Tags Of    ${DHAKWAN}
    Should Be Empty    ${none}[text]

A Relation Tag Opens Its Sayings With Their References
    [Documentation]    «إرسال» on Anas's row opens «الإرسال» between them under the row: المزي's «وأنس بن مالك ( د ت ) -
    ...    ولم يثبت له سماع منه» with its reference «تهذيب الكمال 12/76», opening the book at its passage
    ...    (#/node/446184/48026943), as «تصنيفات خاصة» shows it (screenshots kept, light and dark); pressed again it
    ...    closes.
    Show Al-A'mash's Teachers
    Click Tag    ${ANAS}    3
    Wait For    narrator-saying
    ${heading}=    Text Of    narrator-person-relations
    Should Contain    ${heading}    الإرسال
    ${found}=    Saying In The Opened Relation    ${SAYING}
    Should Be Equal    ${found}[critic]    المزي
    Lists Should Be Equal    ${found}[refs]    ${{ ["تهذيب الكمال 12/76"] }}
    Lists Should Be Equal    ${found}[hrefs]    ${{ ["#/node/446184/48026943"] }}
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-person"][data-id="${ANAS}"]').scrollIntoView({block: "start"});
    Mouse Over    css:[data-robotframework-id="narrator-person-relations"] h4
    Screenshot In Theme    light    narrator-people-relation-light.png
    Screenshot In Theme    dark    narrator-people-relation-dark.png
    Click Tag    ${ANAS}    3
    Wait For Absent    narrator-person-relations
    [Teardown]    Light Theme And Latin Digits

A Student's Row Gives Both Sides And When He Heard
    [Documentation]    On عطاء بن السائب's students, سفيان الثوري's «اختلاط» says under its sayings «سمع منه سفيان الثوري
    ...    قبل الاختلاط»; on إسماعيل بن عياش's students, بقية's «مفاضلة» gives the sayings of both biographies, each
    ...    under «في ترجمة …», as talib-cli gives them.
    Show Students Of    ${ATA}
    Click Tag    ${SUFYAN}    2
    Wait For    narrator-saying
    ${heard}=    Execute Javascript
    ...    return [...new Set([...document.querySelectorAll('[data-robotframework-id="narrator-person-relations"] .related')].map((p) => p.textContent.trim()))];
    Lists Should Be Equal    ${heard}    ${{ ["سمع منه سفيان الثوري قبل الاختلاط"] }}
    ${both}=    Api Get    /v1/narrators/${ISMAIL}/relations/with/${BAQIYYA}
    Should Be Equal    ${both}[as_first][0][name]    المفاضلة بين الرواة
    Should Be Equal    ${both}[as_second][0][name]    المفاضلة بين الرواة
    Show Students Of    ${ISMAIL}
    Click Tag    ${BAQIYYA}    18
    Wait For    narrator-person-relation-side
    ${sides}=    Texts Of All    narrator-person-relation-side
    Lists Should Be Equal    ${sides}    ${{ ["في ترجمة إسماعيل بن عياش الأحول:", "في ترجمة بقية بن الوليد:"] }}

A Pair's Forms Of Transmission Are Over Its Hadiths
    [Documentation]    Opening إبراهيم النخعي's count on al-A'mash's teachers shows over the 2,020 hadiths the forms
    ...    with which al-A'mash took from him, as talib-cli gives them, the most hadiths first («عن ١٬٨٨٠»), the
    ...    first 8 and «+١٧» opening the rest.
    [Setup]    Use Arabic Digits
    ${forms}=    Api Get    /v1/narrators/${AMASH}/teachers/${IBRAHIM}/hadiths/forms
    ${expected}=    Evaluate    [["", 2020]] + [[str(f["form_id"]), len(f["hadith_ids"])] for f in $forms[:8]]
    Open Ibrahim's Hadiths
    ${chips}=    Forms Of The Pair
    Lists Should Be Equal    ${chips}[keys]    ${expected}
    Should Be Equal    ${chips}[labels][1]    عن ١٬٨٨٠
    Text Should Be    narrator-pair-forms-more    +١٧
    Press    narrator-pair-forms-more
    ${all}=    Forms Of The Pair
    Length Should Be    ${all}[keys]    ${{ len($forms) + 1 }}
    [Teardown]    Light Theme And Latin Digits

A Form Narrows The Pair's Hadiths
    [Documentation]    «حدثني» narrows إبراهيم النخعي's hadiths with al-A'mash to its 23, the first talib-cli's
    ...    (screenshots in Arabic digits, light and dark); «كل الصيغ» gives the 2,020 back.
    [Setup]    Use Arabic Digits
    ${forms}=    Api Get    /v1/narrators/${AMASH}/teachers/${IBRAHIM}/hadiths/forms
    ${hadditha}=    Evaluate    next(f["hadith_ids"] for f in $forms if f["form_id"] == 345)
    Length Should Be    ${hadditha}    23
    Open Ibrahim's Hadiths
    Press Form    345
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    nodes-total    23
    ${first}=    Get Element Attribute    css:[data-robotframework-id="narrator-person-hadiths"] [data-robotframework-id="nodes-item"]    href
    Should End With    ${first}    \#/node/${hadditha}[0]
    Execute Javascript    document.querySelector('[data-robotframework-id="narrator-pair-forms"]').scrollIntoView({block: "start"});
    Mouse Over    css:[data-robotframework-id="narrator-pair-forms"] .muted
    Screenshot In Theme    light    narrator-pair-forms-light.png
    Screenshot In Theme    dark    narrator-pair-forms-dark.png
    Press Form    ${EMPTY}
    Wait Until Keyword Succeeds    10s    300 ms    Number Should Be    nodes-total    2020
    [Teardown]    Light Theme And Latin Digits


*** Keywords ***
Show Al-A'mash's Teachers
    [Documentation]    al-A'mash's page from scratch, on «روى عن».
    Show Fresh    /narrator/${AMASH}
    Press    narrator-tab-teachers
    Wait For    narrator-person

The App's Words Should Not Say Teachers
    [Documentation]    The tabs, the note over the list, its head and its pager name no شيخ and no تلميذ.
    ${words}=    Execute Javascript
    ...    return [...document.querySelectorAll('[role="tab"], .people-what, .people-head, [data-robotframework-id="narrator-people-pager"]')]
    ...    .map((e) => e.textContent + " " + (e.getAttribute("aria-label") ?? "")).join(" ").replace(/\\u200c/g, "")
    Should Not Match Regexp    ${words}    شيوخ|الشيخ|تلاميذ|التلميذ

Person Row
    [Documentation]    A teacher's or student's row as shown: what he is also called, his طبقة, and how many lines
    ...    its name cell takes (ZWNJ left out).
    [Arguments]    ${id: int}
    ${row: dict}=    Execute Javascript
    ...    const r = document.querySelector('[data-robotframework-id="narrator-person"][data-id="${id}"]');
    ...    r.scrollIntoView({block: "center"});
    ...    const t = (s) => (r.querySelector('[data-robotframework-id="' + s + '"]')?.textContent ?? '').replace(/\\u200c/g, '').trim();
    ...    const line = r.querySelector('.pname-line');
    ...    const lh = parseFloat(getComputedStyle(line).lineHeight);
    ...    return {aka: t('narrator-person-aka'), tabaqa: t('narrator-person-tabaqa'), lines: Math.round(line.getBoundingClientRect().height / lh)};
    RETURN    ${row}

People Shown Should Hold
    [Documentation]    The list shows these narrators' rows, and a few others at most (the filter also finds a name
    ...    written with other letters of the same word, as «ابو صالح»).
    [Arguments]    ${ids: list}
    ${shown: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-person"]')].map((r) => Number(r.dataset.id));
    FOR    ${id}    IN    @{ids}
        Should Contain    ${shown}    ${id}
    END
    Should Be True    len($shown) < 10    the filter left ${shown}

Show Students Of
    [Documentation]    A narrator's page from scratch, on «روى عنه».
    [Arguments]    ${id: int}
    Show Fresh    /narrator/${id}
    Press    narrator-tab-students
    Wait For    narrator-person

Tags Of
    [Documentation]    The relation tags of a row: their texts and titles.
    [Arguments]    ${id: int}
    ${tags: dict}=    Execute Javascript
    ...    const r = document.querySelector('[data-robotframework-id="narrator-person"][data-id="${id}"]');
    ...    const t = [...r.querySelectorAll('[data-robotframework-id="narrator-person-relation"]')];
    ...    return {text: t.map((b) => b.textContent.replace(/\u200c/g, '').trim()), title: t.map((b) => b.title)};
    RETURN    ${tags}

Click Tag
    [Documentation]    Presses the tag of the type on the row, until it is opened (or closed, when it was open): the
    ...    rows above are laid out as they come into view (content-visibility), so the tag may move before a click
    ...    lands, and a lost click is given again.
    [Arguments]    ${id: int}    ${type: int}
    VAR    ${tag: str}=    [data-robotframework-id="narrator-person"][data-id="${id}"] [data-robotframework-id="narrator-person-relation"][data-type="${type}"]
    ${was: str}=    Get Element Attribute    css:${tag}    aria-expanded
    VAR    ${want: str}=    ${{ "false" if $was == "true" else "true" }}
    Wait Until Keyword Succeeds    10s    500 ms    Tag Should Be Pressed To    ${tag}    ${want}

Tag Should Be Pressed To
    [Documentation]    Clicks the tag (brought into view) unless it is already in the state wanted, then checks it is.
    [Arguments]    ${tag: str}    ${want: str}
    ${now: str}=    Get Element Attribute    css:${tag}    aria-expanded
    IF    $now != $want
        Execute Javascript    document.querySelector('${tag}').scrollIntoView({block: "center"});
        Click Element    css:${tag}
    END
    Element Attribute Value Should Be    css:${tag}    aria-expanded    ${want}

Saying In The Opened Relation
    [Documentation]    The saying of the text in the classification opened under a row: its critic, references and
    ...    their addresses (ZWNJ left out).
    [Arguments]    ${text: str}
    ${found: dict}=    Execute Javascript
    ...    const clean = (n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim();
    ...    const box = document.querySelector('[data-robotframework-id="narrator-person-relations"]');
    ...    const s = [...box.querySelectorAll('[data-robotframework-id="narrator-saying"]')].find((a) => clean(a.querySelector('p')) === '${text}');
    ...    return {critic: clean(s.closest('[data-robotframework-id="narrator-critic"]').querySelector('[data-robotframework-id="narrator-critic-name"]')),
    ...    refs: [...s.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')].map(clean),
    ...    hrefs: [...s.querySelectorAll('[data-robotframework-id="narrator-saying-ref"]')].map((a) => a.getAttribute('href'))};
    RETURN    ${found}

Texts Of All
    [Documentation]    The texts of the elements of the id, in order (ZWNJ left out).
    [Arguments]    ${id: str}
    ${texts: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="${id}"]')]
    ...    .map((n) => n.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim());
    RETURN    ${texts}

Open Ibrahim's Hadiths
    [Documentation]    al-A'mash's teachers, إبراهيم النخعي's count opened on their hadiths and its forms.
    Show Al-A'mash's Teachers
    Press    narrator-person-count
    Wait For    narrator-pair-forms

Forms Of The Pair
    [Documentation]    The opened pair's form chips: each one's form (its data-form) and count (data-value), and labels.
    ${chips: dict}=    Execute Javascript
    ...    const c = [...document.querySelectorAll('[data-robotframework-id="narrator-pair-form"]')];
    ...    return {keys: c.map((b) => [b.dataset.form, Number(b.querySelector('.num').dataset.value)]),
    ...    labels: c.map((b) => b.textContent.replace(/\u200c/g, '').replace(/\\s+/g, ' ').trim())};
    RETURN    ${chips}

Press Form
    [Documentation]    Presses the opened pair's chip of the form.
    [Arguments]    ${form: str}
    VAR    ${chip: str}=    [data-robotframework-id="narrator-pair-form"][data-form="${form}"]
    Execute Javascript    document.querySelector('${chip}').scrollIntoView({block: "center"});
    Click Element    css:${chip}
