import { readFileSync } from "node:fs";
import { mount } from "@vue/test-utils";
import { nextTick, watch } from "vue";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { open, show } from "../router";
import { nameTab, resetTabs, tabs } from "../tabs";
import TabBar from "./TabBar.vue";

const id = (s: string): string => `[data-robotframework-id="${s}"]`;

describe("TabBar", () => {
  beforeEach(() => {
    resetTabs("/books");
    history.replaceState(null, "", "#/books");
  });

  it("draws a tablist, home first without a close button, each tab named after its place", async () => {
    nameTab("/narrator/9", "أبو هريرة");
    open("/narrator/9");
    open("/search/الصلاة");
    const w = mount(TabBar, { attachTo: document.body });
    expect(w.find('[role="tablist"]').exists()).toBe(true);
    const names = w.findAll('[role="tab"]');
    expect(names.map((n) => n.text())).toEqual(["كتب المتون", "أبو هريرة", "بحث: الصلاة"]);
    expect(names.map((n) => n.attributes("aria-selected"))).toEqual(["false", "false", "true"]);
    expect(w.find(id("tab-0-close")).exists()).toBe(false);
    expect(w.find(id("tab-1-close")).attributes("aria-label")).toBe("إغلاق أبو هريرة");
  });

  it("shows a tab on a click and moves the address with it", async () => {
    open("/narrator/9");
    const w = mount(TabBar);
    await w.find(id("tab-0-show")).trigger("click");
    expect(tabs.active).toBe(0);
    expect(window.location.hash).toBe("#/books");
  });

  it("closes a tab by its button or a middle click, the neighbour shown", async () => {
    open("/narrator/9");
    open("/narrator/10");
    const w = mount(TabBar, { attachTo: document.body });
    await w.find(id("tab-2-close")).trigger("click");
    expect(tabs.list).toHaveLength(2);
    expect(window.location.hash).toBe("#/narrator/9");
    await w.find(id("tab-1")).trigger("auxclick", { button: 1 });
    expect(tabs.list).toHaveLength(1);
    expect(window.location.hash).toBe("#/books");
  });

  it("closes all the tabs but home", async () => {
    open("/narrator/9");
    open("/narrator/10");
    const w = mount(TabBar);
    await w.find(id("tabs-close-all")).trigger("click");
    expect(tabs.list).toHaveLength(1);
  });

  it("brings the tab shown into the bar's view, when opened and when shown", async () => {
    const seen = vi.spyOn(Element.prototype, "scrollIntoView").mockClear();
    const w = mount(TabBar, { attachTo: document.body });
    open("/narrator/9");
    await nextTick();
    await nextTick();
    expect(seen.mock.contexts.at(-1)).toBe(w.find(id("tab-1")).element);
    await w.find(id("tab-0-show")).trigger("click");
    await nextTick();
    expect(seen.mock.contexts.at(-1)).toBe(w.find(id("tab-0")).element);
    expect(seen).toHaveBeenLastCalledWith({ block: "nearest", inline: "nearest" });
    // the close-all button is beside the tabs, outside the tablist that scrolls
    open("/narrator/10");
    await nextTick();
    expect(w.find('[role="tablist"]').find(id("tabs-close-all")).exists()).toBe(false);
    expect(w.find(id("tabs-close-all")).exists()).toBe(true);
    seen.mockRestore();
  });

  it("scrolls the tabs along the bar with a mouse wheel, only when they are wider than it", async () => {
    open("/narrator/9");
    const w = mount(TabBar, { attachTo: document.body });
    const bar = w.find('[role="tablist"]').element as HTMLElement;
    const turn = (deltaY: number, deltaX = 0): boolean => bar.dispatchEvent(new WheelEvent("wheel", { deltaY, deltaX, cancelable: true }));
    // jsdom lays nothing out: as wide as the bar, nothing to scroll and the wheel left alone
    expect(turn(100)).toBe(true);
    expect(bar.scrollLeft).toBe(0);
    Object.defineProperty(bar, "scrollWidth", { configurable: true, value: 900 });
    Object.defineProperty(bar, "clientWidth", { configurable: true, value: 300 });
    expect(turn(100)).toBe(false);
    expect(bar.scrollLeft).toBe(-100);
    expect(turn(40)).toBe(false);
    expect(bar.scrollLeft).toBe(-140);
    // a touchpad's sideways scroll is the browser's own
    expect(turn(0, 30)).toBe(true);
    expect(bar.scrollLeft).toBe(-140);
  });

  it("moves between the tabs with the arrows", async () => {
    open("/narrator/9");
    const w = mount(TabBar, { attachTo: document.body });
    await w.find(id("tab-1-show")).trigger("keydown", { key: "ArrowRight" });
    expect(tabs.active).toBe(0);
    await w.find(id("tab-0-show")).trigger("keydown", { key: "ArrowLeft" });
    expect(tabs.active).toBe(1);
  });

  describe("the focus", () => {
    /** The bar with what its tabs show under it, as in the app. */
    async function bar() {
      open("/narrator/9");
      open("/narrator/10");
      document.body.innerHTML = '<div id="tab-panel" tabindex="-1"><input id="box"></div><div id="bar"></div>';
      return mount(TabBar, { attachTo: "#bar" });
    }
    const settled = async () => { await nextTick(); await nextTick(); };
    /** What a pointer's press on a button does: the focus, then a click counted (a key's click counts 0). */
    async function press(w: Awaited<ReturnType<typeof bar>>, at: string, detail: number) {
      const el = w.find(id(at));
      (el.element as HTMLElement).focus();
      el.element.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail }));
      await settled();
      return document.activeElement?.id;
    }

    it("goes to what the tab shows after a click, on a tab, its close button or «إغلاق الكل»: the arrows are the text's", async () => {
      const w = await bar();
      expect(await press(w, "tab-1-show", 1)).toBe("tab-panel");
      expect(await press(w, "tab-1-show", 1)).toBe("tab-panel");
      expect(await press(w, "tab-2-close", 1)).toBe("tab-panel");
      open("/narrator/11");
      await settled();
      expect(await press(w, "tabs-close-all", 1)).toBe("tab-panel");
    });

    it("stays where a screen put it as it was shown (the box of the search)", async () => {
      const w = await bar();
      const stop = watch(() => tabs.active, () => document.getElementById("box")?.focus(), { flush: "post" });
      expect(await press(w, "tab-1-show", 1)).toBe("box");
      stop();
    });

    it("stays in the bar for one who came to it by the keyboard", async () => {
      const w = await bar();
      const shown = () => `tab-${tabs.active}`;
      expect(await press(w, "tab-1-show", 0)).toBe(shown());
      expect(await press(w, "tab-2-close", 0)).toBe(shown());
      // Ctrl+Tab meanwhile: the focus goes with the tab shown
      show(0);
      await settled();
      expect(document.activeElement?.id).toBe("tab-0");
    });

    it("is left alone by Ctrl+Tab when it is not in the bar", async () => {
      await bar();
      document.getElementById("tab-panel")?.focus();
      show(0);
      await settled();
      expect(document.activeElement?.id).toBe("tab-panel");
    });
  });

  it("shows its arrows only when the tabs are wider than the bar, each waiting at its end", async () => {
    open("/narrator/9");
    const w = mount(TabBar, { attachTo: document.body });
    expect(w.find(id("tabs-earlier")).exists()).toBe(false);
    expect(w.find(id("tabs-later")).exists()).toBe(false);
    const bar = w.find('[role="tablist"]').element as HTMLElement;
    Object.defineProperty(bar, "scrollWidth", { configurable: true, value: 900 });
    Object.defineProperty(bar, "clientWidth", { configurable: true, value: 300 });
    bar.dispatchEvent(new Event("scroll"));
    await nextTick();
    // the bar runs right to left: at its start (scrollLeft 0) nothing is before, the later tabs are to the left
    expect(w.find(id("tabs-earlier")).attributes("disabled")).toBeDefined();
    expect(w.find(id("tabs-later")).attributes("disabled")).toBeUndefined();
    // the arrows are beside the tabs, outside the tablist: they never cover a tab or its close button
    expect(w.find('[role="tablist"]').find(id("tabs-later")).exists()).toBe(false);
    bar.scrollLeft = -600;
    bar.dispatchEvent(new Event("scroll"));
    await nextTick();
    expect(w.find(id("tabs-earlier")).attributes("disabled")).toBeUndefined();
    expect(w.find(id("tabs-later")).attributes("disabled")).toBeDefined();
  });

  it("an arrow brings the tab cut at its end whole into view, with the tabs after it", async () => {
    for (const n of [9, 10, 11, 12]) open(`/narrator/${n}`);
    const w = mount(TabBar, { attachTo: document.body });
    const bar = w.find('[role="tablist"]').element as HTMLElement;
    Object.defineProperty(bar, "scrollWidth", { configurable: true, value: 1000 });
    Object.defineProperty(bar, "clientWidth", { configurable: true, value: 450 });
    const rect = (left: number, right: number) => ({ left, right, top: 0, bottom: 38, width: right - left, height: 38 }) as DOMRect;
    bar.getBoundingClientRect = () => rect(100, 550);
    // five tabs of 200 px from the right edge: 350–550 and 150–350 whole, −50–150 cut at the left, the rest past it
    w.findAll(".tab").forEach((t, i) => ((t.element as HTMLElement).getBoundingClientRect = () => rect(350 - 200 * i, 550 - 200 * i)));
    bar.dispatchEvent(new Event("scroll"));
    await nextTick();
    const by = vi.fn();
    bar.scrollBy = by as unknown as typeof bar.scrollBy;
    await w.find(id("tabs-later")).trigger("click");
    // the cut tab (−50–150) to the bar's right edge: 400 px to the left
    expect(by).toHaveBeenLastCalledWith({ left: -400, behavior: "smooth" });
    bar.scrollLeft = -200;
    bar.dispatchEvent(new Event("scroll"));
    await nextTick();
    bar.getBoundingClientRect = () => rect(100, 550);
    w.findAll(".tab").forEach((t, i) => ((t.element as HTMLElement).getBoundingClientRect = () => rect(550 - 200 * i, 750 - 200 * i)));
    await w.find(id("tabs-earlier")).trigger("click");
    // scrolled on, the first tab is out past the right edge (550–750), the second whole (350–550): the first to the
    // bar's left edge, 450 px to the right
    expect(by).toHaveBeenLastCalledWith({ left: 450, behavior: "smooth" });
  });

  it("closing a tab not shown leaves the bar where it is", async () => {
    open("/narrator/9");
    open("/narrator/10");
    show(0);
    const w = mount(TabBar, { attachTo: document.body });
    await nextTick();
    const seen = vi.spyOn(Element.prototype, "scrollIntoView").mockClear();
    const focus = vi.spyOn(HTMLElement.prototype, "focus").mockClear();
    await w.find(id("tab-2-close")).trigger("click");
    await nextTick();
    await nextTick();
    expect(tabs.list).toHaveLength(2);
    // the bar does not go back to the tab shown: the next close button is where the person's pointer is
    expect(seen).not.toHaveBeenCalled();
    expect(focus).toHaveBeenCalledWith({ preventScroll: true });
    seen.mockRestore();
    focus.mockRestore();
  });

  it("scrolls the tabs without a scrollbar over them", () => {
    // WebKitGTK draws its overlay scrollbar across the lower half of the tabs, and a click there scrolled the bar
    // instead of showing the tab (jsdom lays nothing out: the rule itself is read; search-ui.robot clicks such a tab)
    const style = readFileSync("src/screens/TabBar.vue", "utf8").split("<style")[1] ?? "";
    const rule = (style.match(/\n\.tabs \{([^}]*)\}/) as RegExpMatchArray)[1];
    expect(rule).toMatch(/overflow-x: auto;/);
    expect(rule).toMatch(/scrollbar-width: none;/);
  });
});
