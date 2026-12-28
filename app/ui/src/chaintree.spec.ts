import { describe, expect, it } from "vitest";
import { below, type ChainTree, initiallyOpen, lineUp, madars, place, shownName, allOpen } from "./chaintree";

/** Two Companions; the first's chains run single to node 2 (the madār), then spread to three students:
 *  0 ─ 1 ─ 2 ┬ 3 ─ 4 (end 10)
 *            ├ 5 (end 11)
 *            └ 6 ─ 7 (end 12)
 *  8 ─ 9 (end 13)
 */
function tree(): ChainTree {
  const n = (narrator: number, parent: number | null, chains: number, ends: number[] = [], own = false) => ({
    narrator,
    parent,
    chains,
    ends,
    own,
    cut: null,
  });
  return {
    hadiths: 4,
    chains: 5,
    nodes: [
      n(100, null, 4, [], true),
      n(101, 0, 4, [], true),
      n(102, 1, 4, [], true),
      n(103, 2, 2, [], true),
      n(104, 3, 2, [10], true),
      n(105, 2, 1, [11]),
      n(106, 2, 1),
      n(107, 6, 1, [12]),
      n(200, null, 1),
      n(201, 8, 1, [13]),
    ],
    narrators: [],
    ends: [],
  };
}

describe("the chain tree", () => {
  it("finds the madār where the single line spreads", () => {
    expect([...madars(tree())]).toEqual([2]);
    // a Companion with fewer than three chains has none
    const t = tree();
    t.nodes[0]!.chains = 2;
    expect(madars(t).size).toBe(0);
  });

  it("places the ends one per row and a parent between its first and last child", () => {
    const { placed, rows, depth } = place(tree(), allOpen(tree()));
    expect(rows).toBe(4);
    expect(depth).toBe(5);
    const row = Object.fromEntries(placed.map((p) => [p.i, p.row]));
    expect(row[4]).toBe(0);
    expect(row[5]).toBe(1);
    expect(row[7]).toBe(2);
    expect(row[2]).toBe(1);
    expect(row[0]).toBe(1);
    expect(row[9]).toBe(3);
  });

  it("shows a closed node as an end of its own, its students hidden", () => {
    const open = allOpen(tree());
    open.delete(2);
    const { placed, rows } = place(tree(), open);
    expect(placed.map((p) => p.i)).toEqual([0, 1, 2, 8, 9]);
    expect(rows).toBe(2);
    expect(placed.find((p) => p.i === 2)).toMatchObject({ open: false, kids: 3 });
  });

  it("opens at first down to the madār's students, and further while the ends fit", () => {
    expect([...initiallyOpen(tree(), 1)].sort()).toEqual([0, 1, 2, 8]);
    // a node with no student is never in the open set
    expect(initiallyOpen(tree(), 40)).toEqual(allOpen(tree()));
  });

  it("lights a chain up to the Companion and the branch under a narrator", () => {
    expect([...lineUp(tree(), 7)].sort()).toEqual([0, 1, 2, 6, 7]);
    expect([...below(tree(), 2)].sort()).toEqual([2, 3, 4, 5, 6, 7]);
  });

  it("names a narrator by the short name, else the name to its first comma", () => {
    const n = (name: string | null, short_name: string | null) => ({
      id: 1,
      name,
      short_name,
      rank_ibn_hajar: null,
      rank_dhahabi: null,
      tabaqa: null,
      death_year: null,
      grade: { grade: "none" as const, rank: null, by: null, from: null },
    });
    expect(shownName(n("سفيان بن عيينة بن أبي عمران : ميمون", "سفيان بن عيينة"))).toBe("سفيان بن عيينة");
    expect(shownName(n("مسدد بن مسرهد ، ويقال : اسمه عبد الملك", null))).toBe("مسدد بن مسرهد");
    expect(shownName(undefined)).toBe("راوٍ");
  });
});
