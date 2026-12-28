import { beforeEach, describe, expect, it, vi } from "vitest";
import { activeTab, goIn, openTab, resetTabs, tabs } from "./tabs";
import { followResults, positionOf, resultAt, trailOf } from "./results";

describe("results", () => {
  beforeEach(() => resetTabs("/search"));

  it("follows a list's results from the tab of a hit opened from it, by the hit's place in the list", async () => {
    const seen = vi.fn();
    openTab("/node/12");
    followResults({ ids: { 0: 11, 1: 12, 2: 13 }, total: 3, size: 3, from: 0, place: "/search", seen });
    const trail = trailOf(activeTab().id);
    expect(trail).toBeDefined();
    expect(positionOf(trail!, 12)).toBe(1);
    expect(positionOf(trail!, 99)).toBe(-1);
    expect(await resultAt(trail!, 2)).toBe(13);
    expect(await resultAt(trail!, 3)).toBeUndefined();
    expect(await resultAt(trail!, -1)).toBeUndefined();
    expect(seen).toHaveBeenCalledWith(2, 13);
    // a step in the same tab keeps the trail; the list's own tab has none
    goIn("/node/13");
    expect(trailOf(activeTab().id)).toBe(trail);
    expect(trailOf(0)).toBeUndefined();
  });

  it("reads the page holding a result not read yet", async () => {
    const more = vi.fn(async (offset: number) => [offset + 100, offset + 101]);
    openTab("/node/100");
    followResults({ ids: { 0: 100, 1: 101 }, total: 5, size: 2, from: 0, place: "/search", more });
    const trail = trailOf(tabs.active)!;
    expect(await resultAt(trail, 3)).toBe(103);
    expect(more).toHaveBeenCalledWith(2);
    expect(positionOf(trail, 102)).toBe(2);
    // read once
    expect(await resultAt(trail, 2)).toBe(102);
    expect(more).toHaveBeenCalledTimes(1);
  });
});
