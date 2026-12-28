*** Settings ***
Documentation       UI: the scholars' screen («أقوال العلماء» of the sidebar) gives every verdict and saying its
...                 reference (the reference is paramount): a verdict on a hadith, a saying
...                 on a narrator, the sayings that gave a narrator a term and a saying on a topic of the hadith sciences
...                 each cite their book, part and page as talib-cli gives them; resting the pointer on the reference opens
...                 its card with the passage marked, a click opens the book at the passage in a new tab. الدارقطني's
...                 verdict on Abu Dawud 1 (judgment 480389): «العلل الواردة في الأحاديث النبوية: (7 / 111)».
Resource            ../../resources/narrator-sayings.resource
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /scholars/judgments
Suite Teardown      Close The App
Test Tags           ui    scholars


*** Variables ***
${ITEM}         css:[data-robotframework-id="scholars-item"]
${ABU_DAWUD}    css:[data-robotframework-id="scholars-item"][data-hadith="89054"][data-judgment="480389"]
${REF}          ${ABU_DAWUD} [data-robotframework-id="scholars-ref"][data-node="755060"]
${AL_ILAL}      العلل الواردة في الأحاديث النبوية
${SAID}         والصحيح حديث المغيرة


*** Test Cases ***
Al-Daraqutni's Verdict On Abu Dawud 1 Cites Al-Ilal 7/111
    [Documentation]    الدارقطني's verdicts, filtered to «والصحيح حديث المغيرة»: Abu Dawud 1's row cites «العلل الواردة
    ...    في الأحاديث النبوية 7/111», as /v1/judgments?ids=480389 gives it, a link to the passage.
    Show Al-Daraqutni's Verdict On Abu Dawud 1
    ${shown: str}=    Get Text    ${REF}
    Should Be Equal    ${shown}    ${AL_ILAL} 7/111
    ${judged: list}=    Api Get    /v1/judgments?ids=480389
    Should Be Equal    ${judged}[0][refs][0][book_title] ${judged}[0][refs][0][part]/${judged}[0][refs][0][page]
    ...    ${shown}
    ${el: object}=    Get WebElement    ${REF}
    ${href: str}=    Execute Javascript    return arguments[0].getAttribute("href");    ARGUMENTS    ${el}
    Should Be Equal    ${href}    \#/node/755060/75012442

Resting On The Verdict's Reference Shows The Passage In Al-Ilal
    [Documentation]    In the app's Arabic digits the row cites «… ٧/١١١»; the pointer on it opens the card with the
    ...    book, part and page and al-Daraqutni's entry with the judgment marked and in the card's view (screenshots
    ...    of the rows and of the card, light and dark).
    [Setup]    Use Arabic Digits
    Show Al-Daraqutni's Verdict On Abu Dawud 1
    ${shown: str}=    Get Text    ${REF}
    Should Be Equal    ${shown}    ${AL_ILAL} ٧/١١١
    Screenshot In Theme    light    scholars-verdicts-light.png
    Screenshot In Theme    dark    scholars-verdicts-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    Reference Card Should Show    ${REF}    ${AL_ILAL} ٧/١١١    ${SAID}
    Screenshot In Theme    light    scholars-verdict-card-light.png
    Screenshot In Theme    dark    scholars-verdict-card-dark.png
    Screenshot In Theme    sepia    scholars-verdict-card-sepia.png
    [Teardown]    Light Theme And Latin Digits

Clicking The Verdict's Reference Opens Al-Ilal At The Passage
    [Documentation]    A click opens a new tab on العلل's entry (node 755060) with the passage 75012442 marked and in
    ...    view.
    Show Al-Daraqutni's Verdict On Abu Dawud 1
    A Click On The Reference Opens A Tab At    ${REF}    \#/node/755060/75012442    ${SAID}

The Verdict's Hadith Still Opens The Hadith
    [Documentation]    The row's book, number and head are the hadith's link: a click opens Abu Dawud 1.
    Show Al-Daraqutni's Verdict On Abu Dawud 1
    Click Element    ${ABU_DAWUD} [data-robotframework-id="scholars-hadith"]
    Wait For    viewer-screen
    Wait Until Keyword Succeeds    10s    300 ms    Location Hash Should Be    \#/node/89054

A Critic's Saying On A Narrator Cites Where It Is Quoted
    [Documentation]    The critic with the most sayings: his first saying cites its book, part and page as
    ...    /v1/sayings gives them; its card shows the citation and the passage marked (screenshots, light and dark); a
    ...    click opens the entry in a new tab at the passage.
    Show Fresh    /scholars/critics
    ${scholars: list}=    Api Get    /v1/critics/scholars
    ${sayings: list}=    Api Get    /v1/critics/scholars/${scholars}[0][scholar_id]/sayings
    ${rows: list}=    Api Get    /v1/sayings?ids=${sayings}[0][id]
    Wait Until Keyword Succeeds    10s    300 ms    Text Should Contain    scholars-list    ${scholars}[0][name]
    Click Element    css:[data-robotframework-id="scholars-row"]
    ${link: str}=    Reference Should Cite    ${ITEM}    ${rows}[0][refs][0]
    Screenshot In Theme    light    scholars-critic-card-light.png
    Screenshot In Theme    dark    scholars-critic-card-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    A Click On The Reference Opens A Tab At    ${link}    ${{ "#/node/%d/%d" % ($rows[0]["refs"][0]["node_id"], $rows[0]["refs"][0]["link_ids"][0]) }}

A Term's Narrator Shows The Sayings That Gave It With Their References
    [Documentation]    «ثقة»: the first narrator listed shows, under his name, the sayings that called him so, each
    ...    with its critics and its reference as /v1/sayings gives them; the first reference's card shows its
    ...    citation and passage.
    Show Fresh    /scholars/terms
    ${pairs: list}=    Api Get    /v1/jarh-terms/1/narrators
    ${says: list}=    Evaluate    sorted({p["say_id"] for p in $pairs if p["narrator_id"] == $pairs[0]["narrator_id"]})
    ${rows: list}=    Api Get    /v1/sayings?ids=${{ ",".join(map(str, $says)) }}
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element
    ...    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="ثقة"]
    Click Element    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="ثقة"]
    VAR    ${saying: str}=    css:[data-robotframework-id="scholars-term-saying"][data-say="${rows}[0][say_id]"]
    Reference Should Cite    ${saying}    ${rows}[0][refs][0]
    ${n: int}=    Get Element Count    css:.people > li:first-child [data-robotframework-id="scholars-term-saying"]
    Should Be Equal As Integers    ${n}    ${{ len($says) }}
    Element Should Contain    ${saying}    ${rows}[0][critic_name]
    Screenshot In Theme    light    scholars-term-light.png
    Screenshot In Theme    dark    scholars-term-dark.png
    [Teardown]    Execute Javascript    document.documentElement.dataset.theme = "light"

A Saying On A Topic Of The Sciences Cites Its Passage
    [Documentation]    The first scholar of «علوم الحديث»: his first saying cites its book, part and page as
    ...    /v1/topics/{topic}/sayings gives them; its card shows the saying («قول_عالم») marked and in view; a click
    ...    opens the book there in a new tab, marked.
    Show Fresh    /scholars/sciences
    ${scholars: list}=    Api Get    /v1/topics/scholars
    ${topics: list}=    Api Get    /v1/topics/scholars/${scholars}[0][scholar_id]
    ${said: list}=    Api Get    /v1/topics/${topics}[0][topic_node_id]/sayings?scholar=${scholars}[0][scholar_id]
    Wait Until Keyword Succeeds    10s    300 ms    Page Should Contain Element    css:[data-robotframework-id="scholars-row"]
    Click Element    css:[data-robotframework-id="scholars-row"]
    ${link: str}=    Reference Should Cite    ${ITEM}    ${said}[0][refs][0]
    Screenshot In Theme    light    scholars-topic-card-light.png
    Screenshot In Theme    dark    scholars-topic-card-dark.png
    Execute Javascript    document.documentElement.dataset.theme = "light"
    A Click On The Reference Opens A Tab At    ${link}    ${{ "#/node/%d/%d" % ($said[0]["refs"][0]["node_id"], $said[0]["refs"][0]["link_ids"][0]) }}
    Wait Until Element Is Visible    css:[data-robotframework-id="viewer-passage"]    timeout=10s


*** Keywords ***
Show Al-Daraqutni's Verdict On Abu Dawud 1
    [Documentation]    The verdicts of الدارقطني (scholar 12982) filtered to «والصحيح حديث المغيرة», Abu Dawud 1's row
    ...    with its reference in view.
    Show Fresh    /scholars/judgments
    Enter    scholars-filter    الدارقطني
    Wait Until Keyword Succeeds    2s    20 ms    Row Should Be Drawn    الدارقطني
    Click Element    xpath://a[@data-robotframework-id="scholars-row" and normalize-space()="الدارقطني"]
    Wait Until Keyword Succeeds    30s    500 ms    Page Should Contain Element    ${ITEM}
    Enter    scholars-row-filter    ${SAID}
    Wait Until Keyword Succeeds    20s    500 ms    Page Should Contain Element    ${REF}
    ${el: object}=    Get WebElement    ${REF}
    Execute Javascript    arguments[0].scrollIntoView({block: "center"});    ARGUMENTS    ${el}

Row Should Be Drawn
    [Documentation]    The scholar's row is on the screen: it is what stands at its middle. A row just found is in the page
    ...    a frame (11 to 25 ms) before it is drawn, and takes no click until then; nobody sees it sooner to click it, but
    ...    the driver is that quick. Once it is drawn the first click must do.
    [Arguments]    ${name: str}
    ${drawn: bool}=    Execute Javascript
    ...    const row = [...document.querySelectorAll('[data-robotframework-id="scholars-row"]')]
    ...    .find((a) => a.querySelector("span")?.textContent.replace(/\u200c/g, "").trim() === arguments[0]);
    ...    const r = row?.getBoundingClientRect();
    ...    return row !== undefined && row.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2));
    ...    ARGUMENTS    ${name}
    Should Be True    ${drawn}    the row of ${name} is not drawn

Reference Should Cite
    [Documentation]    Under the element (a locator), the reference to the route's reference (a SayRef) reads «book
    ...    part/page» in the suites' Latin digits; resting the pointer on it opens its card with that citation and the
    ...    passage marked in the card's view. Returns the reference's locator.
    [Arguments]    ${under: str}    ${r: dict}
    VAR    ${link: str}=    ${under} [data-robotframework-id="scholars-ref"][data-node="${r}[node_id]"]
    Wait Until Keyword Succeeds    20s    500 ms    Page Should Contain Element    ${link}
    ${shown: str}=    Get Text    ${link}
    Should Be Equal    ${shown}    ${r}[book_title] ${r}[part]/${r}[page]
    Reference Card Should Show    ${link}    ${shown}
    Wait Until Element Is Visible    ${CARD_PASSAGE}    timeout=10s
    Passage Should Be In The Card's View
    RETURN    ${link}
