*** Settings ***
Documentation       Keywords of the trees of المعاجم والفهارس (ReferenceTree.vue).
Library             SeleniumLibrary


*** Keywords ***
The Tree Should Be Open At
    [Documentation]    The item of the tree is chosen, and in the tree's view.
    [Arguments]    ${id: int}
    Wait Until Keyword Succeeds    10s    200 ms    The Item Should Be In View    ${id}

The Item Should Be In View
    [Documentation]    The row of the item is the one chosen, whole in the tree's view now.
    [Arguments]    ${id: int}
    ${seen: bool}=    Execute Javascript
    ...    const tree = document.querySelector('[data-robotframework-id="reference-tree"]').getBoundingClientRect();
    ...    const row = document.querySelector('.tree-label[data-id="${id}"]');
    ...    if (row === null || !row.closest(".chosen")) return false;
    ...    const r = row.getBoundingClientRect();
    ...    return r.height > 0 && r.top >= tree.top - 1 && r.bottom <= tree.bottom + 1;
    Should Be True    ${seen}
