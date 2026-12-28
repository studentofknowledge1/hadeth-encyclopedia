import { describe, expect, it } from "vitest";
import type { ChainTree } from "./chaintree";
import { NO_VERDICT } from "./grade";
import { authorBeside, groupsOf, matnTree, type Stem } from "./matntree";
import type { Narration } from "./takhreej";

const n = (id: number, groups = [1]): Narration => ({
  id, book_id: 1, title: "كتاب", author: "فلان", author_death_year: 200, cited_as: "كتابه", number: String(id), part: 1, page: id, groups, same_words: true,
});
const node = (narrator: number, parent: number | null, ends: number[] = [], own = false) => ({ narrator, parent, chains: 1, ends, own, cut: null });
/** 1 → 2 → (3 → 4: 20, 21) (5: 10, the hadith's own → 6: 30) (7: 20 again) */
const tree: ChainTree = {
  hadiths: 5, chains: 5,
  nodes: [node(1, null, [], true), node(2, 0, [], true), node(3, 1), node(4, 2, [20, 21]), node(5, 1, [10], true), node(6, 4, [30]), node(7, 1, [20])],
  narrators: [1, 2, 3, 4, 5, 6, 7].map((id) => ({ id, name: `ر${id}`, short_name: null, rank_ibn_hajar: null, rank_dhahabi: null, tabaqa: null, death_year: null, grade: NO_VERDICT })),
  ends: [],
};
const shape = (s: Stem): unknown => [s.nodes, s.depth, s.rows.map((r) => r.hadith), s.stems.map(shape)];

describe("matnTree", () => {
  it("draws every narration once whole, the hadith's own branch first, and those without a chain last", () => {
    const t = matnTree(tree, [n(10), n(20), n(21), n(30), n(40)]);
    expect(t.stems.map(shape)).toEqual([
      [[0, 1], 0, [], [
        [[4], 2, [10], [[[5], 3, [30], []]]],
        [[2, 3], 2, [20, 21], []],
        [[6], 2, [20], []],
      ]],
    ]);
    expect(t.rows.map((r) => [r.hadith, r.again])).toEqual([[10, false], [30, false], [20, false], [21, false], [20, true], [40, false]]);
    expect(t.without.map((r) => r.hadith)).toEqual([40]);
    expect(t.rows[1]?.path).toEqual([0, 1, 4, 5]);
    expect(t.levels).toBe(4);
    expect(new Set(t.rows.map((r) => r.key)).size).toBe(6);
  });

  it("leaves out the narrators who lead to none of the narrations asked", () => {
    const t = matnTree(tree, [n(30)]);
    expect(t.stems.map(shape)).toEqual([[[0, 1, 4, 5], 0, [30], []]]);
  });

  it("draws the narrations of a hadith whose chains could not be read", () => {
    expect(matnTree(null, [n(10), n(20)])).toMatchObject({ stems: [], levels: 0, without: [{ hadith: 10 }, { hadith: 20 }] });
  });
});

it("counts the groups the narrations are of, the largest first", () => {
  expect(groupsOf([n(1, [7, 8]), n(2, [8]), n(3, [])])).toEqual([{ id: 8, count: 2 }, { id: 7, count: 1 }]);
});

it("names the author beside a title that does not", () => {
  const of = (title: string, author: string | null) => authorBeside({ title, author });
  expect(of("المنتقى", "ابن الجارود")).toBe("ابن الجارود");
  expect(of("صحيح البخاري", "البخاري")).toBeNull();
  expect(of("سنن أبي داود", "أبو داود")).toBeNull();
  expect(of("المراسيل لأبي داود", "أبو داود")).toBeNull();
  expect(of("كتاب", null)).toBeNull();
});
