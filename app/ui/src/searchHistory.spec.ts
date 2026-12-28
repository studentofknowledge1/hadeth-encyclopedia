import { beforeEach, describe, expect, it } from "vitest";
import { forgetSearches, keepSearch, pastSearches } from "./searchHistory";

const s = (text: string, mode = "exact" as const) => ({ text, mode, combine: "any" as const, misspell: false });

describe("searchHistory", () => {
  beforeEach(() => forgetSearches());

  it("keeps the phrases searched, the last first, each once with its options, eight at most", () => {
    keepSearch(s("الصلاة"));
    keepSearch(s("الزكاة"));
    keepSearch(s("الصلاة"));
    expect(pastSearches.items.map((x) => x.text)).toEqual(["الصلاة", "الزكاة"]);
    // the same words by another matching are another search
    keepSearch(s("الصلاة", "root" as never));
    expect(pastSearches.items).toHaveLength(3);
    for (let i = 0; i < 10; i++) keepSearch(s(`كلمة ${i}`));
    expect(pastSearches.items).toHaveLength(8);
    expect(pastSearches.items[0]?.text).toBe("كلمة 9");
  });

  it("keeps them in the webview's storage, from one start to the next; spaces around a phrase are not kept, nor an empty one", () => {
    keepSearch(s("  إنما الأعمال  "));
    keepSearch(s("   "));
    expect(JSON.parse(localStorage.getItem("talib.searches") ?? "[]")).toEqual([s("إنما الأعمال")]);
  });
  it("keeps a search's topics and narrators with its phrase, a search of topics or narrators alone too", () => {
    const topic = { id: 7, title: "الصلاة", only: false };
    const narrator = { id: 1352, name: "يحيى القطان" };
    keepSearch({ ...s("الوضوء"), topics: [topic], narrators: [narrator] });
    keepSearch({ ...s(""), topics: [topic] });
    // the same phrase with other topics, or with none, is another search
    keepSearch(s("الوضوء"));
    keepSearch({ ...s("الوضوء"), topics: [{ ...topic, only: true }], narrators: [narrator] });
    keepSearch({ ...s("الوضوء"), topics: [topic], narrators: [narrator] });
    expect(pastSearches.items).toHaveLength(4);
    expect(pastSearches.items[0]).toEqual({ ...s("الوضوء"), topics: [topic], narrators: [narrator] });
    expect(pastSearches.items[3]).toEqual({ ...s(""), topics: [topic] });
    // nothing to search is not kept
    keepSearch({ ...s(" "), topics: [], narrators: [] });
    expect(pastSearches.items).toHaveLength(4);
  });

  it("keeps the other phrases, and where the search was made", () => {
    keepSearch({ ...s("الصلاة"), also: ["الزكاة"], scope: "sahihs" });
    keepSearch({ ...s("الصلاة"), also: ["الزكاة"], book: { id: 2, title: "صحيح مسلم" } });
    keepSearch({ ...s("الصلاة"), also: [], scope: null });
    // another phrase alone is a search too
    keepSearch({ ...s(""), also: ["الزكاة"], scope: null });
    expect(pastSearches.items).toEqual([
      { ...s(""), also: ["الزكاة"], scope: null },
      { ...s("الصلاة"), scope: null },
      { ...s("الصلاة"), also: ["الزكاة"], book: { id: 2, title: "صحيح مسلم" } },
      { ...s("الصلاة"), also: ["الزكاة"], scope: "sahihs" },
    ]);
    // the same asked again is there once
    keepSearch({ ...s("الصلاة"), also: ["الزكاة"], scope: "sahihs" });
    expect(pastSearches.items).toHaveLength(4);
  });

  it("reads the searches kept before topics and narrators were (a phrase and its options), and drops what it cannot read", async () => {
    const { vi } = await import("vitest");
    localStorage.setItem("talib.searches", JSON.stringify([s("قديم"), { text: 3 }, null, { ...s("x"), topics: "y" }, { ...s("x"), also: [3] }, { ...s("x"), scope: "none" }]));
    vi.resetModules();
    const again = await import("./searchHistory");
    expect(again.pastSearches.items).toEqual([s("قديم")]);
    // kept again with no topics, it is the same search as before
    again.keepSearch({ ...s("قديم"), topics: [], narrators: [] });
    expect(again.pastSearches.items).toHaveLength(1);
  });
});
