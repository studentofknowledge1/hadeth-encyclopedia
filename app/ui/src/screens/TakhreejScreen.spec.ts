import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { NO_VERDICT } from "../grade";
import { narrow } from "../phoneSize";
import { forgetRefCards, refCard } from "../refCard";
import { forgetTakhreej } from "../takhreej";
import { byId, mountScreen } from "../test-helpers";
import TakhreejScreen from "./TakhreejScreen.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const node = (id: number) => ({ id, book_title: "كتاب", tarf: `ط${id}`, content: `<متن>${id}</متن>`, part_num: 1, page_num: id, hadith: { numbering_print1: String(id) } });
const card = (id: number) => ({ id, book_id: 1, book_title: "كتاب", tarf: `ط${id}`, number: String(id) });
const narration = (id: number, groups = [9]) => ({
  id, book_id: 1, title: "كتاب", author: "فلان", author_death_year: 200, cited_as: "كتابه", number: String(id), part: 1, page: id, groups,
});
const person = (id: number, grade = NO_VERDICT) => ({ id, name: `راو ${id}`, short_name: null, rank_ibn_hajar: null, rank_dhahabi: null, tabaqa: null, death_year: null, grade });
/** 100 → 101 → (102: 10, the hadith's own) (103: 11, and 10 again) ; 12 has no chain */
const tree = {
  hadiths: 3, chains: 3,
  nodes: [
    { narrator: 100, parent: null, chains: 3, ends: [], own: true, cut: null },
    { narrator: 101, parent: 0, chains: 3, ends: [], own: true, cut: null },
    { narrator: 102, parent: 1, chains: 1, ends: [10], own: true, cut: null },
    { narrator: 103, parent: 1, chains: 2, ends: [11, 10], own: true, cut: { kind: "mursal", chains: 1 } },
  ],
  narrators: [person(100, { grade: "companion", rank: 1, by: "ibn_hajar", from: null }), person(101), person(102), person(103)],
  ends: [],
};
const TEXTS: Record<string, string> = {
  10: "حدثنا <متن>إنما الأعمال بالنيات</متن>",
  11: "حدثنا <متن>إنما الأعمال الصالحة بالنيات</متن>",
  12: "حدثنا فلان بمثله",
};

describe("TakhreejScreen", () => {
  beforeEach(() => {
    forgetTakhreej();
    get.mockReset();
    get.mockImplementation((path: string, params: { id?: number; ids?: string }) => {
      switch (path) {
        case "/v1/nodes/{id}": return Promise.resolve(node(Number(params.id)));
        case "/v1/nodes/cards": return Promise.resolve(String(params.ids).split(",").map((i) => card(Number(i))));
        case "/v1/nodes/texts": return Promise.resolve(String(params.ids).split(",").map((i) => ({ ...card(Number(i)), content: TEXTS[i] ?? null })));
        case "/v1/hadith/{id}/takhreej": return Promise.resolve([narration(10, [9, 8]), narration(11), narration(12, [8])]);
        case "/v1/hadith/{id}/chain-tree": return Promise.resolve(tree);
        case "/v1/hadith/{id}/additions": return Promise.resolve([12, 12, 13]);
        case "/v1/matn-comparisons/{master}": return Promise.resolve([{ slave: 11, note: "بنحوه مطولا .", sort: 38 }]);
        default: return Promise.resolve([]);
      }
    });
    window.location.hash = "#/takhreej/10";
  });

  it("draws every narration's text once, its other chains by its reference, and those without a chain apart", async () => {
    const w = await mountScreen(TakhreejScreen);
    expect(w.findAll(byId("takhreej-text")).map((r) => r.attributes("data-hadith"))).toEqual(["10", "11", "12"]);
    expect(w.findAll(byId("takhreej-again")).map((r) => r.attributes("data-hadith"))).toEqual(["10"]);
    expect(w.get(byId("takhreej-without")).attributes("data-value")).toBe("1");
    expect(w.get(byId("takhreej-count")).attributes("data-value")).toBe("3");
    expect(w.get(byId("takhreej-comparisons")).attributes("data-value")).toBe("1");
    expect(w.get(byId("takhreej-untagged")).text()).toContain("لم يُميَّز المتن");
    // the texts by one request, not one each
    expect(get.mock.calls.filter(([p]) => p === "/v1/nodes/texts")).toEqual([["/v1/nodes/texts", { ids: "10,11,12" }]]);
  });

  it("has a ball for each narrator, in his grade's colour, a link to him", async () => {
    const w = await mountScreen(TakhreejScreen);
    const balls = w.findAll(".ball");
    expect(balls.map((b) => b.attributes("href"))).toEqual([100, 101, 102, 103].map((id) => `#/narrator/${id}`));
    expect(balls[0]?.classes()).toContain("companion");
    expect(balls[0]?.attributes("aria-label")).toBe("راو 100، صحابي");
    expect(w.findAll(byId("takhreej-madar"))).toHaveLength(1);
    expect(w.findAll(".joint.cut")).toHaveLength(1);
  });

  it("underlines the words the hadith has not, with the data's note, and compares with another text at a click", async () => {
    const w = await mountScreen(TakhreejScreen);
    const differs = () => w.findAll(byId("takhreej-differs")).map((d) => [d.element.closest("article")?.getAttribute("data-hadith"), d.text()]);
    expect(differs()).toEqual([["11", "الصالحة"]]);
    expect(w.findAll(byId("takhreej-matn"))[1]?.text()).toBe("إنما الأعمال الصالحة بالنيات");
    expect(w.get(byId("takhreej-note")).text()).toBe("بنحوه مطولا");
    await w.get(byId("takhreej-compare-with")).trigger("click");
    await flushPromises();
    expect(w.get(byId("takhreej-base")).attributes("data-hadith")).toBe("11");
    expect(differs()).toEqual([]);
    await w.get(byId("takhreej-base-own")).trigger("click");
    expect(differs()).toEqual([["11", "الصالحة"]]);
  });

  it("draws one of the groups of a hadith that is in several", async () => {
    const w = await mountScreen(TakhreejScreen);
    const groups = w.findAll(byId("takhreej-group"));
    expect(groups.map((g) => g.attributes("data-value"))).toEqual(["3", "2", "2"]);
    await w.get('[data-group="8"]').trigger("click");
    expect(w.findAll(byId("takhreej-text")).map((r) => r.attributes("data-hadith"))).toEqual(["10", "12"]);
  });

  it("reads a narration whole in the large card, by the pointer or the keyboard, and marks the one opened", async () => {
    forgetRefCards();
    const w = await mountScreen(TakhreejScreen);
    const member = w.findAll(byId("takhreej-member"))[1];
    await member?.trigger("focus");
    expect(refCard.place).toMatchObject({ node: 11, book: "كتاب", part: 1, page: 11, number: "11", large: true });
    await member?.trigger("click");
    expect(refCard.place).toBeNull();
  });

  it("goes along the tree by the arrows, one stop of Tab in it", async () => {
    const w = await mountScreen(TakhreejScreen);
    const stops = () => w.findAll("[data-cell][tabindex='0']");
    expect(stops()).toHaveLength(1);
    (stops()[0]?.element as HTMLElement).focus();
    const at = () => (document.activeElement as HTMLElement).dataset;
    const press = async (key: string) => document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    document.body.append(w.element);
    (stops()[0]?.element as HTMLElement).focus();
    await press("ArrowRight");
    expect(at().i).toBe("2");
    await press("ArrowRight");
    expect(at().i).toBe("1");
    await press("ArrowLeft");
    await press("ArrowLeft");
    expect(document.activeElement?.closest("article")?.getAttribute("data-hadith")).toBe("10");
    await press("ArrowDown");
    expect(document.activeElement?.closest("article")?.getAttribute("data-hadith")).toBe("11");
    expect(stops()).toHaveLength(1);
  });

  it("has on a phone held upright the whole chain of each narration over its text, in the tree's order", async () => {
    narrow.value = true;
    try {
      const w = await mountScreen(TakhreejScreen);
      const chains = w.findAll(byId("takhreej-chain"));
      expect(chains.map((c) => c.get(".mrow").attributes("data-hadith"))).toEqual(["10", "11", "10"]);
      expect(chains.map((c) => c.findAll(".ball").map((b) => b.attributes("href")))).toEqual(
        [[100, 101, 102], [100, 101, 103], [100, 101, 103]].map((ids) => ids.map((id) => `#/narrator/${id}`)));
      expect(w.findAll(byId("takhreej-text")).map((r) => r.attributes("data-hadith"))).toEqual(["10", "11", "12"]);
      expect(w.findAll(byId("takhreej-differs")).map((d) => d.text())).toEqual(["الصالحة"]);
      expect(w.get(byId("takhreej-meet")).text()).toContain("ملتقى الأسانيد");
      // the arrows stay in the chain of the text they came from, though its narrators are in the others too
      const text = chains[1]?.get("[data-cell][data-robotframework-id=takhreej-member]").element as HTMLElement;
      document.body.append(w.element);
      text.focus();
      for (const [key, i] of [["ArrowRight", "3"], ["ArrowRight", "1"], ["ArrowDown", "1"]]) {
        document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true }));
        expect((document.activeElement as HTMLElement).dataset.i).toBe(i);
      }
      expect(document.activeElement?.closest("[data-chain]")).toBe(chains[2]?.element);
      narrow.value = false;
      await flushPromises();
      expect(w.findAll(byId("takhreej-chain"))).toHaveLength(0);
      expect(w.findAll(".ball")).toHaveLength(4);
      expect(w.find(byId("takhreej-meet")).exists()).toBe(false);
    } finally {
      narrow.value = false;
    }
  });

  it("lists the additions, and where the takhreej and ilal books speak of it, a pill away", async () => {
    const base = get.getMockImplementation();
    get.mockImplementation((path: string, params: unknown) =>
      path === "/v1/hadith/{id}/takhreej-books"
        ? Promise.resolve([{ node_id: 753980, book_id: 75, book_title: "العلل", part: 2, page: 191, hadith_number: null, link_ids: [75002152] }])
        : base?.(path, params),
    );
    const w = await mountScreen(TakhreejScreen);
    await w.get(byId("takhreej-view-additions")).trigger("click");
    expect(w.findAll(byId("takhreej-addition")).map((a) => a.text())).toEqual(["كتاب12ط12", "كتاب13ط13"]);
    await w.get(byId("takhreej-view-books")).trigger("click");
    expect(w.get(byId("takhreej-book-ref")).attributes("href")).toBe("#/node/753980/75002152");
  });

  it("turns the pages of many additions", async () => {
    const base = get.getMockImplementation();
    const ids = Array.from({ length: 120 }, (_, i) => 1000 + i);
    get.mockImplementation((path: string, params: unknown) => (path === "/v1/hadith/{id}/additions" ? Promise.resolve(ids) : base?.(path, params)));
    const w = await mountScreen(TakhreejScreen);
    await w.get(byId("takhreej-view-additions")).trigger("click");
    expect(w.findAll(byId("takhreej-addition"))).toHaveLength(50);
    await w.get("[data-page='3']").trigger("click");
    await flushPromises();
    expect(get).toHaveBeenLastCalledWith("/v1/nodes/cards", { ids: ids.slice(100).join(",") });
    expect(w.findAll(byId("takhreej-addition"))).toHaveLength(20);
  });

  it("says so of a hadith alone in its takhreej", async () => {
    const base = get.getMockImplementation();
    get.mockImplementation((path: string, params: unknown) =>
      path === "/v1/hadith/{id}/takhreej" ? Promise.resolve([narration(10, [])])
      : path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve({ hadiths: 1, chains: 0, nodes: [], narrators: [], ends: [] })
      : path === "/v1/hadith/{id}/additions" ? Promise.resolve([])
      : base?.(path, params));
    const w = await mountScreen(TakhreejScreen);
    expect(w.get(byId("takhreej-count")).text()).toBe("لا رواية أخرى له في البيانات");
    expect(w.findAll(byId("takhreej-text"))).toHaveLength(1);
    expect(w.find(byId("takhreej-base")).exists()).toBe(false);
  });

  it("cannot show a hadith before a book and a number are given", async () => {
    window.location.hash = "#/takhreej";
    const w = await mountScreen(TakhreejScreen);
    await w.find(byId("takhreej-hadith")).setValue("12");
    expect(w.find(byId("takhreej-show")).attributes("disabled")).toBeDefined();
  });

  it("loads once when the screen is reached by a link", async () => {
    const { go } = await import("../router");
    window.location.hash = "#/books";
    await new Promise((r) => setTimeout(r, 20));
    const w = await mountScreen(TakhreejScreen);
    get.mockClear();
    go("/takhreej/10");
    await new Promise((r) => setTimeout(r, 20));
    expect(get.mock.calls.filter(([p]) => p === "/v1/hadith/{id}/chain-tree")).toHaveLength(1);
    expect(w.findAll(byId("takhreej-text"))).toHaveLength(3);
  });
});
