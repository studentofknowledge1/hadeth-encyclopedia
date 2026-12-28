import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { app, NOTHING_OPEN } from "../store";
import { searchedIn } from "../searched";
import { byId, mountScreen } from "../test-helpers";
import { activeTab, resetTabs } from "../tabs";
import { forgetSearches } from "../searchHistory";
import { forgetMarks } from "../marks";
import { optionsOpen } from "../searchOptions";
import SearchScreen from "./SearchScreen.vue";

/** The bodies of POST /v1/search and of its marks; the user's scopes, given when the test says so. */
const search = vi.fn();
const marks = vi.fn();
const { BOOKS } = vi.hoisted(() => ({ BOOKS: [{ book_id: 2, title: "صحيح مسلم" }, { book_id: 4, title: "جامع الترمذي" }] }));
let scopes: Promise<unknown> = Promise.resolve([]);
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string) => (path === "/v1/user/scopes" ? scopes : Promise.resolve(path === "/v1/book-categories/{root}/books" ? BOOKS : [])),
  post: (path: string, body: { nodes?: number[] }) => {
    if (path === "/v1/search") return search(body);
    marks(body);
    return Promise.resolve((body.nodes ?? []).map((n) => ({ node_id: n, marks: [] })));
  },
}));

const hit = { node_id: 5, book_id: 2, book_title: "صحيح مسلم", heading: "باب", numbering_print1: "55", part_num: 1, page_num: 53 };
const TWO = [{ id: 4, name: "الصحيحان عندي", definition: '{"books":[1,2]}' }];
type Wrapper = Awaited<ReturnType<typeof mountScreen>>;
const searchFor = async (w: Wrapper, text: string): Promise<void> => {
  await w.get(byId("search-text")).setValue(text);
  await w.get("form").trigger("submit");
  await flushPromises();
};
/** Picks where to search in the list of the books, by its name there. */
const searchIn = async (w: Wrapper, name: string): Promise<void> => {
  await w.findAll(byId("search-books-option")).find((o) => o.text() === name)?.trigger("click");
  await flushPromises();
};
/** The searches made, without the counts of one hit said beside them (SearchScreen.vue's `formsCount`, `withoutCount`). */
const searches = (): Record<string, unknown>[] => search.mock.calls.map(([b]) => b as Record<string, unknown>).filter((b) => b.limit !== 1);
const last = (): Record<string, unknown> => searches().at(-1) as Record<string, unknown>;

/** What the search says of itself is what it did. */
describe("the search form", () => {
  beforeEach(async () => {
    search.mockReset().mockResolvedValue({ total: 1, books: 33, hits: [hit] });
    marks.mockReset();
    scopes = Promise.resolve(TWO);
    localStorage.clear();
    optionsOpen.value = true;
    forgetSearches();
    forgetMarks();
    resetTabs("/search");
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    const w = await mountScreen(SearchScreen);
    if (w.find(byId("search-clear")).exists()) await w.get(byId("search-clear")).trigger("click");
    w.unmount();
  });

  it("waits for the scopes before it searches in the one chosen", async () => {
    const first = await mountScreen(SearchScreen);
    await searchFor(first, "السواك");
    await searchIn(first, "الصحيحان عندي");
    first.unmount();
    search.mockClear();
    let read: (v: unknown) => void = () => undefined;
    scopes = new Promise((r) => (read = r));
    // the words come from the box at the top of the app, as the screen is shown
    window.location.hash = "#/search/" + encodeURIComponent("الوضوء");
    resetTabs("/search/" + encodeURIComponent("الوضوء"));
    const w = await mountScreen(SearchScreen);
    expect(searches()).toEqual([]);
    read(TWO);
    await flushPromises();
    expect(last()).toMatchObject({ text: "الوضوء", book_ids: [1, 2] });
    await searchIn(w, "كل الكتب");
    w.unmount();
    window.location.hash = "#/search";
  });

  it("asks where to search in one place: the scopes, the user's among them, and any book, searched at once", async () => {
    const w = await mountScreen(SearchScreen);
    // before a search there is nothing to narrow
    expect(w.find(byId("search-books")).exists()).toBe(false);
    await searchFor(w, "السواك");
    const where = () => w.get(byId("search-books")).text();
    const names = () => w.findAll(byId("search-books-option")).map((o) => o.text());
    expect(where()).toBe("في كل الكتب");
    expect(w.find(byId("search-books-clear")).exists()).toBe(false);
    expect(names()).toEqual(["كل الكتب", "الصحيحان", "الكتب الستة", "الصحيحان عندي"]);
    await searchIn(w, "الصحيحان");
    expect(last()).toMatchObject({ text: "السواك", book_ids: [1, 2] });
    expect(where()).toBe("في الصحيحين");
    expect(JSON.parse(localStorage.getItem("talib.searchOptions") ?? "{}")).toMatchObject({ scope: "sahihs" });
    await searchIn(w, "الصحيحان عندي");
    expect(where()).toBe("في «الصحيحان عندي»");
    // the books are read as the list opens, found by a part of the name, with no hamza or point asked
    await w.get("[popover]").trigger("toggle", { newState: "open" });
    await flushPromises();
    expect(names()).toHaveLength(6);
    const field = w.get(byId("search-books-find"));
    await field.setValue("الترمذى");
    expect(names()).toEqual(["جامع الترمذي"]);
    await field.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(last()).toMatchObject({ text: "السواك", book_ids: [4] });
    expect(where()).toBe("في جامع الترمذي");
    // one book lasts for its search: the scope kept is not changed by it
    expect(JSON.parse(localStorage.getItem("talib.searchOptions") ?? "{}")).toMatchObject({ scope: 4 });
    await w.get(byId("search-books-clear")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ book_ids: null });
    expect(where()).toBe("في كل الكتب");
  });

  it("offers the other forms of one word, counted after its hits are shown, and searches them by a click", async () => {
    let count: (v: unknown) => void = () => undefined;
    const forms = (b: { mode: string; limit: number }) => b.mode === "stem" && b.limit === 1;
    search.mockImplementation((b) => (forms(b) ? new Promise((r) => (count = r)) : Promise.resolve({ total: 246, books: 33, hits: [hit] })));
    const w = await mountScreen(SearchScreen);
    await searchFor(w, "السواك");
    // the hits do not wait for the count
    expect(w.findAll(byId("search-hit"))).toHaveLength(1);
    expect(w.find(byId("search-forms")).exists()).toBe(false);
    count({ total: 711, books: 33, hits: [hit] });
    await flushPromises();
    expect(w.get(byId("search-forms")).text()).toBe("ومع صورها الأخرى: 711");
    await w.get(byId("search-forms")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ text: "السواك", mode: "stem", combine: "nearest", limit: 20 });
    expect(w.get(byId("search-chip-mode")).text()).toBe("المطابقة: الجذع");
    expect(w.find(byId("search-forms")).exists()).toBe(false);
    await w.get(byId("search-chip-mode-drop")).trigger("click");
    await flushPromises();
    // no more of them than the word itself has: nothing to offer
    count({ total: 246, books: 33, hits: [hit] });
    await flushPromises();
    expect(w.find(byId("search-forms")).exists()).toBe(false);
    // several words are not asked
    search.mockClear();
    await searchFor(w, "السواك عند");
    expect(search.mock.calls.filter(([b]) => forms(b))).toEqual([]);
  });

  it("says before any search that a scope is kept, and searches again when the one of the hits shown is gone", async () => {
    const first = await mountScreen(SearchScreen);
    await searchFor(first, "السواك");
    await searchIn(first, "الصحيحان عندي");
    expect(last()).toMatchObject({ book_ids: [1, 2] });
    await first.get(byId("search-clear")).trigger("click");
    expect(first.get(".summary > span").text()).toBe("البحث");
    expect(first.get(byId("search-books")).text()).toBe("في «الصحيحان عندي»");
    await searchFor(first, "السواك");
    first.unmount();
    // deleted on another screen
    scopes = Promise.resolve([]);
    const again = await mountScreen(SearchScreen);
    await flushPromises();
    expect(last()).toMatchObject({ text: "السواك", book_ids: null });
    expect(again.get(byId("search-books")).text()).toBe("في كل الكتب");
  });

  it("says that words were searched without their vowel signs, and marks them so", async () => {
    const typed = "الدّ\u{0650}ينُ";
    search.mockResolvedValue({ total: 1, books: 33, unsigned: [typed], hits: [hit] });
    const w = await mountScreen(SearchScreen);
    await searchFor(w, typed);
    expect(w.get(byId("search-unsigned")).text()).toBe("لم يرد بهذه الحركات، فهذا البحث دونها.");
    expect(marks).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الدين" }));
    await w.get(byId("search-hit")).trigger("click");
    expect(searchedIn(activeTab())).toMatchObject({ label: typed, words: { text: "الدين" } });
    // found as typed: nothing to say
    search.mockResolvedValue({ total: 1, books: 33, hits: [hit] });
    await searchFor(w, "الدين");
    expect(w.find(byId("search-unsigned")).exists()).toBe(false);
  });

  it("says that words were searched without what opens them, and goes on with those searched", async () => {
    const typed = "حديث عن الابتسامة";
    search.mockResolvedValue({ total: 40, books: 33, searched: "الابتسامة", hits: [hit] });
    const w = await mountScreen(SearchScreen);
    await searchFor(w, typed);
    expect(w.get(byId("search-shorter")).text()).toBe("لم يرد «حديث عن الابتسامة» بهذا اللفظ، فهذا البحث عن «الابتسامة».");
    expect(w.get(".summary").text()).toContain("لـ «الابتسامة»");
    expect(marks).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الابتسامة" }));
    // the box and the past searches keep what was typed
    expect((w.get(byId("search-text")).element as HTMLInputElement).value).toBe(typed);
    // the next page asks the words searched, and the page still says so
    search.mockResolvedValue({ total: 40, books: 33, hits: [hit] });
    await w.get(byId("pager-next")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ text: "الابتسامة", offset: 20 });
    expect(w.find(byId("search-shorter")).exists()).toBe(true);
    // words found as they were typed: nothing to say
    await searchFor(w, "الابتسامة");
    expect(w.find(byId("search-shorter")).exists()).toBe(false);
  });

  it("is a box, «بحث» and «خيارات», which opens the rest in place and stays as it was left", async () => {
    optionsOpen.value = false;
    const w = await mountScreen(SearchScreen);
    const controls = () => w.get("form").findAll("input, button, select").map((e) => e.attributes("data-robotframework-id"));
    expect(controls()).toEqual(["search-text", "search-run", "search-options-toggle"]);
    const toggle = w.get(byId("search-options-toggle"));
    expect(toggle.attributes("aria-expanded")).toBe("false");
    await toggle.trigger("click");
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(w.find(byId("search-mode-root")).exists()).toBe(true);
    expect(w.find(byId("search-exclude")).exists()).toBe(true);
    // nothing is searched again, and the next screen stands as this one
    expect(searches()).toEqual([]);
    expect(JSON.parse(localStorage.getItem("talib.searchOptions") ?? "{}")).toMatchObject({ open: true });
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(again.find(byId("search-options")).exists()).toBe(true);
  });

  it("shows what is not usual under the box, closed or open, each taken away by its cross and searched again", async () => {
    const w = await mountScreen(SearchScreen);
    await w.get(byId("search-mode-root")).trigger("click");
    await w.get(byId("search-combine-phrase")).trigger("click");
    await w.get(byId("search-misspell")).setValue(false);
    await w.get(byId("search-options-toggle")).trigger("click");
    const chips = () => w.findAll(`${byId("search-criteria")} .cond`).map((c) => c.text());
    // before any search too
    expect(chips()).toEqual(["المطابقة: الجذر", "الكلمات: عبارة", "دون تجاوز الأخطاء الإملائية"]);
    await searchFor(w, "السواك");
    expect(last()).toMatchObject({ mode: "root", combine: "phrase", misspell: false });
    await w.get(byId("search-chip-mode-drop")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ mode: "exact", combine: "phrase", misspell: false });
    await w.get(byId("search-chip-combine-drop")).trigger("click");
    await w.get(byId("search-chip-misspell-drop")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ mode: "exact", combine: "nearest", misspell: true });
    expect(w.find(byId("search-criteria")).exists()).toBe(false);
  });

  it("makes a condition of what is typed in it as it closes", async () => {
    const w = await mountScreen(SearchScreen);
    await searchFor(w, "السواك");
    await w.get(byId("search-exclude")).setValue("الصلاة");
    await w.get(byId("search-options-toggle")).trigger("click");
    await flushPromises();
    expect(w.get(byId("search-excluded")).text()).toContain("دون: الصلاة");
    expect(last()).toMatchObject({ exclude: [expect.objectContaining({ text: "الصلاة" })] });
  });
});
