*** Settings ***
Documentation       GitHub stood in for in the window: the page's `fetch` answers the address of the releases with what
...                 a test gives, and counts the calls; every other address is fetched as before. It lasts until the
...                 page is loaded again.
Library             SeleniumLibrary
Library             libraries/Releases.py


*** Keywords ***
GitHub Answers
    [Documentation]    The releases given as JSON, or no answer at all for NONE.
    [Arguments]    ${releases: str}
    Execute Javascript
    ...    window.talibFetch ??= window.fetch;
    ...    window.talibAsked = 0;
    ...    window.fetch = (address, how) => {
    ...    if (!String(address).startsWith("https://api.github.com/")) return window.talibFetch(address, how);
    ...    window.talibAsked += 1;
    ...    if (arguments[0] === "NONE") return Promise.reject(new TypeError("Load failed"));
    ...    return Promise.resolve(new Response(arguments[0], { status: 200 }));
    ...    };
    ...    ARGUMENTS    ${releases}

GitHub Was Asked
    [Documentation]    How often the page has asked since the last answer was given.
    [Arguments]    ${times: int}
    ${asked: int}=    Execute Javascript    return window.talibAsked
    Should Be Equal As Integers    ${asked}    ${times}
