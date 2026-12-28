*** Settings ***
Documentation       UI: every text fits the box it is drawn in, as shell/ui/fits-ui.robot, on the screens of one hadith: the
...                 reader, its services, its dialogs, the chain tree, and the cards that open on a name and on a
...                 reference. The green ground of a matn ran out of its column on every line, 8 px and 16 (a matn
...                 within a matn), and the card of a reference scrolled sideways.
Resource            ../../resources/fits.resource
Suite Setup         Open The App With Long Names
Suite Teardown      Close The App With Its User Data
Test Tags           ui    hadith    fits


*** Variables ***
# a hadith of the most services (15), and one of the medicine and the proverbs
${SERVED: str}          37953
${PROVERB: str}         116
# البخاري 2435: its commentary refers to فتح الباري 5/106
${EXPLAINED: str}       3942


*** Test Cases ***
The Reader With Its Contents, And The Comments On A Text
    Show    /node/122877
    Wait For    viewer-content
    The Screen Should Fit
    Show The Contents
    The Screen Should Fit

The Services Of A Hadith
    Show    /node/${SERVED}
    Wait For    viewer-content
    @{services}=    Execute Javascript
    ...    return [...document.querySelectorAll('[role=tab][data-robotframework-id^="services-"]')]
    ...    .map((t) => t.dataset.robotframeworkId)
    FOR    ${service}    IN    @{services}
        Press    ${service}
        The Screen Should Fit
    END

The Commentary, The Medicine And The Proverbs
    Show    /node/${PROVERB}
    FOR    ${service}    IN    sharh    medicine    proverbs
        Press    services-${service}
        The Screen Should Fit
    END
    # a text open under its line
    Press    services-sharh
    Press    services-commentary
    Wait For    services-text
    The Screen Should Fit

The Card Of A Reference And The Card Of A Narrator
    [Documentation]    A card is placed for the window it opens in: looked at in each window on its own.
    FOR    ${width}    ${height}    IN    1024    600    1920    1080
        Set Window Size    ${width}    ${height}
        Show Fresh    /node/${EXPLAINED}
        Press    services-sharh
        Wait For    services-text-ref
        Rest On    css:[data-robotframework-id="services-text-ref"]    reference-card-text
        The Card Should Fit
        Show Fresh    /node/6983
        Wait For    viewer-content
        Rest On    css:.text .who    narrator-card
        The Card Should Fit
    END
    [Teardown]    Set Window Size    1280    800

The Dialogs Of The Reader
    Show Fresh    /node/6983
    Show The Contents
    Press    viewer-about
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    viewer-comment
    Wait For    comments-category-pick
    The Screen Should Fit
    Press Keys    None    ESCAPE
    Press    top-report
    The Screen Should Fit
    Press Keys    None    ESCAPE

The Chain Tree And A Narrator's Card In It
    Show    /chains/5
    Wait For    chain-tree-madar
    The Screen Should Fit
    Click Element    css:.pill.madar
    Wait For    chain-tree-card
    The Screen Should Fit


*** Keywords ***
Rest On
    [Documentation]    The pointer rests on an element until its card opens.
    [Arguments]    ${locator: str}    ${card: str}
    Scroll Element Into View    ${locator}
    Mouse Over    ${locator}
    Wait For    ${card}
    Wait Until The Page Is Still

The Card Should Fit
    [Documentation]    The card open fits, with what is under it, in every font at the normal size.
    FOR    ${font}    IN    Noto Naskh    Amiri    Kitab    Nazli
        ${found}=    Faults Of The Screen    ${font}
        Should Be Empty    ${found}
    END
