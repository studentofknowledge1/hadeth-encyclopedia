*** Settings ***
Documentation       Keywords of the texts' paragraphs (app/ui/src/prose.ts): those the source marks, and those shown,
...                 taken from what a selection of the whole text copies.
Resource            ui.resource


*** Keywords ***
Paragraphs Of The Source
    [Documentation]    The text cut where the source ends a paragraph, its markup left out: the letters of each
    ...    paragraph that has any.
    [Arguments]    ${content: str}
    ${parts: list}=    Evaluate    __import__("re").split("<نه */>", $content)
    ${parts: list}=    Evaluate    [__import__("html").unescape(__import__("re").sub("<[^>]*>", "", p)) for p in $parts]
    RETURN    ${{ [x for x in ("".join(c for c in p if c.isalpha()) for p in $parts) if x] }}

Paragraphs Copied From
    [Documentation]    The nth text of the selector selected whole and copied (the copy is taken from its event, not put
    ...    on the desktop's clipboard): the letters of each of its lines.
    [Arguments]    ${selector: str}    ${n: int}=0
    ${copied: str}=    Execute Javascript
    ...    getSelection().selectAllChildren(document.querySelectorAll(arguments[0])[arguments[1]]);
    ...    const e = new ClipboardEvent("copy", { clipboardData: new DataTransfer(), bubbles: true, cancelable: true });
    ...    document.dispatchEvent(e);
    ...    const text = e.clipboardData.getData("text/plain") || getSelection().toString();
    ...    getSelection().removeAllRanges();
    ...    return text;
    ...    ARGUMENTS    ${selector}    ${n}
    RETURN    ${{ [x for x in ("".join(c for c in p if c.isalpha()) for p in $copied.splitlines()) if x] }}
