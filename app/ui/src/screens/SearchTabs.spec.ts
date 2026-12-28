import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { app, NOTHING_OPEN } from "../store";
import { byId, mountScreen } from "../test-helpers";
import { back, go, route } from "../router";
import { activePath, closeTab, givenTitle, activeTab, openTab, resetTabs, showTab, tabs } from "../tabs";
import { trailOf } from "../results";
import { multi, searchWithTopic } from "../multiSearch";
import { forgetSearches, pastSearches } from "../searchHistory";
import { DEFAULT_OPTIONS, keepOptions, optionsOpen, readOptions } from "../searchOptions";
import { searchOfStep } from "../searchState";
import SearchScreen from "./SearchScreen.vue";

/** POST /v1/search's body; every GET but the book and the scopes answers an empty list. */
const search = vi.fn();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string) => Promise.resolve(
    path === "/v1/books/{id}" ? { id: 7, title: "كتاب" }
    : path === "/v1/user/scopes" ? [{ id: 4, name: "الستة", definition: '{"books":[1,2]}' }]
    : [],
  ),
  // the count without the conditions (limit 1) is asked apart from the searches
  post: (path: string, body: { limit?: number }) => (path !== "/v1/search" ? Promise.resolve([]) : body.limit === 1 ? Promise.resolve({ total: 9, hits: [] }) : search(body)),
}));

const hit = (node_id: number) => ({ node_id, book_id: 1, book_title: "كتاب", heading: null, numbering_print1: null, part_num: null, page_num: 3 });
/** Every search finds 25 hits, numbered from the length of its words × 100. */
const answer = (b: { text: string; offset: number }) =>
  Promise.resolve({ total: 25, hits: Array.from({ length: Math.min(20, 25 - b.offset) }, (_, i) => hit(b.text.length * 100 + b.offset + i)) });

const activeSearch = () => searchOfStep(activeTab(), false);

type Screen = Awaited<ReturnType<typeof mountScreen>>;
async function type(w: Screen, words: string): Promise<void> {
  await w.get(byId("search-text")).setValue(words);
  await w.get("form").trigger("submit");
  await flushPromises();
}
const words = (w: Screen): string => (w.get(byId("search-text")).element as HTMLInputElement).value;
const place = (q: string): string => `/search/${encodeURIComponent(q)}`;

describe("a search and its tab", () => {
  beforeEach(() => {
    optionsOpen.value = true;
    search.mockReset();
    search.mockImplementation(answer);
    multi.topics = [];
    multi.narrators = [];
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    resetTabs("/books");
  });

  it("names its tab after the search made last in it, and shows that one when the tab is shown again", async () => {
    const tab = openTab(place("الأعمال بالنيات"));
    const w = await mountScreen(SearchScreen);
    await w.get(byId("search-mode-root")).trigger("click");
    await type(w, "الطهور شطر");
    expect(activePath()).toBe(place("الطهور شطر"));
    expect(activeTab().stack).toHaveLength(1);
    expect(givenTitle(activeTab())).toBe("بحث: الطهور شطر");
    await w.findAll(byId("search-hit"))[2]?.trigger("click");
    w.unmount();
    expect(route.value.name).toBe("node");
    showTab(tab);
    const asked = search.mock.calls.length;
    const again = await mountScreen(SearchScreen);
    expect(words(again)).toBe("الطهور شطر");
    expect(again.get(byId("search-mode-root")).attributes("aria-checked") ?? again.get(byId("search-mode-root")).attributes("aria-pressed")).toBe("true");
    expect(again.findAll(byId("search-hit"))[2]?.classes()).toContain("opened");
    expect(search.mock.calls.length).toBe(asked);
    await again.get(byId("search-mode-exact")).trigger("click");
  });

  it("keeps two search tabs apart, their words, their pages and their hits", async () => {
    const one = openTab(place("العلم"));
    const a = await mountScreen(SearchScreen);
    await a.get(byId("pager-next")).trigger("click");
    await flushPromises();
    a.unmount();
    const two = openTab(place("الصلاة خير"));
    const b = await mountScreen(SearchScreen);
    expect(b.get(byId("search-hit")).attributes("href")).toBe("#/node/1000");
    b.unmount();
    showTab(one);
    const again = await mountScreen(SearchScreen);
    expect(words(again)).toBe("العلم");
    expect(again.get(byId("pager-current")).text()).toBe("2");
    expect(again.get(byId("search-hit")).attributes("href")).toBe("#/node/520");
    again.unmount();
    showTab(two);
    expect(words(await mountScreen(SearchScreen))).toBe("الصلاة خير");
  });

  it("gives an answer that comes after another tab is shown to the tab that asked", async () => {
    let answerNow: (v: unknown) => void = () => undefined;
    const one = openTab(place("العلم"));
    const a = await mountScreen(SearchScreen);
    search.mockImplementationOnce(() => new Promise((r) => (answerNow = r)));
    await type(a, "الزكاة");
    a.unmount();
    openTab(place("الحج"));
    const b = await mountScreen(SearchScreen);
    answerNow({ total: 1, hits: [hit(9)] });
    await flushPromises();
    expect(words(b)).toBe("الحج");
    expect(activePath()).toBe(place("الحج"));
    b.unmount();
    showTab(one);
    expect(activePath()).toBe(place("الزكاة"));
    expect((await mountScreen(SearchScreen)).get(byId("search-total")).attributes("data-value")).toBe("1");
  });

  it("keeps any character of the words in the place, and the book searched alone", async () => {
    openTab(`${place("العلم")}/7`);
    const w = await mountScreen(SearchScreen);
    const odd = "50% من/ك?ب #1 & «ب»";
    await type(w, odd);
    expect(activePath()).toBe(`${place(odd)}/7`);
    expect(route.value.params).toEqual([odd, "7"]);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: odd, book_ids: [7] }));
    expect(w.get(byId("search-books")).text()).toBe("في كتاب");
    // cleared, the search is in all the books again
    await w.get(byId("search-clear")).trigger("click");
    expect(w.find(byId("search-books")).exists()).toBe(false);
  });

  it("names a tab after its topics alone, and one cleared after nothing", async () => {
    openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    multi.topics = [{ id: 2, title: "بر الوالدين", only: false }];
    await type(w, "");
    expect(activePath()).toBe("/search");
    expect(givenTitle(activeTab())).toBe("بحث: الموضوع: بر الوالدين");
    await w.get(byId("search-clear")).trigger("click");
    expect(givenTitle(activeTab())).toBeUndefined();
  });

  it("finds each step's own search on Back", async () => {
    openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    go(place("الحج"));
    await flushPromises();
    expect(words(w)).toBe("الحج");
    back();
    await flushPromises();
    expect(words(w)).toBe("العلم");
    expect(w.get(byId("search-hit")).attributes("href")).toBe("#/node/500");
  });

  it("gives the results of a tab closed back in the hit's tab", async () => {
    const one = openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    await type(w, "الزكاة");
    await w.get(byId("search-hit")).trigger("click");
    w.unmount();
    closeTab(one);
    const trail = trailOf(tabs.active);
    go(trail?.place ?? "");
    trail?.reopen?.();
    const asked = search.mock.calls.length;
    const again = await mountScreen(SearchScreen);
    expect(words(again)).toBe("الزكاة");
    expect(again.get(byId("search-hit")).classes()).toContain("opened");
    expect(search.mock.calls.length).toBe(asked);
  });

  it("starts a search of its own words without the topics, narrators and phrases of the last, and keeps its scope and options", async () => {
    openTab(place("العلم"));
    const a = await mountScreen(SearchScreen);
    await a.get(byId("search-mode-root")).trigger("click");
    activeSearch().scope = 4;
    activeSearch().also = ["نافع"];
    multi.topics = [{ id: 2, title: "بر الوالدين", only: false }];
    multi.narrators = [{ id: 7, name: "مالك" }];
    await type(a, "الصلاة");
    const narrowed = tabs.active;
    expect(activePath()).toBe(`${place("الصلاة")}/-/${encodeURIComponent("t2,n7,wنافع")}`);
    a.unmount();
    // the same words from the top of the app: another place, a fresh search
    const fresh = openTab(place("الصلاة"));
    expect(fresh).not.toBe(narrowed);
    const b = await mountScreen(SearchScreen);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", mode: "root", subjects: [], narrators: [], extra: [] }));
    expect(b.find(byId("search-topic")).exists()).toBe(false);
    expect(activeSearch().scope).toBe(4);
    b.unmount();
    // the first keeps its own
    showTab(narrowed);
    const again = await mountScreen(SearchScreen);
    expect(again.find(byId("search-topic")).text()).toContain("بر الوالدين");
    expect(multi.narrators).toEqual([{ id: 7, name: "مالك" }]);
    await again.get(byId("search-mode-exact")).trigger("click");
    activeSearch().scope = null;
  });

  it("searches without the topic or the narrator in a new step: Back finds the search inside it again", async () => {
    const parent = { topics: [{ id: 2, title: "بر الوالدين", only: false }], narrators: [] };
    const malik = { topics: [], narrators: [{ id: 7, name: "مالك" }] };
    for (const condition of [parent, malik]) {
      resetTabs(place("العلم"));
      const w = await mountScreen(SearchScreen);
      Object.assign(multi, condition);
      await type(w, "الصلاة");
      const inside = activePath();
      await w.get(byId("search-without")).trigger("click");
      await flushPromises();
      expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", subjects: [], narrators: [] }));
      expect(activeTab().stack).toEqual([inside, place("الصلاة")]);
      const asked = search.mock.calls.length;
      back();
      await flushPromises();
      expect(activePath()).toBe(inside);
      expect({ topics: multi.topics, narrators: multi.narrators }).toEqual(condition);
      expect(words(w)).toBe("الصلاة");
      expect(w.findAll(byId("search-hit"))).toHaveLength(20);
      expect(search.mock.calls.length).toBe(asked);
      w.unmount();
    }
  });

  it("makes the new step for phrases kept as conditions too, whose place has no words", async () => {
    resetTabs("/search");
    const w = await mountScreen(SearchScreen);
    activeSearch().text = "";
    activeSearch().also = ["نافع"];
    multi.topics = [{ id: 2, title: "بر الوالدين", only: false }];
    await w.get("form").trigger("submit");
    await flushPromises();
    await w.get(byId("search-without")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "نافع", subjects: [] }));
    expect(activeTab().stack).toEqual(["/search", "/search"]);
    back();
    await flushPromises();
    expect(multi.topics).toHaveLength(1);
    activeSearch().also = [];
  });

  it("adds a topic from another screen to the search used last, in its tab", async () => {
    const one = openTab(place("العلم"));
    (await mountScreen(SearchScreen)).unmount();
    openTab("/subjects");
    searchWithTopic({ id: 2, title: "بر الوالدين", only: false });
    expect(tabs.active).toBe(one);
    await mountScreen(SearchScreen);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "العلم", subjects: [{ id: 2, only: false }] }));
  });
});

describe("an option of a search made", () => {
  beforeEach(() => {
    search.mockReset();
    search.mockImplementation(answer);
    multi.topics = [];
    multi.narrators = [];
    forgetSearches();
    keepOptions(DEFAULT_OPTIONS);
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    resetTabs("/books");
  });
  const choose = async (w: Screen, option: string): Promise<void> => {
    await w.get(byId(option)).trigger("click");
    await flushPromises();
  };
  /** A search of «العلم» in a tab, by the default options. */
  async function made(): Promise<Screen> {
    openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    for (const o of ["search-mode-exact", "search-combine-nearest"]) await choose(w, o);
    search.mockClear();
    return w;
  }

  it("searches again at once, whichever is changed, the focus left on it", async () => {
    openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    document.body.append(w.element);
    for (const [option, asked] of [
      ["search-mode-root", { mode: "root" }],
      ["search-combine-all", { mode: "root", combine: "all" }],
    ] as const) {
      const n = search.mock.calls.length;
      (w.get(byId(option)).element as HTMLElement).focus();
      await choose(w, option);
      expect(search).toHaveBeenCalledTimes(n + 1);
      expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "العلم", offset: 0, ...asked }));
      expect(document.activeElement?.getAttribute("data-robotframework-id")).toBe(option);
      // the one chosen already asks nothing
      await choose(w, option);
      expect(search).toHaveBeenCalledTimes(n + 1);
    }
    const on = (w.get(byId("search-misspell")).element as HTMLInputElement).checked;
    await w.get(byId("search-misspell")).setValue(!on);
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "root", combine: "all", misspell: !on }));
    w.unmount();
  });

  it("only sets it before any search, and when the box is empty with no condition", async () => {
    openTab("/search");
    const w = await mountScreen(SearchScreen);
    if (w.find(byId("search-clear")).exists()) await choose(w, "search-clear");
    search.mockClear();
    await w.get(byId("search-text")).setValue("العلم");
    await choose(w, "search-mode-stem");
    expect(search).not.toHaveBeenCalled();
    await type(w, "العلم");
    expect(search).toHaveBeenCalledTimes(1);
    await w.get(byId("search-text")).setValue("");
    await choose(w, "search-mode-root");
    expect(search).toHaveBeenCalledTimes(1);
    expect(w.findAll(byId("search-hit"))).toHaveLength(20);
    expect(readOptions().mode).toBe("root");
  });

  it("searches the words in the box though not searched yet, as a topic picked does", async () => {
    const w = await made();
    await w.get(byId("search-text")).setValue("الزكاة");
    await choose(w, "search-mode-root");
    expect(search).toHaveBeenCalledTimes(1);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الزكاة", mode: "root" }));
  });

  it("keeps the step and one past search for the options tried", async () => {
    const w = await made();
    for (const m of ["semiExact", "stem", "root"]) await choose(w, `search-mode-${m}`);
    expect(activeTab().stack).toEqual([place("العلم")]);
    expect(pastSearches.items.map((p) => `${p.text} ${p.mode}`)).toEqual(["العلم root"]);
    // other words are another search
    await w.get(byId("search-text")).setValue("الزكاة");
    await choose(w, "search-mode-stem");
    expect(pastSearches.items.map((p) => `${p.text} ${p.mode}`)).toEqual(["الزكاة stem", "العلم root"]);
  });

  it("shows the last one chosen, though an earlier one's answer comes after it or the first search was still running", async () => {
    const waiting: ((v: unknown) => void)[] = [];
    search.mockImplementation(() => new Promise((r) => waiting.push(r)));
    openTab(place("العلم"));
    const w = await mountScreen(SearchScreen);
    await choose(w, "search-mode-semiExact");
    await choose(w, "search-mode-root");
    expect(waiting).toHaveLength(3);
    waiting[2]?.({ total: 3, hits: [hit(3)] });
    await flushPromises();
    waiting[0]?.({ total: 1, hits: [hit(1)] });
    waiting[1]?.({ total: 2, hits: [hit(2)] });
    await flushPromises();
    expect(w.get(byId("search-total")).attributes("data-value")).toBe("3");
    expect(w.findAll(byId("search-hit")).map((h) => h.attributes("href"))).toEqual(["#/node/3"]);
    expect(pastSearches.items.map((p) => p.mode)).toEqual(["root"]);
  });

  it("searches all the books at once when the book searched alone is given up", async () => {
    openTab(`${place("العلم")}/7`);
    const w = await mountScreen(SearchScreen);
    await choose(w, "search-books-clear");
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "العلم", book_ids: null }));
    expect(activePath()).toBe(place("العلم"));
  });
});
