import { beforeEach, describe, expect, it } from "vitest";
import { back, forward, go, open, parseHash, rename, replace, route, section, show } from "./router";
import { activeTab, HOME, resetTabs, tabs } from "./tabs";

describe("parseHash", () => {
  it("defaults to the books screen", () => {
    expect(parseHash("")).toEqual({ name: "books", params: [] });
    expect(parseHash("#/")).toEqual({ name: "books", params: [] });
  });
  it("splits the name and the parameters and decodes them", () => {
    expect(parseHash("#/book/12")).toEqual({ name: "book", params: ["12"] });
    expect(parseHash("#/search/%D8%A7%D9%84%D8%B5%D9%84%D8%A7%D8%A9")).toEqual({ name: "search", params: ["الصلاة"] });
  });
});

describe("the router", () => {
  beforeEach(() => {
    resetTabs("/books");
    history.replaceState(null, "", "#/books");
  });

  it("changes the route once for a place, though the browser reports the hash again", async () => {
    const { watch, nextTick } = await import("vue");
    let changes = 0;
    const stop = watch(route, () => changes++);
    go("/takhreej/2554");
    await nextTick();
    window.dispatchEvent(new HashChangeEvent("hashchange"));
    await nextTick();
    expect(route.value).toEqual({ name: "takhreej", params: ["2554"] });
    expect(changes).toBe(1);
    stop();
  });

  it("keeps the address on the active tab's place", () => {
    go("/node/5");
    open("/narrator/9");
    expect(window.location.hash).toBe("#/narrator/9");
    expect(route.value).toEqual({ name: "narrator", params: ["9"] });
    show(HOME);
    expect(window.location.hash).toBe("#/node/5");
    replace("/node/6");
    expect(window.location.hash).toBe("#/node/6");
  });

  it("steps back and forward in the active tab", () => {
    go("/node/5");
    open("/narrator/9");
    back();
    expect(route.value.name).toBe("narrator");
    show(HOME);
    back();
    expect(window.location.hash).toBe("#/books");
    forward();
    expect(window.location.hash).toBe("#/node/5");
  });

  it("takes an address set from outside as a step of the active tab", async () => {
    open("/narrator/9");
    window.location.hash = "#/narrators";
    await new Promise((r) => setTimeout(r, 0));
    expect(tabs.list.map((t) => t.stack)).toEqual([["/books"], ["/narrator/9", "/narrators"]]);
  });

  it("goes where an address set from outside says, though the place shown is named before the webview tells of it", async () => {
    go("/search");
    const step = activeTab().view[activeTab().at] ?? {};
    window.location.hash = "#/narrators";
    // the answer of the search comes now, and names the step it was asked in
    rename(step, "/search/x");
    expect(window.location.hash).toBe("#/narrators");
    await new Promise((r) => setTimeout(r, 0));
    expect(tabs.list.map((t) => t.stack)).toEqual([["/books", "/search/x", "/narrators"]]);
    expect(route.value.name).toBe("narrators");
    // so for a book named after its first text
    go("/book/1");
    window.location.hash = "#/books";
    replace("/node/5");
    await new Promise((r) => setTimeout(r, 0));
    expect(activeTab().stack.slice(-2)).toEqual(["/node/5", "/books"]);
    // the name is the address when no other is asked
    replace("/statistics");
    expect(window.location.hash).toBe("#/statistics");
  });

  it("takes an empty address (the «#» of a link) for no place: the tab stays where it is", async () => {
    open("/narrator/9");
    window.location.hash = "#";
    await new Promise((r) => setTimeout(r, 0));
    expect(tabs.list.map((t) => t.stack)).toEqual([["/books"], ["/narrator/9"]]);
    expect(window.location.hash).toBe("#/narrator/9");
  });

  it("goes to a side-list screen in the tab already on it", () => {
    open("/settings");
    show(HOME);
    section("/settings");
    expect(tabs.list).toHaveLength(2);
    expect(window.location.hash).toBe("#/settings");
  });
});
