*** Settings ***
Documentation       Variables for the search suites (modes, performance).


*** Variables ***
${TALIB_CLI: str}               ${CURDIR}/../../target/release/talib-cli
${INDEX_DIR: str}               ${CURDIR}/../../data/index
${DDT_DIR: str}                 ${CURDIR}/../resources/data-driven-resources
${SEARCH_LIMIT_MS: float}       ${100.0}
${SEARCH_TIMEOUT: str}          10 min
