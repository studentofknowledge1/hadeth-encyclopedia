*** Settings ***
Documentation       UI: the digits in Ibn Hajar's and al-Dhahabi's words on a narrator are drawn in the app's digits, as
...                 the books' text is (the Arabic ٠١٢٣ by default), not the Latin of the data. The
...                 words are talib-cli's (/v1/narrators/{id}); a copy of them gives them as stored.
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /narrators
Suite Teardown      Close The App
Test Tags           ui    narrators


*** Test Cases ***
The Taqrib's Number And Al-Dhahabi's Dates Are In The Arabic Digits
    [Documentation]    حرملة بن إياس (1352): Ibn Hajar's «… [8102] …» reads «[٨١٠٢]», in his الطبقة too; يحيى القطان (6931):
    ...    al-Dhahabi's «ولد القطان 120 ، ومات 198» reads «١٢٠» and «١٩٨»; the stored words hold the Latin digits.
    ${harmala: dict}=    Api Get    /v1/narrators/1352
    Should Contain    ${harmala}[rank_ibn_hajar]    [8102]
    ${qattan: dict}=    Api Get    /v1/narrators/6931
    Should Contain    ${qattan}[rank_dhahabi]    ولد القطان 120 ، ومات 198
    Use Arabic Digits
    Show    /narrator/1352
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    narrator-rank-ibn-hajar    [٨١٠٢]
    Text Should Contain    narrator-tabaqa    [٨١٠٢]
    Capture Page Screenshot    narrator-rank-digits-1352.png
    Show    /narrator/6931
    Wait Until Keyword Succeeds    10s    200 ms    Text Should Contain    narrator-rank-dhahabi    ولد القطان ١٢٠ ، ومات ١٩٨
    Capture Page Screenshot    narrator-rank-digits-6931.png
    [Teardown]    Use Latin Digits
