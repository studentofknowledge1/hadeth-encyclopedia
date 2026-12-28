*** Settings ***
Documentation       UI: «ذُكر في المتن» on a narrator's page holds only the hadiths that mention him in what they tell, not
...                 those that name him in a second chain, a follow-up or for a saying of his own, and
...                 shows of each the words round his name.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Setup          Show Fresh    /narrators
Test Tags           ui    narrators


*** Test Cases ***
A Man Of A Second Chain Is Not Mentioned
    [Documentation]    The user's own case: همام بن منبه (6737) had البخاري 2055 and 3633 (nodes 3333, 5691) under «ذُكر في
    ...    المتن», where the text says «وقال همام، عن أبي هريرة…» after the hadith. The API keeps them, as another
    ...    chain; his page has his narrations and no such tab.
    ${named}=    Api Get    /v1/narrators/6737/mentions
    Should Be Empty    ${named}[mentioned]
    ${others}=    Evaluate    {o["node_id"]: o["kind"] for o in $named["others"]}
    Should Be Equal    ${others}[${3333}]    other_chain
    Should Be Equal    ${others}[${5691}]    other_chain
    Page Should Have No Mentions    6737

A Man Of The Story Is Listed With The Words Round His Name
    [Documentation]    بلال (1004) is spoken of and acts in every hadith listed. Of أبو بكر's buying him (node 58569) the
    ...    list shows «اشترى بلالا», his name marked, and each row marks a name of his.
    ${named}=    Api Get    /v1/narrators/1004/mentions
    ${nodes}=    Evaluate    [m["node_id"] for m in $named["mentioned"]]
    Should Contain    ${nodes}    ${58569}
    Show    /narrator/1004
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Hold    ${{ len($nodes) }}
    Press    narrator-tab-mentions
    Wait Until Keyword Succeeds    10s    300 ms    Listed Should Be    ${nodes}
    ${rows}=    Rows Shown
    Should Match Regexp    ${rows}[58569][text]    اشترى بلالا
    FOR    ${node}    IN    @{nodes}
        Should Not Be Empty    ${{ $rows[str($node)]["marked"] }}    the row of ${node} marks no name
    END

The Tab Counts What It Lists, Page After Page
    [Documentation]    عمر (4677) is mentioned in more hadiths than a page holds: the tab's number, the list's total and
    ...    the pages under it say the same, and the last page holds the rest.
    ${named}=    Api Get    /v1/narrators/4677/mentions
    ${nodes}=    Evaluate    [m["node_id"] for m in $named["mentioned"]]
    ${total}=    Get Length    ${nodes}
    Should Be True    ${total} > 100
    Show    /narrator/4677
    Wait Until Keyword Succeeds    10s    300 ms    Tab Should Hold    ${total}
    Press    narrator-tab-mentions
    Wait Until Keyword Succeeds    10s    300 ms    Listed Should Be    ${nodes}[:20]
    Element Attribute Value Should Be    css:[data-robotframework-id="narrator-mentions"] [data-robotframework-id="nodes-total"]
    ...    data-value    ${total}
    ${last}=    Evaluate    (${total} - 1) // 20 + 1
    Click Element    css:[data-robotframework-id="narrator-mentions"] [data-page="${last}"]
    Wait Until Keyword Succeeds    10s    300 ms    Listed Should Be    ${nodes}[${{ ($last - 1) * 20 }}:]

A Transmitter Of A Book And An Unknown Man Have No Such Tab
    [Documentation]    عبد الرزاق (3447) had 1,222 hadiths there, those of his own book, whose text opens with his name;
    ...    «راو موضع إبهام» (2) stands for men who are not known, and nothing mentions him.
    [Template]    Page Should Have No Mentions
    3447
    2


*** Keywords ***
Page Should Have No Mentions
    [Documentation]    The narrator's page, when its lists are read, has no tab «ذُكر في المتن».
    [Arguments]    ${narrator: int}
    Show    /narrator/${narrator}
    ${n}=    Api Get    /v1/narrators/${narrator}
    Wait For    narrator-tab-books
    Wait Until Page Contains    ${n}[name]    timeout=10s
    # the tab comes with its list, after the page: long enough for the slowest (0.1 s)
    Sleep    1500 ms
    Page Should Not Contain Element    css:[data-robotframework-id="narrator-tab-mentions"]

Tab Should Hold
    [Documentation]    The tab «ذُكر في المتن» shows the number.
    [Arguments]    ${expected: int}
    ${text: str}=    Text Of    narrator-tab-mentions
    Should Start With    ${text}    ذُكر في المتن
    Should Be Equal As Strings    ${{ "".join(str(int(c)) for c in $text if c.isdigit()) }}    ${expected}

Rows Shown
    [Documentation]    Each row of the list by its node: the words shown (no harakat) and those marked.
    ${rows}=    Execute Javascript
    ...    const plain = (e) => e.textContent.replace(/[\\u064B-\\u0652\\u0670\\u0640]/g, '');
    ...    return Object.fromEntries([...document.querySelectorAll('[data-robotframework-id="narrator-mentions"] [data-robotframework-id="nodes-item"]')]
    ...    .map((a) => [a.getAttribute('href').split('/').pop(), {
    ...    text: plain(a.querySelector('.snippet')), marked: [...a.querySelectorAll('mark')].map(plain)}]));
    RETURN    ${rows}

Listed Should Be
    [Documentation]    The rows link to these nodes, in this order.
    [Arguments]    ${nodes: list}
    ${links: list}=    Execute Javascript
    ...    return [...document.querySelectorAll('[data-robotframework-id="narrator-mentions"] [data-robotframework-id="nodes-item"]')]
    ...    .map((a) => Number(a.getAttribute('href').split('/').pop()));
    Lists Should Be Equal    ${links}    ${nodes}
