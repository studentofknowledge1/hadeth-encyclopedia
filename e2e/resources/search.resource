*** Settings ***
Documentation       Keywords for the search suites: the index, and the search route through talib-cli post.
Library             DateTime
Library             OperatingSystem
Library             Process
Library             libraries/SearchCli.py
Resource            ../variables/search.resource
Resource            content-db.resource


*** Keywords ***
Index Path
    [Documentation]    The index to query (TALIB_INDEX_DIR or data/index); skips if there is none.
    VAR    ${default: str}=    ${INDEX_DIR}
    ${path: str}=    Env Or    TALIB_INDEX_DIR    ${default}
    Skip If    not os.path.exists($path + '/manifest.json')    No search index (see TALIB_INDEX_DIR).
    RETURN    ${path}

Database Path
    [Documentation]    The content.db the index rows refer to: see Content Db Path.
    ${path: str}=    Content Db Path
    RETURN    ${path}

Search
    [Documentation]    The search route through talib-cli post: the total (count), the ids and books of the first
    ...    `limit` hits (all of them, page after page, when the limit is larger than a page), and the router's time for
    ...    the first page (search_ms). `--misspell` among the extra arguments asks for the misspellings too.
    [Arguments]    ${mode: str}    ${text: str}    ${combine: str}=any    @{extra: str}    ${limit: int}=5
    ${index: str}=    Index Path
    ${db: str}=    Database Path
    VAR    ${misspell: bool}=    ${{ "--misspell" in $extra }}
    ${seconds: float}=    Convert Time    ${SEARCH_TIMEOUT}
    ${answer: dict}=    Search Route    ${TALIB_CLI}    ${db}    ${index}    ${mode}    ${text}    ${combine}
    ...    ${misspell}    ${limit}    ${seconds}
    RETURN    ${answer}

Engine Total In Book
    [Documentation]    The total of the search route in one book through talib-cli (a service book read in its texts).
    [Arguments]    ${mode: str}    ${text: str}    ${book: int}
    ${index: str}=    Index Path
    ${db: str}=    Database Path
    ${seconds: float}=    Convert Time    ${SEARCH_TIMEOUT}
    ${answer: dict}=    Search Route    ${TALIB_CLI}    ${db}    ${index}    ${mode}    ${text}    any
    ...    ${False}    ${1}    ${seconds}    ${book}
    RETURN    ${answer}[count]

Total Of
    [Documentation]    The total of the search route through talib-cli for the words, in one mode, misspellings
    ...    forgiven as in the app, with more of the route's fields (extra, exclude, subjects) when given.
    [Arguments]    ${mode: str}    ${text: str}    ${combine: str}=any    &{more: Any}
    ${index: str}=    Index Path
    ${db: str}=    Database Path
    VAR    ${query: dict}=    ${{ {"mode": $mode, "combine": $combine, "misspell": True, "text": $text, **$more} }}
    ${total: int}=    Search Count    ${TALIB_CLI}    ${db}    ${index}    ${query}
    RETURN    ${total}
