import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { app, NOTHING_OPEN } from "../store";
import { searchedIn } from "../searched";
import { byId, mountScreen } from "../test-helpers";
import { forgetRefCards } from "../refCard";
import { activeTab, openTab, resetTabs, tabs } from "../tabs";
import { positionOf, resultAt, trailOf } from "../results";
import ReferenceCard from "./ReferenceCard.vue";
import { multi } from "../multiSearch";
import { prefs } from "../prefs";
import { forgetSubjects } from "../subjects";
import { forgetNarratorList } from "../names";
import { forgetSearches, pastSearches } from "../searchHistory";
import { sayingsOf } from "../soundness";
import { optionsOpen } from "../searchOptions";
import SearchBooks from "./SearchBooks.vue";
import SearchScreen from "./SearchScreen.vue";

/** POST /v1/search's body; every GET answers an empty list. */
const search = vi.fn();
const counted = vi.fn();
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (path: string, q: { id?: number }) =>
    Promise.resolve(
      path === "/v1/narrators"
        ? [
            { id: 1, name: "زياد بن سليم", short_name: "زياد بن سليم", called: [], hadiths_count: 0 },
            { id: 20469, name: "سليمان بن زياد", short_name: "سليمان بن زياد الواسطي", called: [], hadiths_count: 2 },
            { id: 2599, name: "سليمان بن زياد", short_name: "سليمان بن زياد الصوراني", called: [], hadiths_count: 22 },
            { id: 3071, name: "عامر بن شراحيل ، وقيل : ابن عبد الله", short_name: "الشعبي", called: ["عامر"], hadiths_count: 7834 },
          ]
        : path === "/v1/narrators/{id}"
          ? q.id === 2599
            ? { id: q.id, short_name: "سليمان بن زياد الصوراني", tabaqa: "الخامسة", death_year: "116 هـ", rank_ibn_hajar: "ثقة", hadiths_count: 22 }
            : q.id === 20469
              ? { id: q.id, short_name: "سليمان بن زياد الواسطي", tabaqa: "", death_year: "", rank_ibn_hajar: "مقبول [8102]", hadiths_count: 2 }
              : q.id === 3071
                ? { id: q.id, short_name: "الشعبي", tabaqa: "الثالثة", death_year: "103 هـ قاله الهيثم بن عدي ، ويحيى بن بكير ، يحيى بن معين ، 104 هـ قاله", rank_ibn_hajar: null, hadiths_count: 7809 }
              : { id: q.id, short_name: "زياد", tabaqa: null, death_year: null, rank_ibn_hajar: null, hadiths_count: 0 }
          : path === "/v1/nodes/{id}"
        ? { id: q.id, content: `<متن>إنما الأعمال بالنيات وإنما لكل امرئ ما نوى ${"وكلام بعده ".repeat(80)}</متن>` }
        : path === "/v1/hadith/soundness"
          ? [{ id: 5, in_sahih: true, origins: [], rulings: [], others: 0, others_by: null, more: [] }, { id: 6, in_sahih: false, origins: [], rulings: [], others: 2, others_by: null, more: [] }]
        : path === "/v1/user/scopes"
          ? [{ id: 4, name: "الكتب الستة", definition: '{"books":[1,2]}' }]
        : path === "/v1/subjects"
          ? [
              { id: 1, title: "الحديث الشريف", parent_id: 0 },
              { id: 2, title: "كتاب العلم", parent_id: 1 },
              { id: 9, title: "فضل العلم", parent_id: 2 },
              { id: 68, title: "العقيدة", parent_id: 1 },
            ]
          : [],
    ),
  post: (path: string, body: { text: string; nodes: number[]; limit?: number }) =>
    path === "/v1/search" ? (body.limit === 1 ? counted(body) : search(body))
    // «الأعمال» of the text of node 5
    : path === "/v1/search/marks" ? Promise.resolve(body.nodes.map((n) => ({ node_id: n, marks: n === 5 && body.text === "الأعمال" ? [{ start: 10, end: 17, word: 0 }] : [] })))
    : Promise.reject(new Error(path)),
}));

/** Picks where to search in the list of the books, by its name there. */
const searchIn = async (w: Awaited<ReturnType<typeof mountScreen>>, name: string): Promise<void> => {
  await w.findAll(byId("search-books-option")).find((o) => o.text() === name)?.trigger("click");
  await flushPromises();
};
/** Another phrase typed in its field, and Enter. */
const also = async (w: Awaited<ReturnType<typeof mountScreen>>, text: string): Promise<void> => {
  await w.find(byId("search-also")).setValue(text);
  await w.find(byId("search-also")).trigger("keydown.enter");
  await flushPromises();
};
const oneHit = { node_id: 5, book_id: 1, book_title: "صحيح البخاري", heading: "باب", numbering_print1: "1", part_num: 1, page_num: 6 };

describe("SearchScreen", () => {
  beforeEach(async () => {
    optionsOpen.value = true;
    search.mockReset();
    counted.mockReset().mockResolvedValue({ total: 9000, hits: [] });
    open.mockReset();
    forgetRefCards();
    resetTabs("/search");
    forgetSearches();
    app.status = { ...NOTHING_OPEN, content: true, search: true, user: true };
    // what the screen shows is kept from one mount to the next: each test starts from an empty form
    const w = await mountScreen(SearchScreen);
    if (w.find(byId("search-clear")).exists()) await w.find(byId("search-clear")).trigger("click");
    w.unmount();
  });

  it("warns when no index is open", async () => {
    app.status.search = false;
    const w = await mountScreen(SearchScreen);
    expect(w.find(byId("search-unavailable")).exists()).toBe(true);
  });

  it("cannot search an empty text", async () => {
    const w = await mountScreen(SearchScreen);
    expect(w.find(byId("search-run")).attributes("disabled")).toBeDefined();
  });

  it("sends the options and shows the total", async () => {
    search.mockResolvedValue({ total: 15114, hits: [] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await new Promise((r) => setTimeout(r));
    expect(search).toHaveBeenCalledWith({ mode: "exact", combine: "nearest", misspell: true, text: "الصلاة", book_ids: null, extra: [], subjects: [], narrators: [], exclude: [], topics: true, offset: 0, limit: 20 });
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("15114");
  });

  it("heads each tier of the nearest search with its count, leads with the nearest and goes to another by a click", async () => {
    const tiers = [{ tier: "phrase", count: 2 }, { tier: "all", count: 1 }, { tier: "some", count: 229487 }];
    search.mockImplementation((b: { offset: number }) =>
      Promise.resolve({ total: 229490, tiers, hits: Array.from({ length: 20 }, (_, i) => ({ ...oneHit, node_id: b.offset + i + 1 })) }));
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("احب الاسماء");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("2");
    expect(w.find(".summary").text()).toContain("نتيجتان بهذا اللفظ لـ «احب الاسماء»");
    const headings = () => w.findAll(byId("search-tier")).map((t) => t.text());
    // the first is said by the line of the count
    expect(headings()).toEqual(["فيها كل الكلمات (1)", "فيها بعض الكلمات (229,487)"]);
    // each before its first hit
    const heads = w.findAll("ol.results > li").map((li) => li.find(byId("search-tier")).exists());
    expect(heads.slice(0, 5)).toEqual([false, false, true, true, false]);
    // another page says which tier it is in
    await w.find(byId("search-pager")).find("[data-page='2']").trigger("click");
    await flushPromises();
    expect(headings()).toEqual(["فيها بعض الكلمات (229,487)"]);
    await w.findAll(byId("search-to-tier"))[0]?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 }));
    // one word has nothing to tell apart
    search.mockResolvedValue({ total: 3, tiers: [{ tier: "phrase", count: 3 }, { tier: "all", count: 0 }, { tier: "some", count: 0 }], hits: [oneHit] });
    await w.find(byId("search-text")).setValue("الاسماء");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(headings()).toEqual([]);
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("3");
  });

  it("says a phrase is in no text of the books searched, and searches a topic near it in a new step", async () => {
    const tiers = [{ tier: "phrase", count: 0 }, { tier: "all", count: 0 }, { tier: "some", count: 1 }];
    const near = [{ id: 9, title: "فضل العلم", path: ["العلم"], count: 477, near: true }];
    search.mockResolvedValue({ total: 1, books: 33, tiers, topics: near, hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("فضل العلوم والعلم");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.find(byId("search-absent")).text()).toBe("لم يرد بهذا اللفظ في كتب الحديث الـ33");
    const topics = w.findAll(byId("search-topic-offered"));
    expect(w.find(`${byId("search-topics")} .muted`).text()).toBe("مواضيع قريبة:");
    expect(topics.map((t) => t.text())).toEqual(["فضل العلم(477)"]);
    await topics[0]?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "", subjects: [{ id: 9, only: false }] }));
  });

  it("offers the topic the words name with the hits, as many as it has, and searches it alone and whole in a new step", async () => {
    const offer = (id: number, title: string, over: string, count: number) => ({ id, title, path: ["الأشربة", over], count, near: false });
    search.mockResolvedValue({ total: 1, books: 33, topics: [offer(3, "بر الوالدين", "حقوق الوالدين", 1246)], hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    expect(w.find(byId("search-topics")).exists()).toBe(false);
    await w.find(byId("search-text")).setValue("بر الوالدين");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.find(byId("search-topics")).text()).toBe("موضوع:بر الوالدين(1,246)");
    expect(w.find(byId("search-topic-offered")).attributes("title")).toBe("اعرض نصوص هذا الموضوع: الأشربة › حقوق الوالدين › بر الوالدين");
    // two of one title are told apart by the topic each is under
    search.mockResolvedValue({ total: 1, books: 33, topics: [offer(4, "الشرب", "آداب الشرب", 1530), offer(5, "الشرب", "المياه", 199)], hits: [oneHit] });
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.find(byId("search-topics")).text()).toBe("مواضيع:الشرب (آداب الشرب)(1,530)الشرب (المياه)(199)");
    // a search without a topic to offer has no line
    search.mockResolvedValue({ total: 1, books: 33, hits: [oneHit] });
    await w.findAll(byId("search-topic-offered"))[1]?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "", subjects: [{ id: 5, only: false }], topics: true }));
    expect(w.find(byId("search-topics")).exists()).toBe(false);
  });

  it("says no result in words, and offers by a click only what was not chosen already", async () => {
    search.mockResolvedValue({ total: 0, books: 33, hits: [] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("زخرفون");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.find(byId("search-total")).text()).toBe("لا نتائج");
    expect(w.find(byId("search-absent")).text()).toBe("لم يرد «زخرفون» في كتب الحديث الـ33");
    expect(w.findAll(`${byId("search-advice")} button`).map((b) => b.text())).toEqual(["الجذر"]);
    await w.find(byId("search-advice-root")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "root", text: "زخرفون" }));
    expect(w.findAll(`${byId("search-advice")} button`)).toEqual([]);
    await w.find(byId("search-mode-exact")).trigger("click");
  });

  it("searches with another phrase from its own field, matched as the search is, also when that changes", async () => {
    search.mockResolvedValue({ total: 3, hits: [] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الزكاة");
    await also(w, " الصلاة  الوسطى ");
    expect(w.findAll(byId("search-criterion")).map((c) => c.text())).toEqual(["وفيه: الصلاة الوسطى"]);
    const extra = { mode: "exact", combine: "nearest", misspell: true, text: "الصلاة الوسطى" };
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الزكاة", extra: [extra] }));
    // the words stay in the box, and the field is free for the next; the same one again is no second condition
    expect((w.find(byId("search-text")).element as HTMLInputElement).value).toBe("الزكاة");
    expect((w.find(byId("search-also")).element as HTMLInputElement).value).toBe("");
    await also(w, "الصلاة الوسطى");
    expect(w.findAll(byId("search-criterion"))).toHaveLength(1);
    await w.find(byId("search-mode-root")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "root", extra: [{ ...extra, mode: "root" }] }));
    await w.find(byId("search-mode-exact")).trigger("click");
  });

  it("shows the search asked last, and a failed one changes nothing", async () => {
    const answers: ((v: unknown) => void)[] = [];
    const fails: ((e: unknown) => void)[] = [];
    search.mockImplementation(() => new Promise((resolve, reject) => {
      answers.push(resolve);
      fails.push(reject);
    }));
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await w.find(byId("search-text")).setValue("الزكاة");
    await w.find("form").trigger("submit");
    answers[1]?.({ total: 7, hits: [] });
    await new Promise((r) => setTimeout(r));
    answers[0]?.({ total: 99, hits: [] });
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("7");
    expect(w.text()).toContain("«الزكاة»");
    await w.find(byId("search-text")).setValue("الحج");
    await w.find("form").trigger("submit");
    fails[2]?.(new Error("x"));
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("7");
    expect(w.text()).toContain("«الزكاة»");
  });

  it("reads the hits from the API a page of 20 at a time, by its offset and total, and keeps the page shown", async () => {
    const hit = (node_id: number) => ({ node_id, book_id: 1, book_title: "كتاب", heading: null, numbering_print1: null, part_num: null, page_num: null });
    search.mockImplementation((b: { offset: number }) =>
      Promise.resolve({ total: 65, hits: Array.from({ length: Math.min(20, 65 - b.offset) }, (_, i) => hit(b.offset + i + 1)) }));
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    const hits = () => w.findAll(byId("search-hit")).map((h) => h.attributes("href"));
    expect(hits()).toHaveLength(20);
    const pager = () => w.find(byId("search-pager"));
    expect(pager().find(byId("pager-status")).text()).toBe("الصفحة 1 من 4 | 1–20 من 65");
    await pager().find("[data-page='4']").trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 60, limit: 20 }));
    expect(hits()).toEqual([61, 62, 63, 64, 65].map((n) => `#/node/${n}`));
    expect(pager().find(byId("pager-next")).attributes("disabled")).toBeDefined();
    await pager().find(byId("pager-prev")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 40 }));
    // the screen shown again keeps the page
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(again.find(byId("search-pager")).find(byId("pager-current")).text()).toBe("3");
    expect(again.findAll(byId("search-hit"))[0]?.attributes("href")).toBe("#/node/41");
    // a new search starts from the first page
    await again.find("form").trigger("submit");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 0 }));
    expect(again.find(byId("search-pager")).find(byId("pager-current")).text()).toBe("1");
  });

  it("searches a topic added from the reference screen at once, alone or with words, and drops it", async () => {
    search.mockResolvedValue({ total: 4003, hits: [oneHit] });
    multi.topics = [{ id: 2, title: "كتاب العلم", only: false }];
    multi.pending = true;
    const w = await mountScreen(SearchScreen);
    await flushPromises();
    expect(multi.pending).toBe(false);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "", extra: [], subjects: [{ id: 2, only: false }] }));
    const chip = w.find(byId("search-topic"));
    expect(chip.text()).toContain("كتاب العلم");
    // the line of the count, without the list of the books that hangs at it
    const summary = () => w.find(".summary").findAll(":scope > *:not(.where)").map((e) => e.text()).join(" ").replace(/\s+/g, " ");
    // the topic is all that was asked: nothing to search without it
    expect(summary()).toBe("4,003 نتائج داخل موضوع «كتاب العلم»");
    expect(w.find(byId("search-without")).exists()).toBe(false);
    expect(w.find(byId("search-run")).attributes("disabled")).toBeUndefined();
    // the hit's beginning, nothing marked
    expect(w.find(byId("search-hit")).findAll("mark")).toHaveLength(0);
    // the topic alone, without those under it: searched again
    await chip.find(byId("search-topic-only")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ subjects: [{ id: 2, only: true }] }));
    expect(w.find(byId("search-topic")).text()).toContain("وحده");
    // with words
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", subjects: [{ id: 2, only: true }] }));
    expect(summary()).toBe("4,003 نتائج لـ «الصلاة» داخل موضوع «كتاب العلم» ابحث دون الموضوع (9,000) ومع صورها الأخرى: 9,000");
    expect(counted).toHaveBeenCalledWith(expect.objectContaining({ text: "الصلاة", subjects: [], narrators: [] }));
    // with those under it again, as the next topic will be; taken away: the words alone
    await w.find(byId("search-topic-only")).trigger("click");
    await w.find(byId("search-topic")).find(byId("search-topic-drop")).trigger("click");
    await flushPromises();
    expect(multi.topics).toEqual([]);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", subjects: [] }));
  });

  it("searches the same words without the topics and narrators by a click, and says how many by the tier when it is another", async () => {
    const tiers = (phrase: number, all: number, some: number) => [{ tier: "phrase", count: phrase }, { tier: "all", count: all }, { tier: "some", count: some }];
    search.mockResolvedValue({ total: 30, tiers: tiers(0, 10, 20), hits: [oneHit] });
    counted.mockResolvedValue({ total: 900, tiers: tiers(5, 95, 800), hits: [] });
    const w = await mountScreen(SearchScreen);
    multi.topics = [{ id: 2, title: "كتاب العلم", only: false }];
    multi.narrators = [{ id: 7, name: "مالك" }];
    const without = () => w.find(byId("search-without"));
    const ask = async (words: string) => {
      await w.find(byId("search-text")).setValue(words);
      await w.find("form").trigger("submit");
      await flushPromises();
    };
    await ask("بر الوالدين");
    expect(w.find(".summary").text()).toContain("داخل موضوع «كتاب العلم» وأحاديث الراوي «مالك»");
    expect(without().text()).toBe("ابحث دون هذه الشروط (5 بهذا اللفظ)");
    // some of the words only: no count
    counted.mockResolvedValue({ total: 800, tiers: tiers(0, 0, 800), hits: [] });
    await ask("بر الأقربين");
    expect(without().text()).toBe("ابحث دون هذه الشروط");
    await without().trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "بر الأقربين", subjects: [], narrators: [] }));
    expect([multi.topics, multi.narrators]).toEqual([[], []]);
    expect(without().exists()).toBe(false);
  });

  it("finds a topic as it is typed, says where it sits, and adds it with or without the topics under it", async () => {
    forgetSubjects();
    search.mockResolvedValue({ total: 3, hits: [] });
    const w = await mountScreen(SearchScreen);
    const find = w.find(byId("search-topic-find"));
    await find.trigger("focus");
    await find.setValue("العلم");
    await flushPromises();
    const options = w.findAll(byId("search-topic-option"));
    expect(options.map((o) => o.find(".name").text())).toEqual(["كتاب العلم", "فضل العلم"]);
    expect(options[1]?.find(".sub").text()).toBe("كتاب العلم");
    await find.trigger("keydown", { key: "ArrowDown" });
    await find.trigger("keydown", { key: "Enter" });
    expect(multi.topics).toEqual([{ id: 9, title: "فضل العلم", only: false }]);
    // with no words in the box the topic is a whole question: searched at once
    await flushPromises();
    expect(search).toHaveBeenCalledTimes(1);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "", subjects: [{ id: 9, only: false }] }));
    // without the topics under it, by its chip: the one chosen at once, and the next is taken so too
    await w.find(byId("search-topic-only")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ subjects: [{ id: 9, only: true }] }));
    await find.setValue("العقيدة");
    await find.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(multi.topics.map((t) => [t.id, t.only])).toEqual([[9, true], [68, true]]);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ subjects: [{ id: 9, only: true }, { id: 68, only: true }] }));
    expect(w.findAll(byId("search-topic"))).toHaveLength(2);
  });

  it("says of a narrator found that no chain holds him, his record's shorter name left out", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    forgetNarratorList();
    const w = await mountScreen(SearchScreen);
    const find = w.find(byId("search-narrator-find"));
    await find.trigger("focus");
    await find.setValue("زياد بن سليم");
    await flushPromises();
    vi.runAllTimers();
    await flushPromises();
    const first = w.findAll(byId("search-narrator-option"))[0];
    expect(first?.find(".name").text()).toBe("زياد بن سليم");
    expect(first?.find(".sub").text()).toBe("بلا ترجمة · لا أحاديث له في الأسانيد");
    // found by the name he is known by, which his lineage does not hold; the words on his death cut short
    await find.setValue("الشعبي");
    await flushPromises();
    vi.runAllTimers();
    await flushPromises();
    const known = w.findAll(byId("search-narrator-option"));
    expect(known.map((o) => o.find(".name").text())).toEqual(["الشعبي"]);
    expect(known[0]?.find(".sub").text()).toBe("عامر بن شراحيل · الثالثة · ت 103 هـ قاله الهيثم بن عدي ، ويحيى بن… · 7,809 حديث");
    vi.useRealTimers();
  });

  it("finds a narrator as he is typed, told apart from his namesakes, and searches his hadiths with the rest", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    forgetNarratorList();
    search.mockResolvedValue({ total: 8, hits: [] });
    // in the reader's digits: a number of Ibn Hajar's words too («[8102]»), as the books' text
    const was = prefs.digits;
    prefs.digits = "arabic";
    const w = await mountScreen(SearchScreen);
    const find = w.find(byId("search-narrator-find"));
    await find.trigger("focus");
    await find.setValue("سليمان بن زياد");
    await flushPromises();
    vi.runAllTimers();
    await flushPromises();
    const options = w.findAll(byId("search-narrator-option"));
    expect(options.map((o) => o.find(".name").text())).toEqual(["سليمان بن زياد الصوراني", "سليمان بن زياد الواسطي"]);
    // the likelier one first, each by the name he is known by (his nisba in it), with his generation, death, Ibn
    // Hajar's words and his hadiths' count
    expect(options[0]?.find(".sub").text()).toBe("الخامسة · ت ١١٦ هـ · ثقة · ٢٢ حديث");
    expect(options[1]?.find(".sub").text()).toBe("مقبول [٨١٠٢] · ٢ حديث");
    prefs.digits = was;
    await find.trigger("keydown", { key: "Enter" });
    expect(multi.narrators).toEqual([{ id: 2599, name: "سليمان بن زياد الصوراني" }]);
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "", narrators: [2599], subjects: [] }));
    expect(w.find(byId("search-narrator")).text()).toContain("سليمان بن زياد");
    expect(w.find(".summary").text()).toContain("داخل أحاديث الراوي «سليمان بن زياد الصوراني»");
    await w.find(byId("search-narrator")).find(byId("search-narrator-drop")).trigger("click");
    expect(multi.narrators).toEqual([]);
    expect(w.find(byId("search-total")).exists()).toBe(false);
    vi.useRealTimers();
  });

  it("leaves the words typed and not searched yet to be finished when a condition is picked", async () => {
    forgetSubjects();
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("إنما");
    const find = w.find(byId("search-topic-find"));
    await find.trigger("focus");
    await find.setValue("العقيدة");
    await flushPromises();
    await find.trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(multi.topics).toHaveLength(1);
    expect(search).not.toHaveBeenCalled();
  });

  it("clears the topics with the rest", async () => {
    search.mockResolvedValue({ total: 1, hits: [] });
    const w = await mountScreen(SearchScreen);
    multi.topics = [{ id: 2, title: "كتاب العلم", only: false }];
    await flushPromises();
    expect(search).not.toHaveBeenCalled();
    await w.find(byId("search-clear")).trigger("click");
    expect(multi.topics).toEqual([]);
    expect(w.find(byId("search-topic")).exists()).toBe(false);
  });

  it("searches again with the conditions left when one is taken away, and shows no hits when none is left", async () => {
    search.mockImplementation((b: { text: string; extra: unknown[] }) => Promise.resolve({ total: b.extra.length > 0 ? 571 : 15114, hits: [] }));
    const w = await mountScreen(SearchScreen);
    await also(w, "الصلاة");
    await also(w, "الزكاة");
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("571");
    expect(w.text()).toContain("«الصلاة + الزكاة»");
    // the second condition goes: the search runs again with the first alone
    await w.findAll(byId("search-criterion"))[1]?.find("button").trigger("click");
    await flushPromises();
    expect(w.findAll(byId("search-criterion"))).toHaveLength(1);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", extra: [] }));
    expect(w.find(byId("search-total")).attributes("data-value")).toBe("15114");
    expect(w.text()).toContain("«الصلاة»");
    // the last one goes: nothing is asked, and the hits and the total go with it
    await w.find(byId("search-criterion")).find("button").trigger("click");
    await flushPromises();
    expect(search).toHaveBeenCalledTimes(3);
    expect(w.find(byId("search-total")).exists()).toBe(false);
    expect(w.find(byId("search-clear")).exists()).toBe(false);
  });

  it("clears the phrase, the conditions and the hits after a search, and keeps the options", async () => {
    search.mockResolvedValue({ total: 2, hits: [{ node_id: 5, book_id: 1, book_title: "كتاب", heading: "باب", numbering_print1: "1", part_num: null, page_num: 3 }] });
    const w = await mountScreen(SearchScreen);
    expect(w.find(byId("search-clear")).exists()).toBe(false);
    await w.find(byId("search-text")).setValue("الزكاة");
    await w.find(byId("search-also")).setValue("الصلاة");
    await w.find(byId("search-mode-root")).trigger("click");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.findAll(byId("search-hit"))).toHaveLength(1);
    await w.find(byId("search-clear")).trigger("click");
    expect((w.find(byId("search-text")).element as HTMLInputElement).value).toBe("");
    expect(w.findAll(byId("search-criterion"))).toHaveLength(0);
    expect(w.findAll(byId("search-hit"))).toHaveLength(0);
    expect(w.find(byId("search-total")).exists()).toBe(false);
    expect(w.find(byId("search-run")).attributes("disabled")).toBeDefined();
    expect(w.find(byId("search-mode-root")).attributes("aria-checked")).toBe("true");
  });

  it("keeps the conditions with the hits when the screen is shown again", async () => {
    search.mockResolvedValue({ total: 0, hits: [] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الزكاة");
    // typed and not added: it counts
    await w.find(byId("search-also")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(again.findAll(byId("search-criterion")).map((c) => c.text())).toEqual(["وفيه: الصلاة"]);
    expect(again.text()).toContain("«الزكاة + الصلاة»");
  });

  it("puts the cursor in the empty box after «امسح», and calls no text a hadith of no number", async () => {
    search.mockResolvedValue({ total: 2, hits: [oneHit, { ...oneHit, node_id: 6, numbering_print1: " " }] });
    const w = mount(SearchScreen, { attachTo: document.body });
    await w.find(byId("search-text")).setValue("العلم");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.findAll(`${byId("search-hit")} .meta .num`).map((m) => m.text())).toEqual(["حديث 1", "ج 1 · ص 6", "ج 1 · ص 6"]);
    await w.find(byId("search-clear")).trigger("click");
    expect(document.activeElement).toBe(w.find(byId("search-text")).element);
    w.unmount();
  });

  it("puts the cursor in the words' box when it opens with no hits, not over hits shown again", async () => {
    const w = mount(SearchScreen, { attachTo: document.body });
    await flushPromises();
    expect(document.activeElement).toBe(w.find(byId("search-text")).element);
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    await w.find(byId("search-text")).setValue("العلم");
    await w.find("form").trigger("submit");
    await flushPromises();
    w.unmount();
    (document.activeElement as HTMLElement | null)?.blur();
    const again = mount(SearchScreen, { attachTo: document.body });
    await flushPromises();
    expect(again.findAll(byId("search-hit"))).toHaveLength(1);
    expect(document.activeElement).not.toBe(again.find(byId("search-text")).element);
    again.unmount();
  });

  it("keeps the scope chosen when the search is shown again, and searches in it", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("العمل");
    await w.find("form").trigger("submit");
    await flushPromises();
    await searchIn(w, "الكتب الستة");
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(again.get(byId("search-books")).text()).toBe("في «الكتب الستة»");
    await again.find(byId("search-text")).setValue("العلم");
    await again.find("form").trigger("submit");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ book_ids: [1, 2] }));
    // the clear button leaves the options, the scope among them
    await again.find(byId("search-clear")).trigger("click");
    expect(again.get(byId("search-books")).text()).toBe("في «الكتب الستة»");
    await again.get(byId("search-books-clear")).trigger("click");
  });

  it("offers the phrases searched last on an empty form, each searched again with its options by a click", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    expect(w.find(byId("search-past")).exists()).toBe(false);
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find(byId("search-mode-root")).trigger("click");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(pastSearches.items).toEqual([{ text: "الصلاة", mode: "root", combine: "nearest", misspell: true, scope: null }]);
    // not over hits
    expect(w.find(byId("search-past")).exists()).toBe(false);
    await w.find(byId("search-clear")).trigger("click");
    await w.find(byId("search-mode-exact")).trigger("click");
    const past = w.findAll(byId("search-past-item"));
    expect(past.map((b) => b.text())).toEqual(["الصلاة المطابقة: الجذر"]);
    expect(past[0]?.attributes("title")).toContain("الجذر");
    await past[0]?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", mode: "root" }));
    expect((w.find(byId("search-text")).element as HTMLInputElement).value).toBe("الصلاة");
    expect(w.find(byId("search-total")).exists()).toBe(true);
  });

  it("keeps a past search's topics and narrators, shows them as tags after its phrase and searches with them again", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    multi.topics = [{ id: 2, title: "كتاب العلم", only: true }];
    multi.narrators = [{ id: 1352, name: "يحيى القطان" }];
    await w.find(byId("search-mode-exact")).trigger("click");
    await w.find(byId("search-text")).setValue("النية");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(pastSearches.items[0]).toEqual({
      text: "النية", mode: "exact", combine: "nearest", misspell: true, scope: null,
      topics: [{ id: 2, title: "كتاب العلم", only: true }], narrators: [{ id: 1352, name: "يحيى القطان" }],
    });
    // topics alone, no phrase: a search kept too
    await w.find(byId("search-clear")).trigger("click");
    multi.topics = [{ id: 3, title: "كتاب الإيمان", only: false }];
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(pastSearches.items[0]).toEqual({ text: "", mode: "exact", combine: "nearest", misspell: true, scope: null, topics: [{ id: 3, title: "كتاب الإيمان", only: false }] });
    await w.find(byId("search-clear")).trigger("click");
    const item = w.findAll(byId("search-past-item"))[1];
    expect(item?.findAll(byId("search-past-tag")).map((t) => t.text())).toEqual(["كتاب العلم (وحده)", "يحيى القطان"]);
    expect(item?.attributes("title")).toContain("الموضوع: كتاب العلم (وحده)");
    expect(item?.attributes("title")).toContain("الراوي: يحيى القطان");
    await item?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "النية", subjects: [{ id: 2, only: true }], narrators: [1352] }));
    expect(multi.topics).toEqual([{ id: 2, title: "كتاب العلم", only: true }]);
    multi.topics = [];
    multi.narrators = [];
  });

  it("brings back a past search with its other phrases and its books, says them in its line, and still opens an older one", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    // as an older version kept it: no other phrases, no word of where it searched
    pastSearches.items = [{ text: "الحج", mode: "exact", combine: "nearest", misspell: true }];
    const w = await mountScreen(SearchScreen);
    if (!w.find(byId("search-options")).exists()) await w.find(byId("search-options-toggle")).trigger("click");
    const ask = async (text: string, also: string) => {
      await w.find(byId("search-text")).setValue(text);
      await w.find(byId("search-also")).setValue(also);
      await w.find("form").trigger("submit");
      await flushPromises();
      await w.findComponent(SearchBooks).vm.$emit("scope", "sahihs");
      await flushPromises();
      await w.find(byId("search-clear")).trigger("click");
      await w.findComponent(SearchBooks).vm.$emit("scope", null);
      await flushPromises();
    };
    await ask("الصلاة", "الزكاة");
    await ask("", "الصوم");
    const line = (i: number) => w.findAll(byId("search-past-item"))[i]!;
    expect(line(0).text()).toBe("وفيه: الصومفي الصحيحين");
    expect(line(1).findAll(byId("search-past-also")).map((t) => t.text())).toEqual(["وفيه: الزكاة"]);
    expect(line(1).attributes("title")).toMatch(/وفيه: الزكاة، في الصحيحين$/);
    await line(1).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", book_ids: [1, 2], extra: [expect.objectContaining({ text: "الزكاة" })] }));
    // the older one brings no other phrase with it, and changes nothing of where to search
    await w.find(byId("search-clear")).trigger("click");
    const old = w.findAll(byId("search-past-item")).find((b) => b.text() === "الحج");
    await old?.trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الحج", book_ids: [1, 2], extra: [] }));
    await w.findComponent(SearchBooks).vm.$emit("scope", null);
    await flushPromises();
  });

  it("keeps the results while a result is read, and comes back to them", async () => {
    search.mockResolvedValue({ total: 2, hits: [{ node_id: 5, book_id: 1, book_title: "كتاب", heading: "باب", numbering_print1: "1", part_num: null, page_num: 3 }] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("العلم");
    await w.find("form").trigger("submit");
    await new Promise((r) => setTimeout(r));
    w.unmount();
    const again = await mountScreen(SearchScreen);
    expect(again.findAll(byId("search-hit"))).toHaveLength(1);
    // no part: the page alone
    expect(again.find(byId("search-hit")).text()).not.toContain("ج ");
  });

  it("opens a large card with the hit's whole text, the words searched marked, when the pointer or the keyboard rests on it", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    const card = mount(ReferenceCard);
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الأعمال");
    await w.find("form").trigger("submit");
    await flushPromises();
    await w.find(byId("search-hit")).trigger("focus");
    await flushPromises();
    const rc = card.find(byId("reference-card"));
    expect(rc.exists()).toBe(true);
    expect(rc.classes()).toContain("large");
    expect(card.find(byId("reference-card-title")).text()).toBe("صحيح البخاري 1/6 برقم 1");
    expect(card.find(byId("reference-card-text")).text()).toContain("وإنما لكل امرئ ما نوى");
    expect(card.find(byId("reference-card-text")).findAll("mark").map((m) => m.text())).toEqual(["الأعمال"]);
    // the card's link opens the text with the words marked, as the hit does
    open.mockImplementationOnce(openTab);
    await card.find(byId("reference-card-open")).trigger("click");
    expect(open).toHaveBeenCalledWith("/node/5");
    expect(searchedIn(activeTab())).toMatchObject({ label: "الأعمال", words: { text: "الأعمال", mode: "exact" } });
    card.unmount();
  });

  it("marks the hit opened last when the search is shown again, in the tab's step", async () => {
    search.mockResolvedValue({ total: 2, hits: [oneHit, { ...oneHit, node_id: 9 }] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الأعمال");
    await w.find("form").trigger("submit");
    await flushPromises();
    expect(w.findAll(".opened")).toHaveLength(0);
    await w.findAll(byId("search-hit"))[1]?.trigger("click");
    expect(open).toHaveBeenCalledWith("/node/9");
    w.unmount();
    const again = await mountScreen(SearchScreen);
    const marked = again.findAll(byId("search-hit")).map((h) => h.classes().includes("opened"));
    expect(marked).toEqual([false, true]);
  });
  it("lets the hit's tab follow the results across their pages, and shows the page of the one read last when the search is shown again", async () => {
    const hit = (node_id: number) => ({ ...oneHit, node_id });
    search.mockImplementation((b: { offset: number }) =>
      Promise.resolve({ total: 25, hits: Array.from({ length: Math.min(20, 25 - b.offset) }, (_, i) => hit(b.offset + i + 1)) }));
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("الصلاة");
    await w.find("form").trigger("submit");
    await flushPromises();
    await w.findAll(byId("search-hit"))[19]?.trigger("click");
    w.unmount();
    const trail = trailOf(tabs.active);
    expect(trail).toBeDefined();
    expect(trail!.total).toBe(25);
    expect(positionOf(trail!, 20)).toBe(19);
    // the next result is on the second page, read with the search shown (not with the form changed since)
    expect(await resultAt(trail!, 20)).toBe(21);
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "الصلاة", offset: 20, limit: 20 }));
    // the search's tab shows the second page, the result read last marked (the router is mocked: one tab here)
    const again = await mountScreen(SearchScreen);
    expect(again.find(byId("search-pager")).find(byId("pager-current")).text()).toBe("2");
    expect(again.findAll(byId("search-hit")).map((h) => h.classes().includes("opened"))[0]).toBe(true);
  });
  it("keeps its options and scope for the next start, and says a scope beside the count, cleared by a click", async () => {
    search.mockResolvedValue({ total: 1, hits: [oneHit] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-mode-root")).trigger("click");
    await w.find(byId("search-text")).setValue("العلم");
    await w.find("form").trigger("submit");
    await flushPromises();
    // the user's own scope of that name, in place of the app's
    expect(w.findAll(byId("search-books-option")).map((o) => o.text())).toEqual(["كل الكتب", "الصحيحان", "الكتب الستة"]);
    await searchIn(w, "الكتب الستة");
    expect(JSON.parse(localStorage.getItem("talib.searchOptions") ?? "{}")).toMatchObject({ mode: "root", scope: 4 });
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "العلم", book_ids: [1, 2] }));
    expect(w.get(byId("search-books")).text()).toBe("في «الكتب الستة»");
    await w.get(byId("search-books-clear")).trigger("click");
    await flushPromises();
    expect(search).toHaveBeenLastCalledWith(expect.objectContaining({ text: "العلم", book_ids: null }));
    expect(w.get(byId("search-books")).text()).toBe("في كل الكتب");
    expect(JSON.parse(localStorage.getItem("talib.searchOptions") ?? "{}")).toMatchObject({ scope: null });
    await w.find(byId("search-mode-exact")).trigger("click");
  });

  it("says of each hit what our books say of its soundness, and opens it at all that is said", async () => {
    search.mockResolvedValue({ total: 2, tiers: null, books: 33, hits: [oneHit, { ...oneHit, node_id: 6, book_id: 3, book_title: "سنن أبي داود" }] });
    const w = await mountScreen(SearchScreen);
    await w.find(byId("search-text")).setValue("إنما الأعمال");
    await w.find("form").trigger("submit");
    await flushPromises();
    await new Promise((r) => setTimeout(r, 0));
    await flushPromises();
    const [first, second] = w.findAll(byId("search-hit"));
    expect(first?.get(byId("soundness-book")).text()).toBe("أحد الصحيحين");
    expect(second?.find(byId("soundness-book")).exists()).toBe(false);
    expect(w.findAll(byId("soundness-hit"))).toHaveLength(1);
    await w.get(byId("soundness-sayings")).trigger("click");
    expect(open).toHaveBeenLastCalledWith("/node/6");
    expect(sayingsOf.value).toBe(6);
    sayingsOf.value = null;
  });
});
