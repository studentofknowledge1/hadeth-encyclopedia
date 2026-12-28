*** Settings ***
Documentation       The greeting of the first start and of an app without its content.
Library             SeleniumLibrary


*** Keywords ***
The Greeting Should Be Over The Name
    [Documentation]    The two texts, each on a line of its own, the greeting first.
    Wait Until Element Is Visible    css:[data-robotframework-id="greeting"]    20s
    Element Text Should Be    css:[data-robotframework-id="greeting"]    السلام عليكم ورحمة الله
    Element Text Should Be    css:[data-robotframework-id="greeting-app"]    موسوعة طالب الحديث
    ${under: bool}=    Execute Javascript
    ...    const at = (id) => document.querySelector('[data-robotframework-id="' + id + '"]').getBoundingClientRect();
    ...    return at("greeting").bottom <= at("greeting-app").top;
    Should Be True    ${under}
