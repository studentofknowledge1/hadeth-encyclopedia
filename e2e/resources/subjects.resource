*** Settings ***
Documentation       Keywords of المواضيع (SubjectsScreen.vue): the cards of the main topics, the columns of the levels
...                 under them, and the line of the way over the texts.
Library             SeleniumLibrary
Resource            ui.resource


*** Variables ***
${CARD: str}        css:[data-robotframework-id="subjects-card-open"]
${UNDER: str}       css:[data-robotframework-id="subjects-card-under"]
${TOPIC: str}       css:[data-robotframework-id="subjects-item"]
${PART: str}        css:[data-robotframework-id="subjects-path-part"]


*** Keywords ***
Open The Card Of
    [Documentation]    A click on the card of a main topic.
    [Arguments]    ${id: int}
    Wait Until Element Is Visible    ${CARD}\[data-id="${id}"]    10s
    Click Element    ${CARD}\[data-id="${id}"]
    The Columns Should Be Open At    ${id}

Open The Topic
    [Documentation]    A click on a topic in the columns.
    [Arguments]    ${id: int}
    Click Element    ${TOPIC}\[data-id="${id}"]
    The Columns Should Be Open At    ${id}

The Columns Should Be Open At
    [Documentation]    The topic is the one shown, whole in its column's view and in the strip's, and so is each topic
    ...    of its way in its column; the line under the columns ends with it.
    [Arguments]    ${id: int}
    Wait Until Keyword Succeeds    10s    100 ms    The Topic Should Be In View    ${id}

The Topic Should Be In View
    [Documentation]    As The Columns Should Be Open At, now.
    [Arguments]    ${id: int}
    ${seen: str}=    Execute Javascript
    ...    const strip = document.querySelector('[data-robotframework-id="subjects-columns"]');
    ...    if (strip === null) return "no columns";
    ...    const at = strip.querySelector('.here');
    ...    if (at === null || at.dataset.id !== "${id}") return "shown: " + (at && at.dataset.id);
    ...    const s = strip.getBoundingClientRect();
    ...    const r = at.getBoundingClientRect();
    ...    if (r.left < s.left - 1 || r.right > s.right + 1) return "out of the strip";
    ...    for (const on of strip.querySelectorAll(".on")) {
    ...    const c = on.closest(".column").getBoundingClientRect();
    ...    const o = on.getBoundingClientRect();
    ...    if (o.height === 0 || o.top < c.top - 1 || o.bottom > c.bottom + 1) return "out of view: " + on.innerText;
    ...    }
    ...    const title = document.querySelector('[data-robotframework-id="subjects-title"]');
    ...    return title.dataset.id === "${id}" ? "" : "title: " + title.innerText;
    Should Be Empty    ${seen}

The Way Should Be
    [Documentation]    The topics of the way, by their numbers: marked in the columns from right to left, and the parts
    ...    of the line, its title the last.
    [Arguments]    @{ids: int}
    ${way: list}=    Execute Javascript
    ...    const of = (css) => [...document.querySelectorAll(css)].map((e) => Number(e.dataset.id));
    ...    return [of('[data-robotframework-id="subjects-columns"] .on'),
    ...    of('[data-robotframework-id="subjects-path-part"], [data-robotframework-id="subjects-title"]')];
    Should Be Equal    ${way}[0]    ${ids}
    Should Be Equal    ${way}[1]    ${ids}

Texts Should Be Those Of
    [Documentation]    As many texts are listed as the topic has, with those under it.
    [Arguments]    ${id: int}
    ${texts: list}=    Api Get    /v1/subjects/${id}/hits
    Wait Until Keyword Succeeds    10s    200 ms    Number Should Be    nodes-total    ${{ len($texts) }}

The Page Should Not Scroll Sideways
    [Documentation]    Neither the page nor the content is wider than its room.
    ${over: int}=    Execute Javascript
    ...    const c = document.querySelector('[data-robotframework-id="tab-panel"]');
    ...    const d = document.documentElement;
    ...    return Math.max(c.scrollWidth - c.clientWidth, d.scrollWidth - d.clientWidth);
    Should Be True    ${over} <= 0
