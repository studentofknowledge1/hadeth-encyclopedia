import { beforeEach, describe, expect, it, vi } from "vitest";
import { filterBy } from "./arabic";
import { forgetSubjects, subjectEntries, subjectList, subjectWay, topicCounts, topics, topicTree, topicWay } from "./subjects";

const call = vi.fn();
vi.mock("./api", async (original) => ({ ...(await original<typeof import("./api")>()), get: (...a: unknown[]) => call(...a) }));

const row = (id: number, title: string, parent_id: number) => ({ id, title, parent_id });

describe("subjects", () => {
  beforeEach(() => {
    call.mockReset();
    forgetSubjects();
  });

  it("lists the topics in the tree's order, each with the topics above it but the root", () => {
    // the rows come a level at a time, as the API gives them
    const got = subjectEntries([
      row(1, "الحديث الشريف", 0),
      row(2, "كتاب العلم", 1),
      row(68, "العقيدة", 1),
      row(9, "النهي عن كتمان العلم", 2),
      row(70, "الإيمان", 68),
      row(12, "تبليغ العلم", 2),
    ]);
    expect(got.map((s) => [s.id, s.title, s.path])).toEqual([
      [2, "كتاب العلم", []],
      [9, "النهي عن كتمان العلم", ["كتاب العلم"]],
      [12, "تبليغ العلم", ["كتاب العلم"]],
      [68, "العقيدة", []],
      [70, "الإيمان", ["العقيدة"]],
    ]);
  });

  it("keeps a topic whose parent is missing, and does not walk a cycle", () => {
    const got = subjectEntries([row(1, "الجذر", 0), row(5, "يتيم", 77), row(6, "أ", 7), row(7, "ب", 6), row(3, "", 1)]);
    expect(got.map((s) => s.id).sort()).toEqual([3, 5, 6, 7]);
    expect(got.find((s) => s.id === 3)?.title).toBe("#3");
  });

  it("reads the topics once, and finds them by their titles, what was typed first", async () => {
    call.mockResolvedValue([row(1, "الحديث الشريف", 0), row(2, "كتاب العلم", 1), row(9, "فضل العلم والعلماء", 2), row(10, "العلم", 2)]);
    const [a, b] = await Promise.all([subjectList(), subjectList()]);
    expect(a).toBe(b);
    expect(call).toHaveBeenCalledTimes(1);
    expect(call).toHaveBeenCalledWith("/v1/subjects");
    expect(filterBy(a, "العلم").map((s) => s.id)).toEqual([10, 2, 9]);
  });

  it("reads them again after a failed read", async () => {
    call.mockRejectedValueOnce(new Error("x")).mockResolvedValue([row(1, "الجذر", 0), row(2, "أ", 1)]);
    await expect(subjectList()).rejects.toThrow("x");
    expect((await subjectList()).items).toHaveLength(1);
  });

  it("gives the way down to a topic from the root, the rows read once for it and for the list", async () => {
    call.mockResolvedValue([row(1, "الحديث الشريف", 0), row(68, "العقيدة", 1), row(70, "الإيمان", 68), row(6, "أ", 7), row(7, "ب", 6)]);
    await subjectList();
    expect((await subjectWay(70)).map((t) => t.id)).toEqual([1, 68, 70]);
    expect(await subjectWay(999)).toEqual([]);
    // a cycle ends
    expect((await subjectWay(6)).map((t) => t.id)).toEqual([7, 6]);
    expect(call).toHaveBeenCalledTimes(1);
  });

  it("makes a tree of them, each level in the order of the rows, and gives the way under the root", () => {
    const tree = topicTree([row(1, "الحديث الشريف", 0), row(2, "كتاب العلم", 1), row(68, "العقيدة", 1), row(70, "", 68), row(6, "أ", 7), row(7, "ب", 6), row(5, "يتيم", 77)]);
    if (tree === null) throw new Error("no tree");
    expect(tree.root.under.map((t) => t.title)).toEqual(["كتاب العلم", "العقيدة"]);
    expect(topicWay(tree, 70).map((t) => t.title)).toEqual(["العقيدة", "#70"]);
    // the root is the page itself; a topic in a cycle, without its parent or unknown has no place in the tree
    for (const id of [1, 6, 5, 999, NaN]) expect(topicWay(tree, id)).toEqual([]);
    expect(topicTree([])).toBeNull();
  });

  it("asks how many texts each topic has once", async () => {
    call.mockImplementation((path: string, params: { id?: number } = {}) =>
      Promise.resolve(path === "/v1/subjects" ? [row(1, "الحديث الشريف", 0), row(2, "كتاب العلم", 1), row(68, "العقيدة", 1)] : { texts: (params.id ?? 0) * 10 }),
    );
    const top = (await topics())?.root.under ?? [];
    expect([...(await topicCounts(top))]).toEqual([[2, 20], [68, 680]]);
    await topicCounts(top);
    expect(call.mock.calls.filter(([p]) => p === "/v1/subjects/{id}/count")).toHaveLength(2);
  });
});
