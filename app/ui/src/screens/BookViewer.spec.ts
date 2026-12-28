import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen } from "../test-helpers";
import { searchedIn } from "../searched";
import { activeTab, openTab, resetTabs, setStateOf, tabs } from "../tabs";
import { keepPlace, loadRecent, READS, recent } from "../readingPlace";
import { back, go } from "../router";
import { trailOf } from "../results";
import { watchWork } from "../work";
import { startReading } from "../contents";
import { forgetSoundness, sayingsOf } from "../soundness";
import { NO_MATN } from "../copy";
import { forgetMarks } from "../marks";
import { DEFAULT_OPTIONS, keepOptions, readOptions } from "../searchOptions";
import BookViewer from "./BookViewer.vue";
import SoundnessLine from "./SoundnessLine.vue";

const call = vi.fn();
const sent = vi.fn();
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: (...a: unknown[]) => call(...a),
  post: (...a: unknown[]) => sent(...a),
}));

/** 23 hits of «متروك» in book 1: the API's page asked (offset, limit). */
const hitsOf = (offset: number, limit: number) => ({
  total: 23,
  hits: Array.from({ length: Math.min(limit, 23 - offset) }, (_, i) => ({
    node_id: 100 + offset + i, book_id: 1, book_title: "صحيح البخاري", heading: `باب ${offset + i + 1}`,
    numbering_print1: null, part_num: 2, page_num: 30 + offset + i,
  })),
});

const node = {
  id: 6, book_id: 1, book_title: "صحيح البخاري", parent_id: 2, is_leaf: true, is_paragraph: true,
  content: "<مسألة>قال <راوي ربط=\"51\">أبو</راوي> نص</مسألة>", tarf: "ط", part_num: 1, page_num: 7, services_mask: 1,
  hadith: { numbering_original: null, numbering_print1: "1", numbering_print2: null, compiler_id: null, takhreej_books: [] },
  ordinal_in_book: 6, next_paragraph: 7, prev_paragraph: null, paragraph_id: 6, section_text: null, chapter_text: null,
};

/** What the server says matched: «متروك» in the text of 100, «نص» in that of 6. */
const MARKS: Record<number, { start: number; end: number; word: number }[]> = {
  6: [{ start: 37, end: 39, word: 0 }],
  100: [{ start: 14, end: 19, word: 0 }],
};
const searches = () => sent.mock.calls.filter(([path]) => path === "/v1/search").map(([, body]) => body);

describe("BookViewer", () => {
  beforeEach(() => {
    call.mockReset();
    call.mockImplementation((path: string) => {
      switch (path) {
        case "/v1/nodes/{id}": return Promise.resolve(node);
        case "/v1/books/{id}": return Promise.resolve({ title: "صحيح البخاري" });
        case "/v1/books/{book}/nodes/{node}/headings": return Promise.resolve([{ id: 2, is_leaf: false, tarf: "كتاب بدء الوحي" }]);
        case "/v1/nodes/{id}/ancestors": return Promise.resolve([{ id: 2, is_leaf: false, tarf: "كتاب بدء الوحي" }]);
        case "/v1/hadith/{id}/services": return Promise.resolve([{ bit: 0, code: "takhreej", name: "التخريج" }]);
        case "/v1/nodes/texts": return Promise.resolve([{ id: 100, content: "<مسألة>قال هو متروك الحديث</مسألة>" }]);
        default: return Promise.resolve([]);
      }
    });
    sent.mockReset();
    sent.mockImplementation((path: string, body: { offset: number; limit: number; nodes: number[] }) => Promise.resolve(
      path === "/v1/search" ? hitsOf(body.offset, body.limit) : body.nodes.map((n) => ({ node_id: n, marks: MARKS[n] ?? [] })),
    ));
    forgetMarks();
    window.location.hash = "#/node/6";
  });

  it("names the kind of the hadith, and nothing when its text gives none", async () => {
    const texts: [string, string | null][] = [
      ['<مسألة><حديث تخصيص="قولية" نوع="مرفوع">نص</حديث></مسألة>', "حديث مرفوع للنبي صلى الله عليه وسلم · سنة قولية"],
      ['<مسألة><حديث نوع="مرفوع_حكما">نص</حديث></مسألة>', "حديث له حكم الرفع"],
      // two in one text, in the order of the kinds; «رواية_أخرى» has no name
      ['<حديث نوع="موقوف">أ</حديث><حديث نوع="رواية_أخرى">ب</حديث><حديث نوع="مقطوع">ج</حديث>', "حديث مقطوع · حديث موقوف"],
      ['<حديث نوع="قاعدة">أ</حديث> <متن نوع="مرفوع">ب</متن>', null],
    ];
    for (const [content, kind] of texts) {
      const usual = call.getMockImplementation();
      call.mockImplementation((path: string, ...rest: unknown[]) => (path === "/v1/nodes/{id}" ? Promise.resolve({ ...node, content }) : usual?.(path, ...rest)));
      const w = mount(BookViewer);
      await flushPromises();
      const shown = w.find(byId("viewer-kind"));
      expect(shown.exists() ? shown.text() : null).toBe(kind);
      w.unmount();
    }
  });

  /** The reader in the page, where the window hears the work in it (work.ts). */
  async function inPage() {
    const w = mount(BookViewer, { attachTo: document.body });
    await flushPromises();
    return w;
  }

  /** The reader with «متروك» searched in its box. */
  async function searched(mounted = () => mountScreen(BookViewer)) {
    const w = await mounted();
    await w.find(byId("viewer-search")).setValue("متروك");
    await w.find(byId("viewer-search")).trigger("submit");
    await flushPromises();
    return w;
  }

  it("heads the tiers of the nearest search in the book, and leads with the nearest", async () => {
    const tiers = [{ tier: "phrase", count: 1 }, { tier: "all", count: 0 }, { tier: "some", count: 22 }];
    sent.mockImplementation((_path: string, body: { offset: number; limit: number }) => Promise.resolve({ ...hitsOf(body.offset, body.limit), tiers }));
    const w = await mountScreen(BookViewer);
    await w.find(byId("viewer-search")).setValue("متروك الحديث");
    await w.find(byId("viewer-search")).trigger("submit");
    await flushPromises();
    const panel = w.find(byId("viewer-search-results"));
    expect(panel.find(byId("viewer-search-total")).attributes("data-value")).toBe("1");
    expect(panel.findAll(byId("search-tier")).map((t) => t.attributes("data-tier"))).toEqual(["phrase", "some"]);
  });

  it("has the contents folded for a text reached from elsewhere, shown for a book opened to be read, folded by work in the text", async () => {
    const stop = watchWork();
    const after = async (css: string) => {
      await w.find(css).trigger("click");
      await new Promise((done) => setTimeout(done, 0));
      await flushPromises();
      return button().attributes("aria-label");
    };
    // the choice is the tab's: a tab of its own for each
    const opened = async (path: string) => {
      openTab(path);
      return await inPage();
    };
    const button = () => w.find(byId("viewer-toggle-tree"));
    let w = await opened("/node/60");
    expect(button().attributes("aria-label")).toBe("إظهار الفهرس");
    expect(await after(byId("viewer-toggle-tree"))).toBe("إخفاء الفهرس");
    // a click in the contents keeps them, one in the text folds them
    expect(await after(byId("viewer-tree-item"))).toBe("إخفاء الفهرس");
    expect(await after(byId("viewer-bigger"))).toBe("إظهار الفهرس");
    // the tab built anew has them as they were left
    w.unmount();
    w = await inPage();
    expect(button().attributes("aria-label")).toBe("إظهار الفهرس");
    w.unmount();
    // opened to be read, in a window with the room for them (jsdom's is narrow)
    window.innerWidth = 1280;
    openTab("/node/66");
    startReading(activeTab().id);
    window.innerWidth = 1024;
    w = await inPage();
    expect(button().attributes("aria-label")).toBe("إخفاء الفهرس");
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true }));
    await new Promise((done) => setTimeout(done, 0));
    await flushPromises();
    expect(button().attributes("aria-label")).toBe("إظهار الفهرس");
    stop();
    resetTabs("/node/6");
  });

  it("shows the hits again by «النتائج», though the click is in the text", async () => {
    const stop = watchWork();
    const answers = call.getMockImplementation()!;
    call.mockImplementation((path: string, asked: { id: number }) => (path === "/v1/nodes/{id}" ? Promise.resolve({ ...node, id: asked.id }) : answers(path, asked)));
    const w = await searched(inPage);
    await w.find(byId("viewer-search-hit")).trigger("click");
    await flushPromises();
    const folded = () => w.find(byId("viewer-toggle-tree")).attributes("aria-label") === "إظهار الفهرس";
    expect(folded()).toBe(false);
    await w.find(byId("viewer-bigger")).trigger("click");
    await new Promise((done) => setTimeout(done, 0));
    expect(folded()).toBe(true);
    await w.find(byId("results-list")).trigger("click");
    await new Promise((done) => setTimeout(done, 0));
    expect(folded()).toBe(false);
    stop();
  });

  it("searches the book in place: its hits beside the text, with their place and the word marked", async () => {
    const w = await searched();
    expect(window.location.hash).toBe("#/node/6");
    expect(sent).toHaveBeenCalledWith("/v1/search", expect.objectContaining({ text: "متروك", book_ids: [1], offset: 0, limit: 20 }));
    // بحث نصي's options: the nearest first, a spelling forgiven
    expect(sent).toHaveBeenCalledWith("/v1/search", expect.objectContaining({ combine: "nearest", misspell: true }));
    const panel = w.find(byId("viewer-search-results"));
    expect(panel.find(byId("viewer-search-total")).attributes("data-value")).toBe("23");
    const hits = panel.findAll(byId("viewer-search-hit"));
    expect(hits).toHaveLength(20);
    expect(hits[0]?.text()).toContain("ج 2 · ص 30");
    expect(hits[0]?.text()).toContain("باب 1");
    expect(hits[0]?.find("mark").text()).toBe("متروك");
    expect(w.find(byId("viewer-tree")).isVisible()).toBe(false);
    expect(searchedIn(activeTab())?.label).toBe("متروك");
  });

  it("goes to the next hadith by the left arrow, and not when the arrow moved a choice or is typed in a box", async () => {
    const w = await searched();
    const arrow = async (el: Element | null | undefined) => {
      el?.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true, cancelable: true }));
      await flushPromises();
      return window.location.hash;
    };
    expect(await arrow(w.find(byId("viewer-search")).element)).toBe("#/node/6");
    expect(await arrow(w.find(byId("viewer-search-mode-exact")).element)).toBe("#/node/6");
    expect(w.find(byId("viewer-search-mode-exact")).attributes("aria-checked")).toBe("false");
    expect(await arrow(document.body)).toBe("#/node/7");
  });

  it("marks in the text shown the words the search matched, until the person takes the marks off", async () => {
    const w = await searched();
    const marked = () => w.find(byId("viewer-content")).findAll("mark").map((m) => m.text());
    expect(marked()).toEqual(["نص"]);
    await w.find(byId("viewer-unmark")).trigger("click");
    await flushPromises();
    expect(marked()).toEqual([]);
    expect(w.find(byId("viewer-unmark")).exists()).toBe(false);
  });

  it("goes to a hit in the same tab, keeps the hits, and follows them from the result bar", async () => {
    const w = await searched();
    await w.findAll(byId("viewer-search-hit"))[2]?.trigger("click");
    expect(window.location.hash).toBe("#/node/102");
    expect(w.find(byId("viewer-search-results")).exists()).toBe(true);
    const trail = trailOf(activeTab().id);
    expect(trail?.total).toBe(23);
    expect(trail?.ids[2]).toBe(102);
    expect(await trail?.more?.(20)).toEqual([120, 121, 122]);
  });

  it("closes the hits by Escape, the contents shown again; a new mode searches again", async () => {
    const w = await searched();
    await w.find(byId("viewer-search-mode-root")).trigger("click");
    await flushPromises();
    expect(searches().at(-1)).toMatchObject({ mode: "root", book_ids: [1] });
    // the text shown is marked by the new mode
    expect(sent).toHaveBeenCalledWith("/v1/search/marks", expect.objectContaining({ mode: "root", text: "متروك", nodes: [6] }));
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await flushPromises();
    expect(w.find(byId("viewer-search-results")).exists()).toBe(false);
    expect(w.find(byId("viewer-tree")).isVisible()).toBe(true);
  });

  it("searches the words in the box in the mode chosen, not searched yet or not, and an empty box only sets it", async () => {
    const w = await searched();
    const modeAsked = (): unknown[] => sent.mock.calls.filter(([p]) => p === "/v1/search").map(([, b]) => [b.text, b.mode]);
    await w.find(byId("viewer-search")).setValue("ضعيف");
    await w.find(byId("viewer-search-mode-stem")).trigger("click");
    await flushPromises();
    expect(modeAsked().at(-1)).toEqual(["ضعيف", "stem"]);
    const n = modeAsked().length;
    await w.find(byId("viewer-search")).setValue("");
    await w.find(byId("viewer-search-mode-root")).trigger("click");
    await flushPromises();
    expect(modeAsked()).toHaveLength(n);
    expect(w.find(byId("viewer-search-mode-root")).attributes("aria-checked")).toBe("true");
    await w.find(byId("viewer-search")).setValue("متروك");
    await w.find(byId("viewer-search")).trigger("submit");
    await flushPromises();
    expect(modeAsked().at(-1)).toEqual(["متروك", "root"]);
  });

  it("says the options of بحث نصي it follows when they are not the usual ones, and the cross of each gives it up here", async () => {
    const keep = (o: object) => keepOptions({ ...DEFAULT_OPTIONS, ...o });
    const chips = (w: Awaited<ReturnType<typeof searched>>) => w.findAll(`${byId("viewer-search-results")} .cond`).map((c) => c.text());
    keep({ combine: "phrase", misspell: false });
    const w = await searched();
    // the matching of the tab's searches before
    await w.find(byId("viewer-search-mode-exact")).trigger("click");
    await flushPromises();
    expect(chips(w)).toEqual(["الكلمات: عبارة", "دون تجاوز الأخطاء الإملائية"]);
    expect(searches().at(-1)).toMatchObject({ mode: "exact", combine: "phrase", misspell: false });
    // the words the hits are of are searched again, though the box was emptied
    await w.find(byId("viewer-search")).setValue("");
    await w.find(byId("viewer-search-chip-combine-drop")).trigger("click");
    await flushPromises();
    expect(searches().at(-1)).toMatchObject({ text: "متروك", combine: "nearest", misspell: false });
    expect(chips(w)).toEqual(["دون تجاوز الأخطاء الإملائية"]);
    await w.find(byId("viewer-search-chip-misspell-drop")).trigger("click");
    await flushPromises();
    expect(chips(w)).toEqual([]);
    // given up for the next words too, and still kept in بحث نصي
    const next = async (words: string) => {
      await w.find(byId("viewer-search")).setValue(words);
      await w.find(byId("viewer-search")).trigger("submit");
      await flushPromises();
    };
    await next("ضعيف");
    expect(searches().at(-1)).toMatchObject({ text: "ضعيف", combine: "nearest", misspell: true });
    expect(readOptions()).toMatchObject({ combine: "phrase", misspell: false });
    // another chosen there is followed again
    keep({ combine: "all" });
    await next("ثقة");
    expect(searches().at(-1)).toMatchObject({ combine: "all", misspell: true });
    expect(chips(w)).toEqual(["الكلمات: كل الكلمات"]);
    // the matching chosen beside the hits is one of them
    await w.find(byId("viewer-search-mode-root")).trigger("click");
    await flushPromises();
    expect(chips(w)).toEqual(["المطابقة: الجذر", "الكلمات: كل الكلمات"]);
    await w.find(byId("viewer-search-chip-mode-drop")).trigger("click");
    await flushPromises();
    expect(searches().at(-1)).toMatchObject({ text: "ثقة", mode: "exact" });
    expect(w.find(byId("viewer-search-mode-exact")).attributes("aria-checked")).toBe("true");
    keep({});
  });

  it("offers the full search as a second way", async () => {
    const w = await searched();
    await w.find(byId("viewer-search-full")).trigger("click");
    expect(window.location.hash).toBe(`#/search/${encodeURIComponent("متروك")}/1`);
  });

  it("shows the text of the node with its number and page", async () => {
    const w = await mountScreen(BookViewer);
    expect(w.find(byId("viewer-title")).text()).toBe("صحيح البخاري");
    expect(w.find(byId("viewer-number")).text()).toBe("حديث 1");
    expect(w.find(byId("viewer-content")).text()).toContain("قال أبو نص");
    expect(w.find(byId("viewer-page")).text()).toContain("صفحة 7");
  });

  it("marks the passages the address names and brings the first into view", async () => {
    const base = call.getMockImplementation();
    const entry = '<مسألة>قال <نقد ربط="49003698" نوع="الراوي">وقال ابن سعد : سمع من شعبة</نقد> مات</مسألة>';
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/nodes/{id}" ? Promise.resolve({ ...node, content: entry }) : base?.(path, params));
    const into = vi.spyOn(Element.prototype, "scrollIntoView").mockImplementation(() => undefined);
    window.location.hash = "#/node/6/49003698";
    const w = await mountScreen(BookViewer);
    await new Promise((r) => setTimeout(r, 20));
    expect(w.find(byId("viewer-passage")).text()).toBe("وقال ابن سعد : سمع من شعبة");
    expect(into).toHaveBeenCalledWith({ block: "center" });
    into.mockRestore();
  });

  it("makes a narrator in the text a link", async () => {
    const w = await mountScreen(BookViewer);
    expect(w.find(byId("text-narrator-51")).exists()).toBe(true);
  });

  it("disables previous at the first paragraph and lists the services of a hadith", async () => {
    const w = await mountScreen(BookViewer);
    expect(w.find(byId("viewer-previous")).attributes("disabled")).toBeDefined();
    expect(w.find(byId("viewer-next")).attributes("disabled")).toBeUndefined();
    expect(w.find(byId("services-takhreej")).exists()).toBe(true);
  });

  it("has one pair of previous and next, over the box that scrolls and moved by nothing in it", async () => {
    const w = await mountScreen(BookViewer);
    expect(w.findAll(byId("viewer-next"))).toHaveLength(1);
    const reader = w.get(".reader");
    expect(reader.findAll(`${byId("viewer-next")}, ${byId("viewer-previous")}`)).toHaveLength(0);
    // the wheel over the pair is the text's
    const by = vi.fn();
    reader.element.scrollBy = by;
    await w.get(byId("viewer-next")).trigger("wheel", { deltaY: 120 });
    expect(by).toHaveBeenCalledWith(0, 120);
    // the page stands before the pair, and on the card that is printed
    expect(w.get(".page .print-only").text()).toContain(w.get(byId("viewer-page")).text());
  });

  it("gives the keys that scroll to the text when the focus is on the bar over it, and no others", async () => {
    const w = await mountScreen(BookViewer);
    document.body.append(w.element);
    const next = w.get<HTMLElement>(byId("viewer-next"));
    next.element.focus();
    await next.trigger("keydown", { key: "Enter" });
    expect(document.activeElement).toBe(next.element);
    await next.trigger("keydown", { key: "PageDown" });
    expect(document.activeElement).toBe(w.get(".reader").element);
    w.unmount();
  });

  it("reads what a heading holds a page at a time", async () => {
    const base = call.getMockImplementation();
    const held = Array.from({ length: 160 }, (_, i) => ({ id: 100 + i, is_leaf: true, tarf: `باب ${i + 1}` }));
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/books/{book}/nodes/{node}/headings" ? Promise.resolve(held)
      : path === "/v1/nodes/{id}" ? Promise.resolve({ ...node, is_leaf: false, is_paragraph: false })
      : base?.(path, params));
    const w = await mountScreen(BookViewer);
    const rows = () => w.find(byId("viewer-under")).findAll("a").map((a) => a.text());
    expect(rows()).toHaveLength(50);
    const pager = w.find(byId("viewer-under-pager"));
    expect(pager.find(byId("pager-status")).text()).toBe("الصفحة 1 من 4 | 1–50 من 160");
    await pager.find("[data-page='4']").trigger("click");
    expect(rows()).toEqual(held.slice(150).map((h) => h.tarf));
  });

  it("prints the hadith from its button", async () => {
    const print = vi.fn();
    vi.stubGlobal("print", print);
    const w = await mountScreen(BookViewer);
    await w.find(byId("viewer-print")).trigger("click");
    expect(print).toHaveBeenCalled();
    vi.unstubAllGlobals();
  });

  it("names the text picked in the contents in the route", async () => {
    const w = await mountScreen(BookViewer);
    await new Promise((r) => setTimeout(r, 20));
    await w.find('[data-robotframework-id="viewer-tree-item"]').trigger("click");
    expect(window.location.hash).toBe("#/node/2");
  });

  it("opens a book at its first text, and the route names that text", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/books/{book}/nodes/{node}/children" ? Promise.resolve([{ id: 2, paragraph: 6 }]) : base?.(path, params),
    );
    window.location.hash = "#/book/1";
    await new Promise((r) => setTimeout(r, 20));
    const w = await mountScreen(BookViewer);
    await new Promise((r) => setTimeout(r, 20));
    expect(window.location.hash).toBe("#/node/6");
    expect(w.find(byId("viewer-number")).text()).toContain("1");
    expect(call.mock.calls.filter(([p]) => p === "/v1/nodes/{id}")).toEqual([["/v1/nodes/{id}", { id: 6 }]]);
    expect(call).toHaveBeenCalledWith("/v1/books/{book}/nodes/{node}/children", { book: 1, node: 0 });
  });

  it("shows the text asked last, whatever order the answers come in", async () => {
    const base = call.getMockImplementation();
    const held = new Map<number, () => void>();
    call.mockImplementation((path: string, params: { id: number }) =>
      path === "/v1/nodes/{id}"
        ? new Promise((r) => held.set(params.id, () => r({ ...node, id: params.id, hadith: { ...node.hadith, numbering_print1: String(params.id) } })))
        : base?.(path, params),
    );
    const w = await mountScreen(BookViewer);
    window.location.hash = "#/node/9";
    await new Promise((r) => setTimeout(r, 20));
    held.get(9)?.();
    await new Promise((r) => setTimeout(r, 20));
    held.get(6)?.();
    await new Promise((r) => setTimeout(r, 20));
    expect(w.find(byId("viewer-number")).text()).toContain("9");
  });

  describe("the line of soundness", () => {
    const scrolled = vi.fn();
    beforeEach(() => {
      forgetSoundness();
      scrolled.mockReset();
      Element.prototype.scrollIntoView = scrolled;
      const others = call.getMockImplementation();
      call.mockImplementation((path: string, q: unknown) => {
        if (path === "/v1/hadith/soundness") return Promise.resolve([{ id: 6, in_sahih: true, origins: [], rulings: [], others: 2, others_by: null, more: [] }]);
        if (path === "/v1/hadith/{id}/services") return Promise.resolve([{ bit: 0, code: "takhreej", name: "التخريج" }, { bit: 1, code: "grade", name: "الحكم على الحديث" }]);
        return others?.(path, q);
      });
    });
    const settled = async () => {
      await new Promise((r) => setTimeout(r, 60));
      await flushPromises();
    };
    const service = (w: Awaited<ReturnType<typeof mountScreen>>) => w.get(byId("services-kinds")).get("[aria-pressed=true], [aria-selected=true], .active, .on").text();

    it("is under the hadith, and opens all that is said of it below", async () => {
      const w = await mountScreen(BookViewer);
      await settled();
      expect(w.get(byId("soundness-text")).text()).toContain("في صحيح البخاري، أحد الصحيحين");
      await w.get(byId("services-takhreej")).trigger("click");
      await w.get(byId("soundness-sayings")).trigger("click");
      await settled();
      expect(service(w)).toBe("الحكم على الحديث");
      expect(scrolled.mock.contexts.at(-1)).toBe(w.get(byId("services-panel")).element);
    });

    it("opens another route at the criticism of it", async () => {
      const w = await mountScreen(BookViewer);
      await settled();
      w.getComponent(SoundnessLine).vm.$emit("sayings", 9);
      await settled();
      expect(sayingsOf.value).toBe(9);
      expect(location.hash).toBe("#/node/9");
      sayingsOf.value = null;
    });

    it("opens at what is said when the results ask it, once", async () => {
      sayingsOf.value = 6;
      const w = await mountScreen(BookViewer);
      await settled();
      expect(sayingsOf.value).toBeNull();
      expect(service(w)).toBe("الحكم على الحديث");
      expect(scrolled.mock.contexts.at(-1)).toBe(w.get(byId("services-panel")).element);
    });
  });

  it("copies by one button: the hadith, its matn alone (or why not), its takhreej", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    call.mockImplementation((path: string) => Promise.resolve(path === "/v1/nodes/{id}" ? { ...node, content: "<مسألة>حدثنا <متن>إنما الأعمال</متن></مسألة>" } : []));
    const w = await mountScreen(BookViewer);
    await w.get(byId("viewer-copy")).trigger("click");
    await flushPromises();
    await w.get(byId("viewer-copy-matn")).trigger("click");
    await flushPromises();
    expect(writeText).toHaveBeenCalledWith("إنما الأعمال\n\n(صحيح البخاري، حديث 1، جزء 1 صفحة 7)");
    expect(w.get(byId("viewer-copy-said")).text()).toBe("نُسخ المتن");
    call.mockImplementation((path: string) => Promise.resolve(path === "/v1/nodes/{id}" ? node : []));
    const untagged = await mountScreen(BookViewer);
    await untagged.get(byId("viewer-copy")).trigger("click");
    await flushPromises();
    expect(untagged.get(byId("viewer-copy-matn")).attributes()).toMatchObject({ disabled: "" });
    expect(untagged.get(byId("viewer-copy-matn")).text()).toContain(NO_MATN);
  });

  describe("the reading place", () => {
    const bukhari = { id: 1, title: "صحيح البخاري" };
    const kept = () => recent.items.map((r) => [r.id, r.also?.id]);
    beforeEach(async () => {
      // the address set above has made its step
      await new Promise((done) => setTimeout(done, 0));
      resetTabs("/node/6");
      localStorage.removeItem("talib.recent");
      loadRecent();
      call.mockImplementation((path: string, p?: { id?: number }) =>
        Promise.resolve(path === "/v1/nodes/{id}" ? { ...node, id: p?.id, next_paragraph: (p?.id ?? 0) + 1 } : path === "/v1/books/{id}" ? { title: bukhari.title } : []));
    });
    const next = async (w: Awaited<ReturnType<typeof mountScreen>>) => {
      await w.find(byId("viewer-next")).trigger("click");
      await flushPromises();
    };

    it("moves by going on in the reader opened to read, and back with it", async () => {
      setStateOf(tabs.active, READS, { book: 1, slot: "place" });
      const w = await mountScreen(BookViewer);
      expect(kept()).toEqual([]);
      await next(w);
      expect(kept()).toEqual([[7, undefined]]);
      await next(w);
      back();
      await flushPromises();
      expect(kept()).toEqual([[7, undefined]]);
      // another text opened in the tab (a hit of the search in the book) is not reading
      go("/node/50");
      await flushPromises();
      expect(kept()).toEqual([[7, undefined]]);
    });

    it("stays when a text is looked up, and going on from it is the second place", async () => {
      keepPlace(bukhari, "place", { id: 3, number: "3", title: "" });
      const w = await mountScreen(BookViewer);
      expect(kept()).toEqual([[3, undefined]]);
      await next(w);
      await next(w);
      expect(kept()).toEqual([[3, 8]]);
    });

    it("begins by going on from a text looked up in a book without one", async () => {
      const w = await mountScreen(BookViewer);
      expect(kept()).toEqual([]);
      await next(w);
      expect(kept()).toEqual([[7, undefined]]);
      expect(JSON.parse(localStorage.getItem("talib.recent") ?? "")).toEqual([{ id: 7, number: "1", title: "ط", line: 0, part: null, page: 7, book: bukhari.title, bookId: 1 }]);
    });
  });
});
