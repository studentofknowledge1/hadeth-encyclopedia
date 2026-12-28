import { effectScope, nextTick } from "vue";
import { beforeEach, describe, expect, it } from "vitest";
import {
  activePath, activeTab, canBack, canForward, closeAll, closeTab, goIn, goSection, HOME, keepScroll, nameTab, openTab,
  MAX_STEPS, MAX_TABS, pathOf, replaceIn, resetTabs, scrollOf, showTab, step, tabState, tabs,
} from "./tabs";

const paths = (): string[] => tabs.list.map(pathOf);

describe("tabs", () => {
  beforeEach(() => resetTabs("/books"));

  it("start with the home tab alone, on the place given", () => {
    expect(tabs.list).toHaveLength(1);
    expect(tabs.active).toBe(HOME);
    expect(activePath()).toBe("/books");
  });

  it("open a place in a new tab and show it, the place left kept in its own", () => {
    goIn("/node/5");
    const id = openTab("/narrator/9");
    expect(tabs.active).toBe(id);
    expect(paths()).toEqual(["/node/5", "/narrator/9"]);
    expect(activeTab().stack).toEqual(["/narrator/9"]);
  });

  it("show the tab that already holds a place instead of opening another", () => {
    const id = openTab("/narrator/9");
    showTab(HOME);
    expect(openTab("#/narrator/9")).toBe(id);
    expect(tabs.active).toBe(id);
    expect(tabs.list).toHaveLength(2);
  });

  it("keep a history of their own: back and forward step in the active tab only", () => {
    goIn("/node/5");
    goIn("/node/6");
    openTab("/narrator/9");
    expect(canBack()).toBe(false);
    goIn("/narrators");
    step(-1);
    expect(activePath()).toBe("/narrator/9");
    expect(canForward()).toBe(true);
    showTab(HOME);
    step(-1);
    expect(activePath()).toBe("/node/5");
    step(1);
    expect(activePath()).toBe("/node/6");
    expect(canForward()).toBe(false);
  });

  it("drop the forward steps on a new step, and take the same place as none", () => {
    goIn("/node/5");
    goIn("/node/6");
    step(-1);
    goIn("/node/7");
    goIn("/node/7");
    expect(activeTab().stack).toEqual(["/books", "/node/5", "/node/7"]);
  });

  it("rename the step shown without a new one", () => {
    goIn("/book/2");
    replaceIn("/node/40");
    expect(activeTab().stack).toEqual(["/books", "/node/40"]);
  });

  it("go to a screen of the side list in the active tab, or show the tab already on it", () => {
    const a = openTab("/narrator/9");
    goSection("/narrators");
    expect(tabs.active).toBe(a);
    expect(paths()).toEqual(["/books", "/narrators"]);
    showTab(HOME);
    goSection("/narrators");
    expect(tabs.active).toBe(a);
  });

  it("close a tab: the shown one gives way to its neighbour; home never closes", () => {
    const a = openTab("/node/1");
    const b = openTab("/node/2");
    const c = openTab("/node/3");
    showTab(b);
    closeTab(b);
    expect(tabs.active).toBe(c);
    closeTab(c);
    expect(tabs.active).toBe(a);
    closeTab(a);
    expect(tabs.active).toBe(HOME);
    closeTab(HOME);
    expect(tabs.list).toHaveLength(1);
  });

  it("close a tab not shown, leaving the shown one", () => {
    const a = openTab("/node/1");
    const b = openTab("/node/2");
    closeTab(a);
    expect(tabs.active).toBe(b);
  });

  it("close all but home, which shows", () => {
    openTab("/node/1");
    openTab("/node/2");
    closeAll();
    expect(paths()).toEqual(["/books"]);
    expect(tabs.active).toBe(HOME);
  });

  it("keep the scroll of each step", () => {
    goIn("/node/5");
    keepScroll(300);
    goIn("/node/6");
    expect(scrollOf(activeTab())).toBe(0);
    step(-1);
    expect(scrollOf(activeTab())).toBe(300);
  });

  it("keep the names the screens give their places", () => {
    nameTab("#/narrator/9", " أبو هريرة ");
    nameTab("/narrator/10", "  ");
    expect(tabs.titles).toMatchObject({ "/narrator/9": "أبو هريرة" });
    expect(tabs.titles["/narrator/10"]).toBeUndefined();
  });

  it("keep what a screen chose in each tab, found again when the tab is shown again", async () => {
    goIn("/node/5");
    const pill = tabState("services.kind", "isnad");
    expect(pill.value).toBe("isnad");
    pill.value = "sharh";
    await nextTick();
    const other = openTab("/node/9");
    expect(tabState("services.kind", "isnad").value).toBe("isnad");
    showTab(HOME);
    // the hadith's screen built anew finds the pill chosen in its tab
    expect(tabState("services.kind", "isnad").value).toBe("sharh");
    showTab(other);
    expect(tabState("services.kind", "isnad").value).toBe("isnad");
  });

  it("keep a choice made just before the screen goes with its tab (an item opened in a new tab: the screen is unmounted before any flush)", () => {
    goIn("/search");
    const scope = effectScope();
    const opened = scope.run(() => tabState<number | null>("search.opened", null)) as { value: number | null };
    opened.value = 9;
    scope.stop();
    openTab("/node/9");
    showTab(HOME);
    expect(tabState("search.opened", null).value).toBe(9);
  });

  it("keep a choice at its step of the tab's history: a new step starts without it, a step back finds it", async () => {
    goIn("/books");
    const filter = tabState("books.filter", "");
    const tree = tabState<number[]>("viewer.opened", [], true);
    filter.value = "مسلم";
    tree.value = [7];
    await nextTick();
    goIn("/node/5");
    await nextTick();
    expect(filter.value).toBe("");
    // a choice carried from step to step (the contents tree's branches) is found on the new step
    expect(tree.value).toEqual([7]);
    step(-1);
    await nextTick();
    expect(filter.value).toBe("مسلم");
  });

  it("keep the last MAX_STEPS steps of a history, and a screen still follows the new step when the oldest drops", async () => {
    for (let n = 1; n < MAX_STEPS; n++) goIn(`/node/${n}`);
    expect(activeTab().stack).toHaveLength(MAX_STEPS);
    const filter = tabState("viewer.filter", "");
    filter.value = "x";
    await nextTick();
    goIn("/node/1000");
    await nextTick();
    const tab = activeTab();
    expect(tab.stack).toHaveLength(MAX_STEPS);
    expect([tab.scroll.length, tab.view.length]).toEqual([MAX_STEPS, MAX_STEPS]);
    expect(tab.stack[0]).toBe("/node/1");
    expect(activePath()).toBe("/node/1000");
    expect(filter.value).toBe("");
    step(-1);
    await nextTick();
    expect(filter.value).toBe("x");
  });

  it("close the tab shown least recently when one more than MAX_TABS would open; home stays", () => {
    goIn("/node/0");
    const first = openTab("/node/1");
    for (let n = 2; n < MAX_TABS; n++) openTab(`/node/${n}`);
    expect(tabs.list).toHaveLength(MAX_TABS);
    showTab(HOME);
    showTab(first);
    openTab("/node/99");
    expect(tabs.list).toHaveLength(MAX_TABS);
    expect(paths()).not.toContain("/node/2");
    expect(paths()).toEqual(expect.arrayContaining(["/node/0", "/node/1", "/node/99"]));
    expect(activePath()).toBe("/node/99");
  });

  it("forget the names of places no tab holds any more", () => {
    const id = openTab("/narrator/9");
    nameTab("/narrator/9", "أبو هريرة");
    nameTab("/books", "الكتب");
    closeTab(id);
    expect(tabs.titles).toEqual({ "/books": "الكتب" });
  });

  it("leads the old address of المواضيع, a section of المعاجم والفهارس once, to its screen", () => {
    resetTabs("/reference/subjects");
    expect(activePath()).toBe("/subjects");
    openTab("/reference/subjects/70");
    expect(activePath()).toBe("/subjects/70");
    expect(openTab("/reference/subjects")).toBe(0);
  });
});
