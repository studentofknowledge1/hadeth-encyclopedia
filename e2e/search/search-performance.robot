*** Settings ***
Documentation       Performance: the search itself takes less than the limit, for every mode and combination. It is
...                 the search route's time in the router (`talib-cli post --timing`): the query and its first page, the
...                 first of a fresh searcher, without opening the index or the window's IPC (performance-ui.robot times
...                 those through the window).
Resource            ../resources/search.resource
Test Tags           performance


*** Variables ***
@{WORDS: str}        الصلاة    الله    رسول    قال    الجنة


*** Test Cases ***
Single Words Are Fast In Every Mode
    [Documentation]    Each of the four functions answers a common word in less than the limit.
    FOR    ${mode: str}    IN    exact    semiExact    stem    root
        FOR    ${word: str}    IN    @{WORDS}
            ${answer: dict}=    Search    ${mode}    ${word}
            Should Be True    ${answer}[search_ms] < ${SEARCH_LIMIT_MS}    ${mode} ${word}: ${answer}[search_ms] ms
        END
    END

Phrases And All Words Are Fast
    [Documentation]    A phrase and a search for all words answer in less than the limit.
    ${phrase: dict}=    Search    exact    يوم القيامة    phrase
    ${all: dict}=    Search    exact    أهل الجنة    all
    Should Be True    ${phrase}[search_ms] < ${SEARCH_LIMIT_MS}
    Should Be True    ${all}[search_ms] < ${SEARCH_LIMIT_MS}
