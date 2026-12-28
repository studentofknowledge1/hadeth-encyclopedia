import { beforeEach, describe, expect, it, vi } from "vitest";
import { keepPlace, learnPages, loadRecent, openBook, pageIn, pageKept, placeIn, placeName, READS, recent, takeUp, textName } from "./readingPlace";
import { activePath, activeTab, goIn, openTab, resetTabs, setStateOf, showTab, tabs } from "./tabs";

const get = vi.fn();
vi.mock("./api", async (original) => ({ ...(await original<typeof import("./api")>()), get: (...a: unknown[]) => get(...a) }));

const book = { id: 1, title: "صحيح البخاري" };
const at = (id: number, line = 0) => ({ id, number: String(id), title: "", line });

describe("readingPlace", () => {
  beforeEach(() => {
    localStorage.removeItem("talib.recent");
    loadRecent();
    resetTabs("/books");
  });

  it("keeps a place in each book, the last read first, across a restart", () => {
    keepPlace(book, "place", at(3, 40));
    keepPlace({ id: 2, title: "صحيح مسلم" }, "place", at(9));
    keepPlace(book, "place", at(4, 12));
    recent.items = [];
    loadRecent();
    expect(recent.items.map((r) => [r.bookId, r.id, r.line])).toEqual([[1, 4, 12], [2, 9, 0]]);
  });

  it("reads what an older version kept, and nothing from what is damaged", () => {
    localStorage.setItem("talib.recent", JSON.stringify([{ id: 5, book: book.title, number: "5", title: "ط" }, null, { id: "x" }]));
    loadRecent();
    expect(recent.items).toHaveLength(1);
    expect(placeIn(book)?.id).toBe(5);
    keepPlace(book, "place", at(6));
    expect(recent.items).toHaveLength(1);
    for (const bad of ["{", "{}", "null"]) {
      localStorage.setItem("talib.recent", bad);
      loadRecent();
      expect(recent.items).toEqual([]);
    }
  });

  it("tells a place by its volume and page, by the page alone in a book without volumes", () => {
    const name = (part_num: number | null, page_num: number | null, last_part: number | null, number = ""): string =>
      placeName({ ...at(3), number, ...pageIn({ part_num, page_num, last_part }) });
    expect(name(5, 106, 13)).toBe("جزء 5، صفحة 106");
    expect(name(1, 30, 13)).toBe("جزء 1، صفحة 30");
    expect(name(1, 30, 1)).toBe("صفحة 30");
    expect(name(0, 30, 0)).toBe("صفحة 30");
    expect(name(null, 30, null)).toBe("صفحة 30");
    // no page: its number, or nothing
    expect(name(2, 0, 9, "7")).toBe("حديث 7");
    expect(name(2, null, 9)).toBe("");
    expect(textName({ ...at(3), number: "7", title: "باب" })).toBe("حديث 7 · باب");
    expect(textName({ ...at(3), number: "", title: "باب" })).toBe("باب");
  });

  it("learns the pages of the places an older version kept, once", async () => {
    const old = { id: 5, book: book.title, number: "5", title: "ط", also: { id: 6, number: "6", title: "ي" } };
    localStorage.setItem("talib.recent", JSON.stringify([old, { id: 9, book: "ب", number: "", title: "", part: null, page: null }]));
    loadRecent();
    get.mockImplementation((_: string, { id }: { id: number }) =>
      id === 5 ? Promise.resolve({ id, paragraph_id: id, part_num: 5, page_num: 106, last_part: 13 }) : Promise.reject(new Error("unread")));
    await learnPages();
    expect(get.mock.calls.map((c) => (c[1] as { id: number }).id)).toEqual([5, 6]);
    loadRecent();
    expect(placeIn(book)).toMatchObject({ id: 5, part: 5, page: 106 });
    expect(placeIn(book)?.also?.page).toBeUndefined();
    get.mockClear();
    get.mockResolvedValue({ id: 6, paragraph_id: 6, part_num: 1, page_num: 0, last_part: 13 });
    await learnPages();
    expect(get).toHaveBeenCalledTimes(1);
    expect(placeIn(book)?.also).toMatchObject({ part: null, page: null });
    await learnPages();
    expect(get).toHaveBeenCalledTimes(1);
  });

  it("tells a heading, which has no page, by the page of the first text under it", async () => {
    const heading = { id: 20, paragraph_id: 21, part_num: 0, page_num: 0, last_part: 13 };
    expect(pageKept(heading)).toEqual({});
    expect(pageKept({ ...heading, paragraph_id: null })).toEqual({ part: null, page: null });
    expect(pageKept({ ...heading, id: 21, part_num: 5, page_num: 7 })).toEqual({ part: 5, page: 7 });
    keepPlace(book, "place", { id: 20, number: "", title: "باب", ...pageKept(heading) });
    get.mockImplementation((_: string, { id }: { id: number }) => Promise.resolve(id === 20 ? heading : { ...heading, id: 21, part_num: 5, page_num: 7 }));
    await learnPages();
    expect(placeIn(book)).toMatchObject({ id: 20, part: 5, page: 7 });
  });

  it("keeps the second place beside the first until it reaches it", () => {
    keepPlace(book, "place", at(3));
    keepPlace(book, "also", at(80));
    keepPlace(book, "also", at(81));
    expect(placeIn(book)).toMatchObject({ id: 3, also: { id: 81 } });
    keepPlace(book, "also", at(3));
    expect(placeIn(book)?.also).toBeUndefined();
  });

  it("changes the two places over, and what the open tabs move with them", () => {
    keepPlace(book, "place", at(3, 5));
    keepPlace(book, "also", at(80, 6));
    setStateOf(activeTab().id, READS, { book: 1, slot: "also" });
    takeUp(book);
    expect(placeIn(book)).toMatchObject({ id: 80, line: 6, also: { id: 3, line: 5 } });
    expect(activeTab().view[0]?.[READS]).toEqual({ book: 1, slot: "place" });
  });

  it("goes to the tab the book is read in, and not to one that only shows a text of it", () => {
    keepPlace(book, "place", at(3));
    openTab("/node/80");
    showTab(0);
    openBook(book);
    expect(tabs.list).toHaveLength(3);
    const reading = activeTab().id;
    // a hit of the search in the book, in the same tab: the place is a step on
    goIn("/node/90");
    showTab(0);
    openBook(book);
    expect([tabs.list.length, tabs.active, activePath()]).toEqual([3, reading, "/node/3"]);
    showTab(0);
    openBook(book);
    expect([tabs.list.length, tabs.active, activeTab().stack.length]).toEqual([3, reading, 3]);
  });
});
