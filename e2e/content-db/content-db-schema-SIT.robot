*** Settings ***
Documentation       SIT: the schema of content.db and its pragmas equal the golden files.
Resource            ../resources/content-db.resource
Test Tags           sit


*** Test Cases ***
Schema Equals The Golden File
    [Documentation]    The CREATE statements of content.db equal files-to-compare/content-db/schema.txt.
    ${db: str}=    Content Db Path
    ${dump: str}=    Schema Dump    ${db}
    ${golden: str}=    Get File    ${GOLDEN_DIR}/schema.txt    encoding=UTF-8
    Should Be Equal    ${dump}    ${golden}

Pragmas Equal The Golden File
    [Documentation]    integrity_check, foreign_key_check, page size, encoding and schema version equal pragma.txt.
    ${db: str}=    Content Db Path
    ${report: str}=    Pragma Report    ${db}
    ${golden: str}=    Get File    ${GOLDEN_DIR}/pragma.txt    encoding=UTF-8
    Should Be Equal    ${report}    ${golden}
