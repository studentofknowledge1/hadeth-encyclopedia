import { describe, expect, it } from "vitest";
import { heldBy, treeOrder } from "./categories";

const c = (id: number, parent_id: number | null) => ({ id, parent_id, name: String(id) });

describe("categories", () => {
  it("lists each category after its parent, siblings in the order they were made", () => {
    const cats = [c(1, null), c(2, null), c(3, 2), c(4, 1), c(5, 3), c(6, null)];
    expect(treeOrder(cats).map((p) => [p.cat.id, p.depth])).toEqual([
      [1, 0],
      [4, 1],
      [2, 0],
      [3, 1],
      [5, 2],
      [6, 0],
    ]);
  });

  it("puts one whose parent is missing at the top and lists a cycle once", () => {
    expect(treeOrder([c(1, 99), c(2, 1)]).map((p) => [p.cat.id, p.depth])).toEqual([
      [1, 0],
      [2, 1],
    ]);
    const cycle = treeOrder([c(1, 2), c(2, 1), c(3, null)]);
    expect(cycle.map((p) => p.cat.id).sort()).toEqual([1, 2, 3]);
    expect(cycle[0]?.cat.id).toBe(3);
  });

  it("gives the category and every one under it", () => {
    const cats = [c(1, null), c(2, 1), c(3, 2), c(4, null), c(5, 4)];
    expect([...heldBy(cats, 1)].sort()).toEqual([1, 2, 3]);
    expect([...heldBy(cats, 3)]).toEqual([3]);
    expect([...heldBy([c(1, 2), c(2, 1)], 1)].sort()).toEqual([1, 2]);
  });
});
