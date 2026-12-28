*** Settings ***
Documentation       SIT: the shipped data. talib-cli pack makes it from data/ (content.db without its SQL indexes,
...                 the search index, zstd), talib-cli build does what the app's first start does, and the
...                 built content.db still holds every row of every table (about ten minutes).
Resource            ../resources/content-db.resource
Suite Setup         Pack And Build
Test Tags           sit    slow


*** Variables ***
${PACKED: str}      ${OUTPUT DIR}/packed
${BUILT: str}       ${OUTPUT DIR}/built


*** Test Cases ***
The Packed Data Is Smaller Than The Source
    [Documentation]    content.db.zst is less than half of content.db; the manifest lists the indexes taken out.
    ${source: int}=    Get File Size    ${DATA_DIR}/content.db
    ${size: int}=    Get File Size    ${PACKED}/content.db.zst
    Should Be True    ${size} * 2 < ${source}    packed ${size} of ${source} bytes
    ${manifest: dict}=    Read Json    ${PACKED}/manifest.json
    Should Not Be Empty    ${manifest}[content][indexes]

The Build Marks The Data Built
    [Documentation]    built.json is the shipped manifest, and nothing of the build's work folder is left.
    ${mark: str}=    Get File    ${BUILT}/built.json
    ${manifest: str}=    Get File    ${PACKED}/manifest.json
    Should Be Equal    ${mark}    ${manifest}
    Directory Should Not Exist    ${BUILT}/.building

The Manifest Records The Sums Of The Built Files
    [Documentation]    pack built its output once and recorded every built file's size and xxHash3-128 (content.db,
    ...    each index file, dict.bin too); talib-cli build compared its own with them (it fails on a difference), and
    ...    pack's own build folder is gone.
    ${manifest: dict}=    Read Json    ${PACKED}/manifest.json
    ${names: list}=    Evaluate    [f["name"] for f in $manifest["built"]]
    Should Be Equal    ${names}[0]    content.db
    Should Contain    ${names}    index/dict.bin
    ${size: int}=    Get File Size    ${BUILT}/content.db
    Should Be Equal As Integers    ${manifest}[built][0][bytes]    ${size}
    Directory Should Not Exist    ${PACKED}/.pack-build

The Built Index Files Equal The Source
    [Documentation]    Every file of the search index comes back byte for byte.
    ${files: list}=    List Files In Directory    ${DATA_DIR}/index
    FOR    ${name: str}    IN    @{files}
        ${a: str}=    Sha256 Of    ${DATA_DIR}/index/${name}
        ${b: str}=    Sha256 Of    ${BUILT}/index/${name}
        Should Be Equal    ${a}    ${b}    index/${name} differs
    END

The Built Content Db Holds Every Row Of The Source
    [Documentation]    The built content.db is whole, its markup index as rebuilt from the texts, and each of its tables
    ...    (the 73 of the schema, _meta and _dict) has the rows of the source's.
    ${source: str}=    Content Db Path
    ${result: object}=    Run Talib    check    --db    ${BUILT}/content.db    --against    ${source}
    Should Be Equal As Integers    ${result.rc}    0    ${result.stdout}${result.stderr}
    Should Contain    ${result.stdout}    75/75 tables equal


*** Keywords ***
Pack And Build
    [Documentation]    Pack data/ into the output folder, then build it into another.
    ${db: str}=    Content Db Path
    Empty Folder    ${PACKED}
    Empty Folder    ${BUILT}
    ${result: object}=    Run Talib    pack    --db    ${db}    --index    ${DATA_DIR}/index    --out    ${PACKED}
    ...    --level    3
    Should Be Equal As Integers    ${result.rc}    0    ${result.stdout}${result.stderr}
    ${result: object}=    Run Talib    build    --packed    ${PACKED}    --out    ${BUILT}
    Should Be Equal As Integers    ${result.rc}    0    ${result.stdout}${result.stderr}
