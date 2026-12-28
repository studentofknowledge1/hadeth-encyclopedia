import { beforeEach, describe, expect, it } from "vitest";
import { DEFAULT_OPTIONS, keepOptions, optionsOpen, readOpen, readOptions, unusual } from "./searchOptions";
import { forgetSearches, pastSearches } from "./searchHistory";

describe("searchOptions", () => {
  beforeEach(() => localStorage.clear());

  it("reads the options kept at the last start, the defaults when none or a damaged record", () => {
    expect(readOptions()).toEqual(DEFAULT_OPTIONS);
    keepOptions({ mode: "root", combine: "all", misspell: true, scope: 4, under: false });
    expect(readOptions()).toEqual({ mode: "root", combine: "all", misspell: true, scope: 4, under: false });
    localStorage.setItem("talib.searchOptions", "{not json");
    expect(readOptions()).toEqual(DEFAULT_OPTIONS);
    // a value the screen does not know is its default; the others are kept
    keepOptions({ mode: "exact", combine: "nearest", misspell: true, scope: "sahihs", under: true });
    expect(readOptions().scope).toBe("sahihs");
    localStorage.setItem("talib.searchOptions", JSON.stringify({ mode: "fuzzy", combine: "phrase", scope: "x" }));
    expect(readOptions()).toEqual({ ...DEFAULT_OPTIONS, combine: "phrase" });
  });

  it("gives the new default to the old one untouched, and keeps what was chosen, then or since", () => {
    const old = { mode: "exact", combine: "any", misspell: false, scope: 4, under: false };
    const read = (o: object) => {
      localStorage.setItem("talib.searchOptions", JSON.stringify(o));
      return readOptions();
    };
    expect(read(old)).toEqual({ mode: "exact", combine: "nearest", misspell: true, scope: 4, under: false });
    for (const chosen of [{ mode: "root" }, { combine: "all" }, { misspell: true }]) {
      expect(read({ ...old, ...chosen })).toEqual({ ...old, ...chosen });
    }
    keepOptions({ mode: "exact", combine: "any", misspell: false, scope: null, under: true });
    expect(readOptions()).toEqual({ mode: "exact", combine: "any", misspell: false, scope: null, under: true });
  });

  it("keeps «خيارات» as it was left, open at first only for who used what is in it", () => {
    forgetSearches();
    expect(readOpen()).toBe(false);
    keepOptions({ ...DEFAULT_OPTIONS });
    optionsOpen.value = true;
    keepOptions({ ...DEFAULT_OPTIONS });
    expect(readOpen()).toBe(true);
    optionsOpen.value = false;
    keepOptions({ ...DEFAULT_OPTIONS, mode: "root" });
    expect(readOpen()).toBe(false);
    // a record of a version without «خيارات»
    const before = (o: object) => localStorage.setItem("talib.searchOptions", JSON.stringify({ ...DEFAULT_OPTIONS, v: 2, ...o }));
    before({});
    expect(readOpen()).toBe(false);
    before({ mode: "root" });
    expect(readOpen()).toBe(true);
    before({ under: false });
    expect(readOpen()).toBe(true);
    before({});
    pastSearches.items = [{ text: "الصلاة", mode: "exact", combine: "nearest", misspell: true, excluded: [{ text: "الزكاة", any: false }] }];
    expect(readOpen()).toBe(true);
    forgetSearches();
  });

  it("names the options that are not the usual ones", () => {
    expect(unusual(DEFAULT_OPTIONS)).toEqual([]);
    expect(unusual({ mode: "root", combine: "phrase", misspell: false }).map((o) => o.label)).toEqual([
      "المطابقة: الجذر", "الكلمات: عبارة", "دون تجاوز الأخطاء الإملائية",
    ]);
  });
});
