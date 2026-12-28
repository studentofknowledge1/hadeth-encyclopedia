import { describe, expect, it } from "vitest";
import { openPath, type Branch } from "./tree";

const b = (id: number, is_leaf = false): Branch => ({ item: { id, is_leaf }, label: String(id), open: false });

describe("openPath", () => {
  it("opens the branches down the path, fetching each level once", async () => {
    const roots = [b(1), b(2)];
    const fetched: number[] = [];
    const fetch = async (x: Branch) => {
      fetched.push(x.item.id);
      return x.item.id === 2 ? [b(20), b(21)] : x.item.id === 21 ? [b(210, true)] : [];
    };
    const last = await openPath(roots, [2, 21], fetch);
    expect(last?.item.id).toBe(21);
    expect(roots[1]?.open).toBe(true);
    expect(roots[1]?.children?.[1]?.open).toBe(true);
    expect(roots[0]?.open).toBe(false);
    await openPath(roots, [2, 21], fetch);
    expect(fetched).toEqual([2, 21]);
  });

  it("stops where the path leaves the tree", async () => {
    const roots = [b(1)];
    expect(await openPath(roots, [9, 1], async () => [])).toBeUndefined();
    expect(roots[0]?.open).toBe(false);
  });
});
