*** Settings ***
Documentation       Variables for the content.db suites (schema, row counts, the packed data).


*** Variables ***
${TALIB_CLI: str}               ${CURDIR}/../../target/release/talib-cli
${DATA_DIR: str}                ${CURDIR}/../../data
${FILES_DIR: str}               ${CURDIR}/../resources/files-to-compare
${GOLDEN_DIR: str}              ${FILES_DIR}/content-db
${DDT_DIR: str}                 ${CURDIR}/../resources/data-driven-resources
${CLI_TIMEOUT: str}             40 min
