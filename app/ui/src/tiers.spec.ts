import { describe, expect, it } from "vitest";
import { headingAt, placeInTiers, tierRuns } from "./tiers";

const tiers = (phrase: number, all: number, some: number) =>
  [{ tier: "phrase" as const, count: phrase }, { tier: "all" as const, count: all }, { tier: "some" as const, count: some }];

describe("tiers", () => {
  it("places each tier with hits in the list", () => {
    expect(tierRuns(tiers(13, 0, 50), "أحب الأسماء")).toEqual([
      { tier: "phrase", count: 13, start: 0 },
      { tier: "some", count: 50, start: 13 },
    ]);
    expect(tierRuns(tiers(13, 0, 0), "الأسماء؟ ")).toEqual([]);
    expect(tierRuns(undefined, "أحب الأسماء")).toEqual([]);
  });

  it("heads a tier where it begins, and at the top of a page", () => {
    const runs = tierRuns(tiers(13, 4, 50), "أحب الأسماء");
    const names = [0, 1, 13, 16, 17, 20].map((at) => headingAt(runs, at, at === 20)?.tier);
    expect(names).toEqual(["phrase", undefined, "all", undefined, "some", "some"]);
    expect(headingAt(runs, 67, true)).toBeUndefined();
  });

  it("says a result's place in its tier", () => {
    const runs = tierRuns(tiers(13, 4, 50), "أحب الأسماء");
    expect(placeInTiers(runs, 0)).toEqual({ at: 0, of: 13, label: "بهذا اللفظ" });
    expect(placeInTiers(runs, 13)).toEqual({ at: 0, of: 4, label: "فيها كل الكلمات" });
    expect(placeInTiers(runs, 66)).toEqual({ at: 49, of: 50, label: "فيها بعض الكلمات" });
    expect(placeInTiers([], 3)).toBeUndefined();
    expect(placeInTiers(undefined, 3)).toBeUndefined();
  });
});
