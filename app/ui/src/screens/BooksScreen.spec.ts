import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen } from "../test-helpers";
import { keepPlace, loadRecent, recent } from "../readingPlace";
import { resetTabs, tabs } from "../tabs";
import BooksScreen from "./BooksScreen.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const books = [
  { book_id: 1, title: "صحيح البخاري", category_name: "الصحاح", author_short_name: "البخاري", author_death_year: 256 },
  { book_id: 2, title: "صحيح مسلم", category_name: "الصحاح", author_short_name: "مسلم", author_death_year: 261 },
];

describe("BooksScreen", () => {
  beforeEach(() => {
    get.mockReset();
    get.mockResolvedValue(books);
    localStorage.removeItem("talib.recent");
    loadRecent();
    resetTabs("/books");
  });

  it("lists the hadith books under the root 2", async () => {
    const w = await mountScreen(BooksScreen);
    expect(get).toHaveBeenCalledWith("/v1/book-categories/{root}/books", { root: 2 });
    expect(w.find(byId("books-count")).text()).toBe("2");
    expect(w.text()).toContain("صحيح البخاري");
  });

  it("filters by title or author", async () => {
    const w = await mountScreen(BooksScreen);
    await w.find(byId("books-filter")).setValue("مسلم");
    expect(w.find(byId("books-count")).text()).toBe("1");
  });

  it("opens a book with one click", async () => {
    const w = await mountScreen(BooksScreen);
    await w.find(byId("book-2")).trigger("click");
    expect(window.location.hash).toBe("#/book/2");
  });

  it("groups the books by kind", async () => {
    const w = await mountScreen(BooksScreen);
    expect(w.findAll("h3")).toHaveLength(1);
    expect(w.find("h3").text()).toContain("الصحاح");
  });

  it("opens a book that has a place at its place, which its card names, or from its start as a text looked at", async () => {
    keepPlace({ id: 2, title: "صحيح مسلم" }, "place", { id: 40, number: "12", title: "ط", line: 7, part: 5, page: 106 });
    const w = await mountScreen(BooksScreen);
    expect(w.find(byId("book-1-place")).exists()).toBe(false);
    const place = w.find(byId("book-2-place"));
    expect(place.text()).toBe("تابع القراءة: جزء 5، صفحة 106");
    expect(place.attributes("title")).toBe("حديث 12 · ط");
    await w.find(byId("book-2")).trigger("click");
    expect(window.location.hash).toBe("#/node/40");
    expect(tabs.list[1]?.view[0]).toMatchObject({ "viewer.reads": { book: 2, slot: "place" }, "viewer.line": 7 });
    await w.find(byId("book-2-start")).trigger("click");
    expect(window.location.hash).toBe("#/book/2");
    expect(tabs.list[2]?.view[0]).toEqual({});
  });

  it("offers the second place of a book, which becomes its place by a click", async () => {
    const muslim = { id: 2, title: "صحيح مسلم" };
    keepPlace(muslim, "place", { id: 40, number: "12", title: "ط", part: 1, page: 9 });
    keepPlace(muslim, "also", { id: 90, number: "", title: "باب", part: null, page: 30 });
    const w = await mountScreen(BooksScreen);
    expect(w.find(byId("books-recent-also")).text()).toBe("وقرأت أيضًا: صفحة 30");
    expect(w.find(byId("books-recent-place")).text()).toBe("جزء 1، صفحة 9");
    await w.find(byId("books-recent-also")).trigger("click");
    expect(window.location.hash).toBe("#/node/90");
    expect(recent.items[0]).toMatchObject({ id: 90, page: 30, also: { id: 40, part: 1, page: 9 } });
  });

  it("tells a text without a page by its number, and one without either by the pointer alone", async () => {
    keepPlace({ id: 1, title: "صحيح البخاري" }, "place", { id: 5, number: "7", title: "ط", part: null, page: null });
    keepPlace({ id: 2, title: "صحيح مسلم" }, "place", { id: 40, number: "", title: "باب", part: null, page: null });
    const w = await mountScreen(BooksScreen);
    expect(w.find(byId("book-1-place")).text()).toBe("تابع القراءة: حديث 7");
    expect(w.find(byId("book-2-place")).text()).toBe("تابع القراءة");
    expect(w.find(byId("book-2-place")).attributes("title")).toBe("باب");
    expect(w.findAll(byId("books-recent-place")).map((p) => p.text())).toEqual(["باب", "حديث 7"]);
  });

  it("goes on from an item kept by an older version, its book found by its title", async () => {
    localStorage.setItem("talib.recent", JSON.stringify([{ id: 9, book: "صحيح مسلم", number: "3", title: "ط" }]));
    loadRecent();
    get.mockImplementation((path: string) => Promise.resolve(path === "/v1/nodes/{id}" ? { id: 9, paragraph_id: 9, part_num: 2, page_num: 44, last_part: 3 } : books));
    const w = await mountScreen(BooksScreen);
    expect(w.find(byId("book-2-place")).text()).toBe("تابع القراءة: جزء 2، صفحة 44");
    await w.find(byId("books-recent-item")).trigger("click");
    expect(window.location.hash).toBe("#/node/9");
    expect(tabs.list[1]?.view[0]).toMatchObject({ "viewer.reads": { book: 2, slot: "place" } });
  });
});
