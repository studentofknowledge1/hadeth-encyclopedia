*** Settings ***
Documentation       UI: التخريج, the tree of the texts of a hadith: the narrators only balls in
...                 the colours of their grades, closely joined, from the Companion on the right; at the end of each
...                 branch the book with its author, the part, the page and the number, and the matn, the words that the
...                 hadith has not underlined. Every narration that talib-cli gives is in it, its text once however many
...                 its chains. Sahih al-Bukhari 1 (node 5): 54 narrations, the madār يحيى بن سعيد الأنصاري (6932).
Resource            ../../resources/matn-tree.resource
Suite Setup         Open The App On    /takhreej/5
Suite Teardown      Close The App
Test Tags           ui    takhreej    matn-tree


*** Test Cases ***
The Reader's Icon And Its Takhreej Open The Tree Of The Texts
    [Documentation]    The icon beside شجرة الأسانيد, and the button over the list of «التخريج» under the hadith.
    FOR    ${way}    IN    icon    list
        Show Fresh    /node/5
        IF    $way == "list"    Press    services-takhreej
        Press    ${{ "viewer-takhreej" if $way == "icon" else "services-takhreej-tree" }}
        Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/takhreej/5
        Wait For    takhreej-tree
        Wait For    takhreej-matn
    END

Every Narration Is In The Tree, Its Text Once
    [Documentation]    The hadiths drawn are those of talib-cli, none lost and none twice; the lines under the tree are the
    ...    ends of the chains and the narrations without one. 5412: long matns; 148001: 703 narrations of three groups;
    ...    122877: a group the data lists twice; 79: a hadith alone.
    [Template]    The Tree Should Hold The Narrations Of
    5
    5412
    122877
    148001
    79

The Tree And The Reader's List Have The Same Hadiths
    [Documentation]    «التخريج» under the hadith lists the others, a page of 50 and the rest; the tree has them and it.
    Show Fresh    /node/5
    Press    services-takhreej
    Wait For    services-link
    ${list}=    Hadiths Listed
    Turn To Page    css:[data-robotframework-id="services-content"]    2
    Wait For    services-link
    ${rest}=    Hadiths Listed
    Show    /takhreej/5
    Wait For    takhreej-matn
    ${tree}=    Hadiths Drawn
    Should Be Equal    ${{ set($list) | set($rest) | {5} }}    ${{ set($tree) }}

A Narration Without A Chain Is There Too
    [Documentation]    The data has no chain of it: it is under the tree, with its reference and its text.
    The Tree Should Hold The Narrations Of    ${WITHOUT CHAIN}
    Wait For    takhreej-without
    ${apart}=    Execute Javascript
    ...    const title = document.querySelector('[data-robotframework-id="takhreej-without"]');
    ...    return [...title.parentElement.querySelectorAll(":scope > article")].map((r) => Number(r.dataset.hadith))
    Should Contain    ${apart}    ${{ int("${WITHOUT CHAIN}") }}
    ${n}=    Get Length    ${apart}
    Number Should Be    takhreej-without    ${n}

Each Text Has Its Book, Author, Part, Page And Number
    Show Fresh    /takhreej/5
    Wait For    takhreej-matn
    ${all}=    Api Get    /v1/hadith/5/takhreej
    ${shown}=    Execute Javascript
    ...    return Object.fromEntries([...document.querySelectorAll('[data-robotframework-id="takhreej-text"]')]
    ...    .map((r) => [r.dataset.hadith, r.querySelector('[data-robotframework-id="takhreej-member"]').textContent]))
    FOR    ${n}    IN    @{all}
        VAR    ${line}=    ${shown}[${{ str($n["id"]) }}]
        Should Contain    ${line}    ${n}[title]
        # the author is beside a title that does not name him
        ${named}=    Evaluate    set($line.replace("أبي", "أبو").split()) & set($n["author"].split())
        Should Not Be Empty    ${named}    ${line}: ${n}[author]
        Should Contain    ${line}    ${n}[part]/${n}[page]
        Should Contain    ${line}    ${n}[number]
    END

A Matn Is Read Whole
    [Documentation]    A long matn is cut to where it meets the hadith's, with a sign; «اقرأ المتن كاملًا» gives all its
    ...    words, and «المتون كاملة» those of all: they are the words the data tags as the matn.
    Show Fresh    /takhreej/5412
    Wait For    takhreej-matn
    ${cut}=    Matn Shown    5412
    Should End With    ${cut}    …
    Press    takhreej-whole
    ${whole}=    Matn Shown    5412
    ${stored}=    Matn Of The Data    5412
    Should Be Equal    ${whole}    ${stored}
    Press    takhreej-whole-all
    ${cut}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="takhreej-matn"]')]
    ...    .filter((m) => /^…|…$/.test(m.textContent.trim())).length
    Should Be Equal As Integers    ${cut}    0
    Page Should Not Contain Element    css:[data-robotframework-id="takhreej-whole"]

The Words The Hadith Has Not Are Underlined
    [Documentation]    Musnad al-Humaydi 28 (the first text) adds «الله ورسوله فهجرته إلى الله ورسوله، ومن كانت هجرته إلى»;
    ...    a short text is compared too («بالنية» of Ibn Khuzayma 455), and the hadith itself has nothing underlined.
    Show Fresh    /takhreej/5
    Wait For    takhreej-differs
    ${added}=    Underlined In    ${HUMAYDI}
    Should Be Equal    ${added}    ${{ ["الله ورسوله فهجرته إلى الله ورسوله ، ومن كانت هجرته إلى"] }}
    ${short}=    Underlined In    ${SHORT}
    Should Be Equal    ${short}    ${{ ["بالنية"] }}
    ${own}=    Underlined In    5
    Should Be Empty    ${own}
    ${line}=    Execute Javascript
    ...    return getComputedStyle(document.querySelector('[data-robotframework-id="takhreej-differs"]')).textDecorationLine
    Should Be Equal    ${line}    underline

The Texts Are Compared With Another At A Click
    [Documentation]    «قارن به» on al-Humaydi's: the bar over the texts names it, what al-Bukhari's has not is no more told,
    ...    and it is so still when the person comes back from a hadith.
    Show Fresh    /takhreej/5
    Wait For    takhreej-differs
    Click Element    css:.mrow[data-hadith="${HUMAYDI}"] [data-robotframework-id="takhreej-compare-with"]
    Wait Until Keyword Succeeds    5s    200 ms    The Texts Are Compared With    ${HUMAYDI}
    ${own}=    Underlined In    ${HUMAYDI}
    Should Be Empty    ${own}
    ${key}=    Get Element Attribute    css:.mrow[data-hadith="${HUMAYDI}"]    data-key
    Open From The Tree    ${key}
    Go Back To The Tree
    The Texts Are Compared With    ${HUMAYDI}
    Press    takhreej-base-own
    Wait Until Keyword Succeeds    5s    200 ms    The Texts Are Compared With    5

The Balls Are The Narrators, In The Colours Of Their Grades
    [Documentation]    One ball for each narrator of the tree of talib-cli, in its order of branches, his grade its colour,
    ...    as شجرة الأسانيد gives it; the madār is told apart.
    Show Fresh    /takhreej/5
    Wait For    takhreej-ball
    ${tree}=    Api Get    /v1/hadith/5/chain-tree?scope=takhreej
    ${shown}=    Execute Javascript
    ...    return [...document.querySelectorAll(".mtree .ball")].map((b) => [Number(b.dataset.i), Number(b.hash.split("/")[2]), b.dataset.grade])
    ${grades}=    Evaluate    {n["id"]: n["grade"]["grade"] for n in $tree["narrators"]}
    ${expected}=    Evaluate    [[i, n["narrator"], $grades[n["narrator"]]] for i, n in enumerate($tree["nodes"])]
    Should Be Equal    ${{ sorted($shown) }}    ${expected}
    Count Should Be    takhreej-madar    1
    ${spread}=    Get Element Attribute    css:[data-robotframework-id="takhreej-madar"]    href
    Should End With    ${spread}    \#/narrator/${MADAR}
    ${colours}=    Execute Javascript
    ...    const of = (g) => getComputedStyle(document.querySelector(`.ball[data-grade="\${g}"]`)).backgroundColor;
    ...    return [of("thiqa"), of("saduq")]
    Should Not Be Equal    ${colours}[0]    ${colours}[1]

A Ball Has The Narrator's Card And Leads To Him
    ${who}=    Api Get    /v1/narrators/${MADAR}
    Show Fresh    /takhreej/5
    Wait For    takhreej-madar
    Mouse Over    css:[data-robotframework-id="takhreej-copy"]
    Mouse Over    css:[data-robotframework-id="takhreej-madar"]
    Wait For    narrator-card
    Element Attribute Value Should Be    css:[data-robotframework-id="narrator-card"]    data-narrator    ${MADAR}
    # the card says «جارٍ التحميل…» until it has him
    Wait Until Keyword Succeeds    5s    100 ms    Text Should Contain    narrator-card    ${{ $who["rank_ibn_hajar"].strip() }}
    Click Element    css:[data-robotframework-id="takhreej-madar"]
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/narrator/${MADAR}

The Tree Is As It Was Left
    [Documentation]    A hadith opened from the middle of a long tree, and back: the same text at the same height, marked.
    Show Fresh    /takhreej/148001
    Wait For    takhreej-matn
    Scroll The Tree To The Text    300
    ${before}=    Text At The Top
    Open From The Tree    ${before}[key]
    Go Back To The Tree
    Wait Until Keyword Succeeds    10s    300 ms    The Text At The Top Should Be    ${before}
    ${marked}=    Get Element Attribute    css:.mrow[data-key="${before}[key]"]    class
    Should Contain    ${marked}    opened    it is not marked

The Tree Is Walked With The Keyboard
    [Documentation]    One stop of Tab; ↓ the next text, → his chain to the Companion with their cards, ← back, Enter opens.
    Show Fresh    /takhreej/5
    Wait For    takhreej-matn
    Page Should Contain Element    css:.mtree [data-cell][tabindex="0"]    limit=1
    Execute Javascript    document.querySelector('.mtree [data-cell][tabindex="0"]').focus()
    Press Keys    None    ARROW_DOWN
    Focus Should Be On Text    5
    ${path}=    Execute Javascript
    ...    return [...document.querySelectorAll(".mtree .ball")].slice(0, 7).map((b) => b.dataset.i)
    Press Keys    None    ARROW_RIGHT
    Wait For    narrator-card
    ${at}=    Execute Javascript    return document.activeElement.dataset.i
    Should Be Equal    ${at}    ${path}[6]
    Press Keys    None    ARROW_RIGHT
    ${at}=    Execute Javascript    return document.activeElement.dataset.i
    Should Be Equal    ${at}    ${path}[5]
    Press Keys    None    ARROW_LEFT    ARROW_LEFT
    Focus Should Be On Text    5
    Press Keys    None    ARROW_DOWN    ENTER
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/${THIRD}

Of Several Groups One Is Shown At A Click
    ${all}=    Api Get    /v1/hadith/148001/takhreej
    ${groups}=    Api Get    /v1/hadith/148001/takhreej-groups
    VAR    ${third}=    ${{ list(dict.fromkeys($groups))[2] }}
    Show Fresh    /takhreej/148001
    Wait For    takhreej-group
    Click Element    css:[data-robotframework-id="takhreej-group"][data-group="${third}"]
    ${expected}=    Evaluate    {n["id"] for n in $all if $third in n["groups"]}
    Wait Until Keyword Succeeds    10s    300 ms    Hadiths Drawn Should Be    ${expected}

The Texts Have The Room In A Small Window
    [Documentation]    At 1024x600 nothing is to be scrolled sideways and the texts have more than half of the tree.
    [Setup]    Set Window Size    1024    600
    Show Fresh    /takhreej/5
    Wait For    takhreej-matn
    ${room}=    Execute Javascript
    ...    const s = document.querySelector('[data-robotframework-id="takhreej-screen"]');
    ...    const tree = document.querySelector(".mtree").getBoundingClientRect().width;
    ...    return [s.scrollWidth - s.clientWidth, document.querySelector(".mrow").getBoundingClientRect().width / tree]
    Should Be Equal As Integers    ${room}[0]    0
    Should Be True    ${room}[1] > 0.5    the texts have ${room}[1] of the tree
    [Teardown]    Set Window Size    1280    800
