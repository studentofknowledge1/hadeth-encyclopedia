import { beforeEach, describe, expect, it, vi } from "vitest";
const post = vi.hoisted(() => vi.fn());
vi.mock("./api", () => ({ post }));
import { forgetMarks, linkMarks, putMarks, readMarks, searchedBy, type Searched, splitMarks, withoutMarks } from "./marks";
import type { Ask } from "./searchState";

const words = (text: string): Searched => ({ label: text, words: { mode: "root", combine: "any", text } });

describe("marks", () => {
  beforeEach(() => {
    forgetMarks();
    post.mockReset().mockImplementation((_: string, q: { nodes: number[] }) =>
      Promise.resolve(q.nodes.map((n) => ({ node_id: n, marks: [{ start: n, end: n + 1, word: 0 }] }))));
  });

  it("reads each text's marks once a search, the card's and the reader's from the list's", async () => {
    const list = await readMarks(words("كتب"), [1, 2]);
    expect(list(2, "")).toEqual([{ start: 2, end: 3, word: 0 }]);
    expect(list(9, "")).toEqual([]);
    await readMarks(words("كتب"), [2, 3]);
    await readMarks(words("قرأ"), [2]);
    expect(post.mock.calls.map(([path, q]) => [path, q.text, q.nodes])).toEqual([
      ["/v1/search/marks", "كتب", [1, 2]],
      ["/v1/search/marks", "كتب", [3]],
      ["/v1/search/marks", "قرأ", [2]],
    ]);
  });

  it("shows the texts without marks when they cannot be read, and asks again", async () => {
    post.mockRejectedValueOnce(new Error("x"));
    expect((await readMarks(words("كتب"), [1]))(1, "")).toEqual([]);
    expect((await readMarks(words("كتب"), [1]))(1, "")).toHaveLength(1);
    expect((await readMarks(null, [1]))(1, "")).toEqual([]);
  });

  it("marks what a search was asked, its other conditions of words too, and nothing for a topic alone", () => {
    const body = { mode: "stem", combine: "all", misspell: true, text: "أ", book_ids: [3], extra: [{ mode: "exact", combine: "any", text: "ب" }], subjects: [{ id: 1 }] };
    expect(searchedBy({ body, words: ["أ", "ب"] } as unknown as Ask)).toEqual({
      label: "أ ب",
      words: { mode: "stem", combine: "all", misspell: true, text: "أ", book_ids: [3], extra: body.extra },
    });
    expect(searchedBy({ body: { ...body, text: "" }, words: [] } as unknown as Ask)).toBeNull();
    expect(searchedBy(null)).toBeNull();
  });

  it("marks the words of a link of the markup where the tag carries it", () => {
    const text = '<راوي ربط="5">أبو <علم ربط="7">بكر</علم>، </راوي>عن <راوي ربط="51 7">عمر &quot;</راوي> <راوي ربط="5"/>قال';
    const at = (tag: string, id: number) => linkMarks(text, tag, id).map((m) => text.slice(m.start, m.end));
    expect(at("راوي", 5)).toEqual(["أبو", "بكر"]);
    expect(at("راوي", 7)).toEqual(["عمر"]);
    expect(at("علم", 5)).toEqual([]);
  });

  it("carries the marks through a text as characters it takes off again", () => {
    const text = "قال كتب، ثم كاتب";
    const marked = putMarks(text, [{ start: 4, end: 7, word: 0 }, { start: 12, end: 16, word: 3 }]);
    expect(splitMarks(marked)).toEqual([{ text: "قال " }, { text: "كتب", word: 0 }, { text: "، ثم " }, { text: "كاتب", word: 3 }]);
    expect(withoutMarks(marked)).toBe(text);
    expect(splitMarks(text)).toEqual([{ text }]);
    expect(splitMarks("")).toEqual([]);
  });
});
