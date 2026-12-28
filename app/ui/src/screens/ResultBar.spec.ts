import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { activeTab, openTab, resetTabs, tabs } from "../tabs";
import { followResults } from "../results";
import { byId } from "../test-helpers";
import ResultBar from "./ResultBar.vue";

const key = (k: string, more: KeyboardEventInit = {}): void => {
  window.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, ...more }));
};

describe("ResultBar", () => {
  beforeEach(() => resetTabs("/search/صلاة"));

  it("is not there in a tab that follows no results, or for a text that is not one of them", () => {
    openTab("/node/5");
    expect(mount(ResultBar, { props: { node: 5 } }).find(byId("viewer-results")).exists()).toBe(false);
    followResults({ ids: { 0: 7 }, total: 1, size: 20, from: 0, place: "/search" });
    expect(mount(ResultBar, { props: { node: 5 } }).find(byId("viewer-results")).exists()).toBe(false);
  });

  it("says the result's place, and goes to the next and the previous in the same tab, reading their page", async () => {
    const more = vi.fn(async (offset: number) => [offset + 100, offset + 101]);
    openTab("/node/101");
    const tab = activeTab();
    followResults({ ids: { 0: 100, 1: 101 }, total: 3, size: 2, from: 0, place: "/search", more });
    const w = mount(ResultBar, { props: { node: 101 } });
    expect(w.get(byId("results-position")).text()).toBe("النتيجة 2 من 3");
    expect(w.get(byId("results-next")).attributes("title")).toBe("النتيجة التالية (Alt+↓)");
    expect(w.get(byId("results-previous")).attributes("title")).toBe("النتيجة السابقة (Alt+↑)");
    await w.get(byId("results-next")).trigger("click");
    await flushPromises();
    expect(more).toHaveBeenCalledWith(2);
    // a new step of the hit's tab: Back finds the result before
    expect(tab.stack).toEqual(["/node/101", "/node/102"]);
    await w.setProps({ node: 102 });
    expect(w.get(byId("results-next")).attributes("disabled")).toBeDefined();
    key("ArrowUp", { altKey: true });
    await flushPromises();
    expect(tab.stack.at(-1)).toBe("/node/101");
    w.unmount();
  });

  it("counts the tier the result is in, and goes on into the next one", async () => {
    openTab("/node/101");
    const tiers = [{ tier: "phrase" as const, count: 2, start: 0 }, { tier: "some" as const, count: 9, start: 2 }];
    followResults({ ids: { 0: 100, 1: 101, 2: 102 }, total: 11, size: 20, from: 0, place: "/search", tiers });
    const w = mount(ResultBar, { props: { node: 101 } });
    expect(w.get(byId("results-position")).text()).toBe("النتيجة 2 من 2 بهذا اللفظ");
    await w.get(byId("results-next")).trigger("click");
    await flushPromises();
    expect(activeTab().stack.at(-1)).toBe("/node/102");
    await w.setProps({ node: 102 });
    expect(w.get(byId("results-position")).text()).toBe("النتيجة 1 من 9 فيها بعض الكلمات");
    w.unmount();
  });

  it("goes back to the list's tab, and leaves the keys typed in a box alone", async () => {
    openTab("/node/100");
    followResults({ ids: { 0: 100, 1: 101 }, total: 2, size: 20, from: 0, place: "/search" });
    const w = mount(ResultBar, { props: { node: 100 }, attachTo: document.body });
    const box = document.createElement("input");
    document.body.append(box);
    box.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowDown", altKey: true, bubbles: true }));
    await flushPromises();
    expect(activeTab().stack).toEqual(["/node/100"]);
    await w.get(byId("results-list")).trigger("click");
    expect(tabs.active).toBe(0);
    box.remove();
    w.unmount();
  });

  it("shows the list in its own tab when the list is there (the reader's search in its book)", async () => {
    const tab = openTab("/node/100");
    const back = vi.fn();
    followResults({ ids: { 0: 100 }, total: 1, size: 20, from: tab, place: "/book/1", back }, tab);
    const w = mount(ResultBar, { props: { node: 100 } });
    await w.get(byId("results-list")).trigger("click");
    expect(back).toHaveBeenCalledOnce();
    expect(tabs.active).toBe(tab);
    w.unmount();
  });
});
