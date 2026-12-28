import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { app, NOTHING_OPEN } from "../store";
import { byId, mountScreen } from "../test-helpers";
import { activeTab, resetTabs, STEP_TITLE } from "../tabs";
import { multi } from "../multiSearch";
import { forgetSearches, pastSearches } from "../searchHistory";
import { optionsOpen } from "../searchOptions";
import SearchScreen from "./SearchScreen.vue";

const search = vi.fn();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: () => Promise.resolve([]),
  post: (path: string, body: { limit?: number; nodes?: number[] }) =>
    path === "/v1/search" ? search(body) : Promise.resolve((body.nodes ?? []).map((n) => ({ node_id: n, marks: [] }))),
}));

type Wrapper = Awaited<ReturnType<typeof mountScreen>>;
const type = async (w: Wrapper, id: string, text: string): Promise<void> => {
  await w.find(byId(id)).setValue(text);
};
const enter = async (w: Wrapper): Promise<void> => {
  await w.find(byId("search-exclude")).trigger("keydown.enter");
  await flushPromises();
};
const chips = (w: Wrapper): string[] => w.findAll(byId("search-excluded")).map((c) => c.text());
/** The searches made, without the counts of one hit said beside them (SearchScreen.vue's `formsCount`, `withoutCount`). */
const searches = (): Record<string, unknown>[] => search.mock.calls.map(([b]) => b as Record<string, unknown>).filter((b) => b.limit !== 1);
const last = (): Record<string, unknown> => searches().at(-1) as Record<string, unknown>;

/** «لا يحتوي على» of بحث نصي. */
describe("the words the hits do not have", () => {
  beforeEach(async () => {
    optionsOpen.value = true;
    search.mockReset().mockResolvedValue({ total: 3, hits: [] });
    resetTabs("/search");
    forgetSearches();
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    const w = await mountScreen(SearchScreen);
    if (w.find(byId("search-clear")).exists()) await w.find(byId("search-clear")).trigger("click");
    w.unmount();
  });

  it("are sent in the matching chosen, a phrase whole or any of its words, and said beside the count", async () => {
    const w = await mountScreen(SearchScreen);
    await type(w, "search-text", "الصلاة");
    await type(w, "search-exclude", " يوم  الجمعة ");
    await enter(w);
    expect(last()).toMatchObject({ text: "الصلاة", exclude: [{ mode: "exact", combine: "phrase", misspell: true, text: "يوم الجمعة" }] });
    expect(w.find(".summary").text()).toContain("«الصلاة» دون «يوم الجمعة»");
    await w.find(byId("search-excluded-any")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ exclude: [{ combine: "any", text: "يوم الجمعة" }] });
    expect(w.find(".summary").text()).toContain("دون «يوم» و«الجمعة»");
    // the matching chosen after it is theirs too
    await w.find(byId("search-mode-root")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ mode: "root", exclude: [{ mode: "root" }] });
    await w.find(byId("search-mode-exact")).trigger("click");
    await flushPromises();
    // taken away: the search is made again without it
    await w.find(byId("search-excluded-drop")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ text: "الصلاة", exclude: [] });
    expect(chips(w)).toEqual([]);
  });

  it("count when they are still in their field as the search is made, once each", async () => {
    const w = await mountScreen(SearchScreen);
    await type(w, "search-text", "الصلاة");
    await type(w, "search-exclude", "الزكاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(last()).toMatchObject({ exclude: [{ text: "الزكاة" }] });
    expect(chips(w)).toHaveLength(1);
    expect((w.find(byId("search-exclude")).element as HTMLInputElement).value).toBe("");
    await type(w, "search-exclude", "الزكاة");
    await enter(w);
    expect(chips(w)).toHaveLength(1);
  });

  it("are no search by themselves: said so, and kept for the words to come", async () => {
    const w = await mountScreen(SearchScreen);
    await type(w, "search-exclude", "الزكاة");
    expect(w.find(byId("search-only-excluded")).text()).toContain("لا يكفي وحده");
    await enter(w);
    expect(searches()).toEqual([]);
    expect(w.find(byId("search-run")).attributes("disabled")).toBeDefined();
    expect(w.find(byId("search-only-excluded")).exists()).toBe(true);
    await type(w, "search-text", "الصلاة");
    expect(w.find(byId("search-only-excluded")).exists()).toBe(false);
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(last()).toMatchObject({ text: "الصلاة", exclude: [{ text: "الزكاة" }] });
    // the last thing searched goes: they stay, with no hits
    await type(w, "search-text", "");
    await type(w, "search-also", "الصلاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    await w.find(byId("search-criterion")).find("button").trigger("click");
    await flushPromises();
    expect(w.find(byId("search-total")).exists()).toBe(false);
    expect(chips(w)).toHaveLength(1);
    await w.find(byId("search-clear")).trigger("click");
    expect(chips(w)).toEqual([]);
  });

  it("narrow a topic alone", async () => {
    const w = await mountScreen(SearchScreen);
    multi.topics = [{ id: 2, title: "كتاب العلم", only: false }];
    await type(w, "search-exclude", "الزكاة");
    await enter(w);
    expect(last()).toMatchObject({ text: "", subjects: [{ id: 2, only: false }], exclude: [{ text: "الزكاة" }] });
    multi.topics = [];
  });

  it("are kept with the past searches, in the place and the name of the tab, and when the screen is shown again", async () => {
    const w = await mountScreen(SearchScreen);
    await type(w, "search-text", "الصلاة");
    await type(w, "search-exclude", "الزكاة");
    await enter(w);
    expect(pastSearches.items[0]).toMatchObject({ text: "الصلاة", excluded: [{ text: "الزكاة", any: false }] });
    const tab = activeTab();
    expect(tab.view[tab.at]?.[STEP_TITLE]).toBe("بحث: الصلاة، دون: الزكاة");
    expect(decodeURIComponent(tab.stack[tab.at] ?? "")).toBe("/search/الصلاة/-/xالزكاة");
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(chips(again)).toEqual(["دون: الزكاة"]);
    await again.find(byId("search-clear")).trigger("click");
    expect(again.find(byId("search-past-out")).text()).toBe("دون: الزكاة");
    await again.find(byId("search-past-item")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ text: "الصلاة", exclude: [{ text: "الزكاة" }] });
  });

  it("are offered to be given up when nothing is left", async () => {
    search.mockResolvedValue({ total: 0, books: 33, hits: [] });
    const w = await mountScreen(SearchScreen);
    await type(w, "search-text", "الصلاة");
    await type(w, "search-exclude", "الصلاة");
    await enter(w);
    expect(w.find(byId("search-absent")).text()).toBe("لم يرد «الصلاة» ضمن الشروط المختارة");
    await w.find(byId("search-advice-excluded")).trigger("click");
    await flushPromises();
    expect(last()).toMatchObject({ text: "الصلاة", exclude: [] });
  });

  it("the tools of the form say what they do", async () => {
    const w = await mountScreen(SearchScreen);
    await type(w, "search-text", "الصلاة");
    expect(w.find(byId("search-clear")).text()).toBe("امسح");
    await type(w, "search-also", "الزكاة");
    await w.find(byId("search-also")).trigger("keydown.enter");
    await flushPromises();
    expect(w.find(byId("search-criterion")).find("button").attributes("title")).toBe("احذف هذا الشرط");
    // nothing typed: it adds nothing
    await w.find(byId("search-also")).trigger("keydown.enter");
    expect(w.findAll(byId("search-criterion"))).toHaveLength(1);
  });
});
