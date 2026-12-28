import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, gradesOf, mountScreen } from "../test-helpers";
import { forgetNames } from "../names";
import { has } from "../arabic";
import { resetTabs } from "../tabs";
import ScholarsScreen from "./ScholarsScreen.vue";

const call = vi.fn();
const REF = { node_id: 755060, book_id: 75, book_title: "العلل الواردة في الأحاديث النبوية", part: 7, page: 111, hadith_number: null, link_ids: [75012442] };
const SAY_REF = { node_id: 450702, book_id: 48, book_title: "تهذيب الكمال", part: 20, page: 195, hadith_number: null, link_ids: [480480814] };
const TOPIC_REF = { node_id: 746467, book_id: 70, book_title: "مقدمة ابن الصلاح", part: 1, page: 265, hadith_number: null, link_ids: [70001001] };
/** A scholar's verdicts as the server pages and filters them (by the window's rule). */
type V = { hadith_id: number; judgment_id: number; text: string | null };
const served = (list: V[], p: { offset?: number; limit?: number; filter?: string }) => {
  const found = list.filter((v) => has(v.text, p.filter ?? ""));
  const from = p.offset ?? 0;
  return Promise.resolve({ total: found.length, verdicts: found.slice(from, from + (p.limit ?? 20)) });
};
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => call(...a) }));
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

describe("ScholarsScreen", () => {
  beforeEach(() => {
    resetTabs("/scholars");
    open.mockReset();
    call.mockReset();
    forgetNames();
    call.mockImplementation((path: string, params: { offset?: number; limit?: number; filter?: string; ids?: string }) => {
      switch (path) {
        case "/v1/narrators/grades":
          return Promise.resolve(gradesOf({ ids: params.ids ?? "" }));
        case "/v1/judgments/scholars":
          return Promise.resolve([{ id: 44, name: "إبراهيم النخعي" }]);
        case "/v1/judgments/scholars/{scholar}/verdicts":
          return served([{ hadith_id: 5, judgment_id: 50, text: "صحيح" }, { hadith_id: 6, judgment_id: 60, text: "ضعيف" }], params);
        case "/v1/judgments":
          return Promise.resolve([{ id: 50, scholar_id: 44, text: "صحيح", link_id: 8, scholar_name: "إبراهيم النخعي", refs: [REF] }]);
        case "/v1/sayings":
          return Promise.resolve([
            { say_id: 1, narrator_id: 3, critic_id: 1, critic_name: "يحيى بن معين", scholar_id: 7006, text: "قال: ثقة", sort: 1, refs: [SAY_REF] },
            { say_id: 1, narrator_id: 3, critic_id: 2, critic_name: "أحمد", scholar_id: 484, text: "قال: ثقة", sort: 1, refs: [SAY_REF] },
            { say_id: 9, narrator_id: 3, critic_id: 3, critic_name: "النسائي", scholar_id: 9712, text: "ثقة", sort: 1, refs: [] },
          ]);
        case "/v1/nodes/cards":
          return Promise.resolve([{ id: 5, book_id: 1, book_title: "كتاب", tarf: "ط", number: "1" }, { id: 6, book_id: 1, book_title: "كتاب", tarf: "ي", number: null }]);
        case "/v1/critics/scholars":
          return Promise.resolve([{ scholar_id: 7006, name: "يحيى بن معين", sayings: 2 }]);
        case "/v1/critics/scholars/{scholar}/sayings":
          return Promise.resolve([{ id: 1, narrator_id: 3, text: "قال: ثقة" }]);
        case "/v1/narrators/names":
          return Promise.resolve([{ id: 3, name: "آدم بن علي" }, { id: 13975, name: "ابن الصلاح" }]);
        case "/v1/topics/scholars":
          return Promise.resolve([{ scholar_id: 13975, sayings: 1 }]);
        case "/v1/topics/scholars/{scholar}":
          return Promise.resolve([{ topic_node_id: 25, text: "المنقطع" }]);
        case "/v1/topics/{topic}/sayings":
          return Promise.resolve([{ topic_node_id: 25, scholar_id: 13975, text: "المنقطع ما روي عن التابعي", service_node_id: 7, link_id: 1, refs: [TOPIC_REF] }]);
        case "/v1/jarh-terms":
          return Promise.resolve([{ id: 1, text: "ثقة", sort: 1, is_taqrib: true }]);
        case "/v1/jarh-terms/{term}/narrators":
          return Promise.resolve([{ narrator_id: 3, say_id: 1 }, { narrator_id: 3, say_id: 9 }]);
        default:
          return Promise.resolve([]);
      }
    });
    window.location.hash = "#/scholars/judgments";
  });

  it("shows the verdicts of the scholar that is chosen", async () => {
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("scholars-total")).attributes("data-value")).toBe("2");
    expect(w.findAll(byId("scholars-item"))).toHaveLength(2);
    expect(w.text()).toContain("صحيح");
  });

  it("keeps the filter, the scholar and the hadith opened when the screen is drawn anew (back from the hadith's tab)", async () => {
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-filter")).setValue("النخعي");
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    await w.findAll(byId("scholars-hadith"))[1]?.trigger("click");
    expect(open).toHaveBeenCalledWith("/node/6");
    w.unmount();
    const again = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    expect((again.find(byId("scholars-filter")).element as HTMLInputElement).value).toBe("النخعي");
    expect(again.find(byId("scholars-row")).classes()).toContain("on");
    expect(again.findAll(byId("scholars-item")).map((c) => c.classes().includes("opened"))).toEqual([false, true]);
  });

  it("shows each verdict's reference, read for its page by the judgments' ids", async () => {
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(call).toHaveBeenCalledWith("/v1/judgments", { ids: "50,60" });
    const [first, second] = w.findAll(byId("scholars-item"));
    const ref = first?.find(byId("scholars-ref"));
    expect(ref?.text()).toBe("العلل الواردة في الأحاديث النبوية 7/111");
    expect(ref?.attributes("href")).toBe("#/node/755060/75012442");
    // the hadith is its own link, beside the reference
    expect(first?.find(byId("scholars-hadith")).attributes("href")).toBe("#/node/5");
    expect(second?.find(byId("scholars-ref")).exists()).toBe(false);
  });

  it("says when the scholars' filter matches no name", async () => {
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("no-match")).exists()).toBe(false);
    await w.find(byId("scholars-filter")).setValue("مالك");
    await new Promise((r) => setTimeout(r));
    expect(w.findAll(byId("scholars-row"))).toHaveLength(0);
    expect(w.find(byId("no-match")).text()).toBe("لا نتائج تطابق «مالك».");
  });

  it("filters the verdicts by their text on the server, the count unknown until it answers", async () => {
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(call).toHaveBeenCalledWith("/v1/judgments/scholars/{scholar}/verdicts", { scholar: 44, offset: 0, limit: 20 });
    await w.find(byId("scholars-row-filter")).setValue(" ضعيف ");
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("scholars-total")).attributes("data-value")).toBeUndefined();
    expect(w.find(byId("scholars-total")).text()).toBe("…");
    await new Promise((r) => setTimeout(r, 200));
    await new Promise((r) => setTimeout(r));
    expect(call).toHaveBeenCalledWith("/v1/judgments/scholars/{scholar}/verdicts", { scholar: 44, offset: 0, limit: 20, filter: "ضعيف" });
    expect(w.find(byId("scholars-total")).attributes("data-value")).toBe("1");
    expect(w.findAll(byId("scholars-item"))).toHaveLength(1);
  });

  it("shows the sayings on narrators with the name of the narrator", async () => {
    window.location.hash = "#/scholars/critics";
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(w.text()).toContain("آدم بن علي");
    expect(w.text()).toContain("ثقة");
    expect(call).toHaveBeenCalledWith("/v1/sayings", { ids: "1" });
    const ref = w.find(byId("scholars-item")).find(byId("scholars-ref"));
    expect(ref.text()).toBe("تهذيب الكمال 20/195");
    expect(ref.attributes("href")).toBe("#/node/450702/480480814");
  });

  it("counts the narrators of a term once", async () => {
    window.location.hash = "#/scholars/terms";
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("scholars-total")).attributes("data-value")).toBe("1");
  });

  it("shows under a narrator of a term the sayings that gave it, their critics together, with their references", async () => {
    window.location.hash = "#/scholars/terms";
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    expect(call).toHaveBeenCalledWith("/v1/sayings", { ids: "1,9" });
    const says = w.findAll(byId("scholars-term-saying"));
    expect(says.map((x) => x.attributes("data-say"))).toEqual(["1", "9"]);
    expect(says[0]?.text()).toContain("يحيى بن معين، أحمد:");
    expect(says[0]?.find(byId("scholars-ref")).text()).toBe("تهذيب الكمال 20/195");
    expect(says[1]?.find(byId("scholars-ref")).exists()).toBe(false);
  });

  it("shows what a scholar said on the topics of the hadith sciences", async () => {
    window.location.hash = "#/scholars/sciences";
    const w = await mountScreen(ScholarsScreen);
    await new Promise((r) => setTimeout(r));
    await w.find(byId("scholars-row")).trigger("click");
    await new Promise((r) => setTimeout(r));
    const item = w.find(byId("scholars-item"));
    expect(item.text()).toContain("المنقطع");
    expect(item.text()).toContain("ما روي عن التابعي");
    expect(item.find(byId("scholars-ref")).text()).toBe("مقدمة ابن الصلاح 1/265");
    expect(item.find(byId("scholars-ref")).attributes("href")).toBe("#/node/746467/70001001");
  });

  const tick = () => new Promise((r) => setTimeout(r));

  it("counts every narrator a term was said of, and draws them a page at a time", async () => {
    const base = call.getMockImplementation();
    const pairs = Array.from({ length: 450 }, (_, i) => ({ narrator_id: i + 1, say_id: 1 }));
    call.mockImplementation((path: string, params: { ids?: string }) =>
      path === "/v1/jarh-terms/{term}/narrators" ? Promise.resolve(pairs)
      : path === "/v1/narrators/names" ? Promise.resolve(String(params.ids).split(",").map((id) => ({ id: Number(id), name: "راو " + id })))
      : base?.(path, params),
    );
    window.location.hash = "#/scholars/terms";
    const w = await mountScreen(ScholarsScreen);
    await tick();
    await w.find(byId("scholars-row")).trigger("click");
    await tick();
    expect(w.find(byId("scholars-total")).attributes("data-value")).toBe("450");
    expect(w.findAll(byId("scholars-item"))).toHaveLength(50);
    const pager = w.find(byId("scholars-pager"));
    expect(pager.find(byId("pager-status")).text()).toBe("الصفحة 1 من 9 | 1–50 من 450");
    await pager.find("[data-page='9']").trigger("click");
    await tick();
    expect(w.findAll(byId("scholars-item")).map((a) => a.text())).toEqual(Array.from({ length: 50 }, (_, i) => `راو ${401 + i}`));
    expect(pager.find(byId("pager-next")).attributes("disabled")).toBeDefined();
  });

  it("reads the terms, and a scholar's verdicts 20 at a time, a page at a time; another filter starts at the first", async () => {
    const base = call.getMockImplementation();
    const terms = Array.from({ length: 130 }, (_, i) => ({ id: i + 1, text: `لفظ ${i + 1}`, sort: i, is_taqrib: false }));
    const verdicts = Array.from({ length: 45 }, (_, i) => ({ hadith_id: 100 + i, judgment_id: 1000 + i, text: i < 25 ? "صحيح" : "ضعيف" }));
    call.mockImplementation((path: string, params: { ids?: string; offset?: number }) =>
      path === "/v1/jarh-terms" ? Promise.resolve(terms)
      : path === "/v1/judgments/scholars/{scholar}/verdicts" ? served(verdicts, params)
      : path === "/v1/nodes/cards" ? Promise.resolve(String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, book_title: "كتاب", tarf: "ط" + id, number: id })))
      : base?.(path, params),
    );
    const w = await mountScreen(ScholarsScreen);
    await tick();
    await w.find(byId("scholars-row")).trigger("click");
    await tick();
    const items = () => w.findAll(byId("scholars-hadith"));
    expect(items()).toHaveLength(20);
    const pager = () => w.find(byId("scholars-pager"));
    expect(pager().find(byId("pager-status")).text()).toBe("الصفحة 1 من 3 | 1–20 من 45");
    await pager().find("[data-page='3']").trigger("click");
    await tick();
    expect(items().map((i) => i.attributes("href"))).toEqual(Array.from({ length: 5 }, (_, i) => `#/node/${140 + i}`));
    expect(call).toHaveBeenCalledWith("/v1/judgments/scholars/{scholar}/verdicts", { scholar: 44, offset: 40, limit: 20 });
    await w.find(byId("scholars-row-filter")).setValue("صحيح");
    await new Promise((r) => setTimeout(r, 200));
    await tick();
    expect(pager().find(byId("pager-status")).text()).toBe("الصفحة 1 من 2 | 1–20 من 25");
    expect(items()[0]?.attributes("href")).toBe("#/node/100");
    window.location.hash = "#/scholars/terms";
    const t = await mountScreen(ScholarsScreen);
    await tick();
    const names = () => t.findAll(byId("scholars-row")).map((a) => a.text());
    expect(names()).toHaveLength(50);
    await t.find(byId("scholars-list-pager")).find("[data-page='3']").trigger("click");
    expect(names()).toEqual(terms.slice(100).map((x) => x.text));
    await t.find(byId("scholars-filter")).setValue("لفظ");
    expect(names()[0]).toBe("لفظ 1");
    expect(t.find(byId("scholars-list-pager")).find(byId("pager-current")).text()).toBe("1");
  });

  it("shows again the page of cards, of a term's narrators and of the list left, when the screen is drawn anew", async () => {
    const base = call.getMockImplementation();
    const terms = Array.from({ length: 130 }, (_, i) => ({ id: i + 1, text: `لفظ ${i + 1}`, sort: i, is_taqrib: false }));
    const verdicts = Array.from({ length: 45 }, (_, i) => ({ hadith_id: 100 + i, judgment_id: 1000 + i, text: "صحيح" }));
    const pairs = Array.from({ length: 120 }, (_, i) => ({ narrator_id: i + 1, say_id: 1 }));
    call.mockImplementation((path: string, params: { ids?: string; offset?: number }) =>
      path === "/v1/jarh-terms" ? Promise.resolve(terms)
      : path === "/v1/jarh-terms/{term}/narrators" ? Promise.resolve(pairs)
      : path === "/v1/narrators/names" ? Promise.resolve(String(params.ids).split(",").map((id) => ({ id: Number(id), name: "راو " + id })))
      : path === "/v1/judgments/scholars/{scholar}/verdicts" ? served(verdicts, params)
      : path === "/v1/nodes/cards" ? Promise.resolve(String(params.ids).split(",").map((id) => ({ id: Number(id), book_id: 1, book_title: "كتاب", tarf: "ط" + id, number: id })))
      : base?.(path, params),
    );
    const current = (w: Awaited<ReturnType<typeof mountScreen>>, id: string) => w.find(byId(id)).find(byId("pager-current")).text();
    // a scholar's verdicts on their third page
    const w = await mountScreen(ScholarsScreen);
    await tick();
    await w.find(byId("scholars-row")).trigger("click");
    await tick();
    await w.find(byId("scholars-pager")).find("[data-page='3']").trigger("click");
    await tick();
    w.unmount();
    const again = await mountScreen(ScholarsScreen);
    await tick();
    expect(current(again, "scholars-pager")).toBe("3");
    expect(again.findAll(byId("scholars-hadith")).map((i) => i.attributes("href"))).toEqual(Array.from({ length: 5 }, (_, i) => `#/node/${140 + i}`));
    again.unmount();
    // the terms' list on its third page, a term's narrators on their second
    window.location.hash = "#/scholars/terms";
    const t = await mountScreen(ScholarsScreen);
    await tick();
    await t.find(byId("scholars-list-pager")).find("[data-page='3']").trigger("click");
    await t.findAll(byId("scholars-row"))[0]?.trigger("click");
    await tick();
    await t.find(byId("scholars-pager")).find("[data-page='2']").trigger("click");
    await tick();
    t.unmount();
    const back = await mountScreen(ScholarsScreen);
    await tick();
    expect(current(back, "scholars-list-pager")).toBe("3");
    expect(back.findAll(byId("scholars-row"))[0]?.text()).toBe("لفظ 101");
    expect(current(back, "scholars-pager")).toBe("2");
    expect(back.findAll(byId("scholars-item"))[0]?.text()).toBe("راو 51");
  });

  it("keeps the critics of the tab chosen last, whatever order the answers come in", async () => {
    const base = call.getMockImplementation();
    let release: () => void = () => undefined;
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/topics/scholars" ? new Promise((r) => (release = () => r([{ scholar_id: 13975, sayings: 1 }]))) : base?.(path, params),
    );
    window.location.hash = "#/scholars/sciences";
    const w = await mountScreen(ScholarsScreen);
    await w.find(byId("scholars-tab-critics")).trigger("click");
    await tick();
    release();
    await tick();
    const rows = w.findAll(byId("scholars-row"));
    expect(rows).toHaveLength(1);
    expect(rows[0]?.text()).toContain("يحيى بن معين");
  });

  it("shows the cards of the filter typed last, not of a page still coming", async () => {
    const base = call.getMockImplementation();
    const held: (() => void)[] = [];
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/nodes/cards" ? new Promise((r) => held.push(() => r(base?.(path, params)))) : base?.(path, params),
    );
    const w = await mountScreen(ScholarsScreen);
    await tick();
    await w.find(byId("scholars-row")).trigger("click");
    await tick();
    await w.find(byId("scholars-row-filter")).setValue("ضعيف");
    await new Promise((r) => setTimeout(r, 200));
    for (const r of held) r();
    await tick();
    const items = w.findAll(byId("scholars-item"));
    expect(items).toHaveLength(1);
    expect(items[0]?.text()).toContain("ضعيف");
  });
});
