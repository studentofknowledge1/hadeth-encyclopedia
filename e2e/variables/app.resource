*** Settings ***
Documentation       Variables for starting the app under test through tauri-driver.


*** Variables ***
${APP_BINARY: str}          ${CURDIR}/../../target/release/talib-app
${DRIVER_URL: str}          http://127.0.0.1:4444
${ROOT_ELEMENT_ID: str}     app-shell-root
