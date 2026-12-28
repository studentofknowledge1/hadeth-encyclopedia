import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, gradesOf, mountScreen } from "../test-helpers";
import { forgetNames } from "../names";
import { forgetIndexKinds } from "../vocabulary";
import { activeTab, openTab, resetTabs } from "../tabs";
import { searchedIn } from "../searched";
import { enterRef, refCard } from "../refCard";
import ReferenceScreen from "./ReferenceScreen.vue";

const call = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => call(...a) }));
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

const item = (id: number, label: string, leaf = false) => ({
  id, label, is_leaf: leaf, node_id: null, link_id: null, rawy_id: null, results_count: null,
});

describe("ReferenceScreen", () => {
  beforeEach(() => {
    resetTabs("/reference/gharib");
    open.mockReset();
    call.mockReset();
    forgetNames();
    forgetIndexKinds();
    call.mockImplementation((path: string, params: { tree?: string; parent?: number; ids?: string } = {}) => {
      switch (path) {
        case "/v1/narrators/grades":
          return Promise.resolve(gradesOf({ ids: params.ids ?? "" }));
        case "/v1/trees/{tree}/children":
          if (params.tree === "relation-types") return Promise.resolve([item(5, "التدليس", true)]);
          return Promise.resolve(params.parent === 0 ? [item(1, "الحديث الشريف")] : [item(2, "كتاب العلم", true)]);
        case "/v1/index-kinds":
          return Promise.resolve([
            { id: 1, title: "فهارس", parent_id: 0, tag: "" },
            { id: 2, title: "آيات", parent_id: 1, tag: "آية" },
            { id: 14, title: "شعر", parent_id: 1, tag: "شعر" },
          ]);
        case "/v1/indexes/{index}/items":
          return Promise.resolve([{ id: 7, title: "أبا أمية" }]);
        case "/v1/relation-types/{relation_type}/narrators":
          return Promise.resolve([{ narrator_id: 95, relations: 4 }, { narrator_id: 127, relations: 3 }]);
        case "/v1/narrators/names":
          return Promise.resolve([{ id: 95, name: "ابن إسحاق" }, { id: 127, name: "الأعمش" }]);
        case "/v1/subjects/{id}/hits":
          return Promise.resolve([10154]);
        case "/v1/nodes/texts":
          return Promise.resolve([{ id: 10154, book_title: "صحيح البخاري", number: "1", tarf: "إنما الأعمال", content: "<متن>إنما الأعمال</متن>" }]);
        case "/v1/proverbs":
          return Promise.resolve([{ id: 5, text: "مثل <b>الأنبياء</b>", node_id: 758576 }]);
        case "/v1/user/scopes":
          return Promise.resolve([
            { id: 3, name: "الصحيحان", definition: '{"books":[1,2]}' },
            { id: 4, name: "بلا كتب", definition: "{}" },
          ]);
        default:
          return Promise.resolve([]);
      }
    });
    window.location.hash = "#/reference/gharib";
  });

  it("offers every reference work as a tab", async () => {
    const w = await mountScreen(ReferenceScreen);
    for (const id of ["gharib", "places", "indexes", "proverbs", "terms", "classes", "compound"]) {
      expect(w.find(byId("reference-tab-" + id)).exists()).toBe(true);
    }
    // the topics are a screen of their own
    expect(w.find(byId("reference-tab-subjects")).exists()).toBe(false);
  });

  it("lists the items of an index and the proverbs without markup", async () => {
    window.location.hash = "#/reference/indexes";
    const w = await mountScreen(ReferenceScreen);
    await new Promise((r) => setTimeout(r));
    expect(w.find(byId("reference-items")).text()).toContain("أبا أمية");
    window.location.hash = "#/reference/proverbs";
    const p = await mountScreen(ReferenceScreen);
    await new Promise((r) => setTimeout(r));
    expect(p.text()).toContain("مثل الأنبياء");
  });

  it("opens a proverb at the text it stands in, not at its own number, its words to be marked there", async () => {
    window.location.hash = "#/reference/proverbs";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    open.mockImplementationOnce(openTab);
    await w.find(byId("reference-proverb")).trigger("click");
    expect(open).toHaveBeenCalledWith("/node/758576");
    expect(searchedIn(activeTab())).toEqual({ label: "المثل", link: { tag: "متن", id: 5 } });
  });

  /** A lexicon: a letter (-1), its place or root, and a root's two words of one explanation. */
  const lexicon = (tree: string, parent: number) =>
    tree === "lexicon-3"
      ? parent === 0
        ? [{ ...item(12853, "أ"), link_id: -1 }]
        : [{ ...item(12855, "الأبطح", true), link_id: 80001371 }]
      : { 0: [{ ...item(1, "معجم الغريب والأماكن"), link_id: -1 }], 1: [{ ...item(5, "أبد"), link_id: 0 }] }[parent] ??
        [{ ...item(6, "أوابد", true), link_id: 3 }, { ...item(7, "آبدة", true), link_id: 4 }];
  const withLexicons = () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: { tree?: string; parent?: number; item?: number; value?: string } = {}) => {
      if (path === "/v1/trees/{tree}/children" && params.tree?.startsWith("lexicon")) return Promise.resolve(lexicon(params.tree, params.parent ?? 0));
      if (path === "/v1/lexicons/{lexicon}/items/{item}/texts") return Promise.resolve([{ id: 900, book_title: "معجم البلدان", content: "شرح", part: 1, page: 74, links: [] }]);
      if (path === "/v1/attribute-nodes") return Promise.resolve(params.value === "4" ? [10154, 20] : [10154]);
      return base?.(path, params);
    });
  };
  const pickRow = async (w: Awaited<ReturnType<typeof mountScreen>>, label: string) => {
    await w.findAll(byId("reference-tree-item")).find((i) => i.text() === label)?.trigger("click");
    await flushPromises();
  };

  it("explains a place by its link, with the hadiths that name it; a letter only opens", async () => {
    withLexicons();
    window.location.hash = "#/reference/places";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(w.find(byId("reference-places-book")).attributes("href")).toBe("#/book/80");
    await pickRow(w, "أ");
    // the only letter was open already (the tree opens its one root): it is not folded by the click
    expect(w.find(byId("reference-no-text")).text()).toContain("اختر موضعًا");
    await pickRow(w, "الأبطح");
    expect(call).toHaveBeenCalledWith("/v1/lexicons/{lexicon}/items/{item}/texts", { lexicon: 3, item: 80001371 });
    expect(call).toHaveBeenCalledWith("/v1/attribute-nodes", { source: "hadith", tag: "علم_مكان", value: "80001371" });
    expect(w.findAll(byId("reference-text"))).toHaveLength(1);
    expect(w.find(byId("reference-word-hadiths")).attributes("data-value")).toBe("1");
    expect(w.findAll(byId("nodes-item"))).toHaveLength(1);
  });

  it("explains a root by its words, each text once, and opens it", async () => {
    withLexicons();
    window.location.hash = "#/reference/gharib";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    await pickRow(w, "أبد");
    const asked = call.mock.calls.filter(([p]) => p === "/v1/lexicons/{lexicon}/items/{item}/texts").map(([, q]) => (q as { item: number }).item);
    expect(asked).toEqual([3, 4]);
    expect(w.findAll(byId("reference-text"))).toHaveLength(1);
    expect(w.find(byId("reference-word-hadiths")).attributes("data-value")).toBe("2");
    expect(w.text()).toContain("آبدة");
  });

  it("asks a term's texts by its node, not by its row", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: { tree?: string; parent?: number } = {}) =>
      path === "/v1/trees/{tree}/children" && params.tree === "expressions"
        ? Promise.resolve([{ ...item(105, "المكاتبة", true), node_id: 103 }, { ...item(2, "المصطلح"), node_id: 2 }])
        : base?.(path, params),
    );
    window.location.hash = "#/reference/terms";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    await pickRow(w, "المكاتبة");
    expect(call).toHaveBeenCalledWith("/v1/topics/{topic}/hits", { topic: 103 });
  });

  it("lists the narrators of a classification, filtered without vowels", async () => {
    window.location.hash = "#/reference/classes";
    const w = await mountScreen(ReferenceScreen);
    await w.find(byId("reference-class")).trigger("click");
    await flushPromises();
    expect(call).toHaveBeenCalledWith("/v1/relation-types/{relation_type}/narrators", { relation_type: 5 });
    expect(w.findAll(byId("reference-class-narrator"))).toHaveLength(2);
    await w.find(byId("reference-class-filter")).setValue("الاعمش");
    expect(w.findAll(byId("reference-class-narrator"))).toHaveLength(1);
  });

  it("keeps a class picked, its filter and the narrator opened when the screen is drawn anew", async () => {
    window.location.hash = "#/reference/classes";
    const w = await mountScreen(ReferenceScreen);
    await w.find(byId("reference-class")).trigger("click");
    await flushPromises();
    await w.find(byId("reference-class-filter")).setValue("الاعمش");
    await w.find(byId("reference-class-narrator")).trigger("click");
    expect(open).toHaveBeenCalledWith("/narrator/127");
    w.unmount();
    const again = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect((again.find(byId("reference-class-filter")).element as HTMLInputElement).value).toBe("الاعمش");
    const rows = again.findAll(byId("reference-class-narrator"));
    expect(rows.map((r) => r.classes().includes("opened"))).toEqual([true]);
  });

  it("reads an index's items, the proverbs and a class's narrators a page at a time, every one reachable", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: unknown) => {
      if (path === "/v1/indexes/{index}/items") return Promise.resolve(Array.from({ length: 420 }, (_, i) => ({ id: i + 1, title: `بند ${i + 1}` })));
      if (path === "/v1/proverbs") return Promise.resolve(Array.from({ length: 75 }, (_, i) => ({ id: i + 1, text: `مثل ${i + 1}`, node_id: 100 + i })));
      return base?.(path, params);
    });
    window.location.hash = "#/reference/indexes";
    const w = await mountScreen(ReferenceScreen);
    await new Promise((r) => setTimeout(r));
    const items = () => w.find(byId("reference-items")).findAll("a").map((a) => a.text());
    expect(items()).toHaveLength(50);
    const pager = w.find(byId("reference-items-pager"));
    expect(pager.find(byId("pager-status")).text()).toBe("الصفحة 1 من 9 | 1–50 من 420");
    await pager.find("[data-page='9']").trigger("click");
    expect(items()).toEqual(Array.from({ length: 20 }, (_, i) => `بند ${401 + i}`));
    await w.find(byId("reference-filter")).setValue("بند 1");
    expect(items()[0]).toBe("بند 1");
    window.location.hash = "#/reference/proverbs";
    const p = await mountScreen(ReferenceScreen);
    await new Promise((r) => setTimeout(r));
    expect(p.findAll(byId("reference-proverb"))).toHaveLength(50);
    await p.find(byId("reference-proverbs-pager")).find(byId("pager-next")).trigger("click");
    expect(p.findAll(byId("reference-proverb")).map((a) => a.text())).toEqual(Array.from({ length: 25 }, (_, i) => `مثل ${51 + i}`));
  });

  it("reads an index's items once, and opens the item a link names", async () => {
    window.location.hash = "#/reference/indexes/2/7";
    const w = await mountScreen(ReferenceScreen);
    await new Promise((r) => setTimeout(r));
    expect(call.mock.calls.filter(([p]) => p === "/v1/indexes/{index}/items")).toEqual([["/v1/indexes/{index}/items", { index: 2 }]]);
    expect(call).toHaveBeenCalledWith("/v1/attribute-nodes", { source: "hadith", tag: "آية", value: "7" });
    expect(w.find(byId("reference-items")).find("a.on").text()).toBe("أبا أمية");
  });

  it("shows the page of an item a link names far down its index", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: unknown) => {
      if (path === "/v1/indexes/{index}/items") return Promise.resolve(Array.from({ length: 420 }, (_, i) => ({ id: i + 1, title: `بند ${i + 1}` })));
      return base?.(path, params);
    });
    window.location.hash = "#/reference/indexes/2/377";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(w.find(byId("reference-items-pager")).find(byId("pager-status")).attributes("data-page")).toBe("8");
    expect(w.find(byId("reference-items")).find("a.on").text()).toBe("بند 377");
  });

  it("shows the classification picked last, whatever order the answers come in", async () => {
    const base = call.getMockImplementation();
    const held = new Map<number, () => void>();
    call.mockImplementation((path: string, params: { tree?: string; relation_type?: number } = {}) =>
      path === "/v1/relation-types/{relation_type}/narrators"
        ? new Promise((r) =>
            held.set(Number(params.relation_type), () => r(params.relation_type === 5 ? [{ narrator_id: 95, relations: 4 }] : [{ narrator_id: 127, relations: 3 }])),
          )
        : path === "/v1/trees/{tree}/children" && params.tree === "relation-types"
          ? Promise.resolve([item(5, "التدليس", true), item(6, "الاختلاط", true)])
          : base?.(path, params),
    );
    window.location.hash = "#/reference/classes";
    const w = await mountScreen(ReferenceScreen);
    const [first, second] = w.findAll(byId("reference-class"));
    await first?.trigger("click");
    await second?.trigger("click");
    held.get(6)?.();
    await flushPromises();
    held.get(5)?.();
    await flushPromises();
    const shown = w.findAll(byId("reference-class-narrator"));
    expect(shown).toHaveLength(1);
    expect(shown[0]?.text()).toContain("الأعمش");
  });

  /** Two classes: ابن إسحاق in both, الأعمش in the first. */
  const twoClasses = () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: { tree?: string; relation_type?: number } = {}) => {
      if (path === "/v1/trees/{tree}/children" && params.tree === "relation-types") return Promise.resolve([item(5, "التدليس", true), item(6, "الاختلاط", true)]);
      if (path === "/v1/relation-types/{relation_type}/narrators")
        return Promise.resolve(params.relation_type === 5 ? [{ narrator_id: 95, relations: 4 }, { narrator_id: 127, relations: 3 }] : [{ narrator_id: 95, relations: 1 }]);
      return base?.(path, params);
    });
  };

  it("finds a narrator in every class he is in, and a class by its name; one picked is shown in its class", async () => {
    twoClasses();
    window.location.hash = "#/reference/classes";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(w.findAll(byId("reference-class"))).toHaveLength(2);
    await w.find(byId("reference-filter")).setValue("اسحاق");
    await flushPromises();
    const hits = () => w.findAll(byId("reference-hit"));
    expect(hits().map((h) => h.text())).toEqual(["ابن إسحاقالتدليس", "ابن إسحاقالاختلاط"]);
    // his card is had by his name (narratorCard.ts)
    expect(hits()[0]?.find("[data-card-of]").attributes("data-card-of")).toBe("95");
    expect(w.findAll(byId("reference-class"))).toHaveLength(0);
    await hits()[1]?.trigger("click");
    await flushPromises();
    expect(w.find("h3").text()).toBe("الاختلاط");
    expect(w.findAll(byId("reference-class-narrator")).map((n) => n.classes().includes("opened"))).toEqual([true]);
    expect(hits()[1]?.classes()).toContain("opened");
    await w.find(byId("reference-filter")).setValue("تدليس");
    expect(hits().map((h) => h.text())).toEqual(["التدليس"]);
    await w.find(byId("reference-filter-clear")).trigger("click");
    expect(w.findAll(byId("reference-class"))).toHaveLength(2);
  });

  it("looks in the compound texts, marks what is typed, and says when there is none", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: { q?: string } = {}) =>
      path === "/v1/hadith/compound" ? Promise.resolve(params.q === undefined ? [10154, 20] : params.q === "الاعمال" ? [10154] : []) : base?.(path, params),
    );
    window.location.hash = "#/reference/compound";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(w.find(byId("reference-compound-total")).attributes("data-value")).toBe("2");
    const type = async (t: string) => {
      await w.find(byId("reference-filter")).setValue(t);
      await new Promise((r) => setTimeout(r, 150));
      await flushPromises();
    };
    // the card of a text the pointer rests on does not stay over the field
    enterRef({ node: 20, links: [], book: null, part: null, page: null, number: null }, w.element, true);
    expect(refCard.place).not.toBeNull();
    await type("الاعمال");
    expect(refCard.place).toBeNull();
    expect(call).toHaveBeenCalledWith("/v1/hadith/compound", { q: "الاعمال" });
    expect(w.find(byId("reference-filter-found")).attributes("data-value")).toBe("1");
    expect(w.findAll(byId("nodes-item"))).toHaveLength(1);
    await type("بيت لا وجود له");
    expect(w.find(byId("no-match")).exists()).toBe(true);
    expect(w.findAll(byId("nodes-item"))).toHaveLength(0);
    await type("");
    expect(w.find(byId("reference-compound-total")).exists()).toBe(true);
  });

  it("keeps what was typed in an index over a text opened, and drops it where it hides the item a link names", async () => {
    const base = call.getMockImplementation();
    call.mockImplementation((path: string, params: unknown) =>
      path === "/v1/indexes/{index}/items" ? Promise.resolve([{ id: 7, title: "أبا أمية" }, { id: 8, title: "أبا بكر" }]) : base?.(path, params),
    );
    window.location.hash = "#/reference/indexes";
    const w = await mountScreen(ReferenceScreen);
    await flushPromises();
    await w.find(byId("reference-filter")).setValue("بكر");
    const rows = (x: typeof w) => x.find(byId("reference-items")).findAll("a").map((a) => a.text());
    expect(rows(w)).toEqual(["أبا بكر"]);
    w.unmount();
    const again = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(rows(again)).toEqual(["أبا بكر"]);
    again.unmount();
    window.location.hash = "#/reference/indexes/2/7";
    const linked = await mountScreen(ReferenceScreen);
    await flushPromises();
    expect(rows(linked)).toEqual(["أبا أمية", "أبا بكر"]);
    expect(linked.find(byId("reference-items")).find("a.on").text()).toBe("أبا أمية");
  });
});
