import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ChainTree } from "../chaintree";
import { low, narrow } from "../phoneSize";
import { prefs } from "../prefs";
import { byId, mountScreen, notFound } from "../test-helpers";
import ChainTreeScreen from "./ChainTreeScreen.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const narrator = (id: number, name: string) => ({ id, name, short_name: name, tabaqa: null, rank_ibn_hajar: "ثقة", rank_dhahabi: null, death_year: null, grade: { grade: "thiqa" as const, rank: 3, by: "ibn_hajar" as const } });
/** A Companion, two students, and a student of the first. */
const small = (first: string): ChainTree =>
  ({
    chains: 2,
    narrators: [narrator(1, first), narrator(2, "ب"), narrator(3, "ج"), narrator(4, "د")],
    nodes: [
      { narrator: 1, parent: null, chains: 2, own: true, ends: [] },
      { narrator: 2, parent: 0, chains: 1, own: true, ends: [] },
      { narrator: 3, parent: 0, chains: 1, own: false, ends: [] },
      { narrator: 4, parent: 1, chains: 1, own: true, ends: [] },
    ],
    ends: [],
  }) as unknown as ChainTree;

describe("ChainTreeScreen", () => {
  beforeEach(() => {
    get.mockReset();
    window.location.hash = "#/chains/5/takhreej";
  });

  it("lights the chain and the branch of the narrator under the pointer, and dims the rest", async () => {
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(small("أ")) : notFound()));
    const w = await mountScreen(ChainTreeScreen);
    await w.find(byId("chain-tree-open-all")).trigger("click");
    await flushPromises();
    const pills = w.findAll(byId("chain-tree-node"));
    await pills[1]?.trigger("mouseenter");
    await flushPromises();
    const lit = w.findAll(".node.lit").map((n) => n.find(".name").text());
    expect(lit.sort()).toEqual(["أ", "ب", "د"]);
    expect(w.find(".canvas").classes()).toContain("lighting");
    await pills[1]?.trigger("mouseleave");
    await flushPromises();
    expect(w.findAll(".node.lit")).toHaveLength(0);
    expect(w.find(".canvas").classes()).not.toContain("lighting");
  });

  it("dashes the links the data marks cut and tags them: a mursal first narrator, a mu'allaq compiler", async () => {
    const t = small("أ");
    (t.nodes[0] as { cut?: unknown }).cut = { kind: "mursal", chains: 2 };
    (t.nodes[3] as { cut?: unknown }).cut = { kind: "muallaq", chains: 1 };
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(t) : notFound()));
    const w = await mountScreen(ChainTreeScreen);
    await w.find(byId("chain-tree-open-all")).trigger("click");
    await flushPromises();
    const tags = w.findAll(byId("chain-tree-cut"));
    expect(tags.map((x) => [x.attributes("data-kind"), x.text()])).toEqual([
      ["mursal", "مرسل"],
      ["muallaq", "معلق"],
    ]);
    expect(tags[0]?.attributes("title")).toBe("مرسل: 2 من 2 سند");
    expect(w.findAll(".branches path.cut")).toHaveLength(2);
    expect(w.findAll(".branches path:not(.cut)")).toHaveLength(2);
  });

  it("draws the tree of the hadith asked last, whatever order the answers come in", async () => {
    const held = new Map<number, () => void>();
    get.mockImplementation((path: string, { id }: { id: number }) =>
      path === "/v1/hadith/{id}/chain-tree" ? new Promise((r) => held.set(id, () => r(small(id === 5 ? "قديم" : "جديد")))) : notFound(),
    );
    const w = await mountScreen(ChainTreeScreen);
    window.location.hash = "#/chains/6/takhreej";
    await flushPromises();
    held.get(6)?.();
    await flushPromises();
    held.get(5)?.();
    await flushPromises();
    expect(w.find(byId("chain-tree-node")).text()).toContain("جديد");
  });

  it("cites a chain's end as a reference, its number as drawn, in the app's digits", async () => {
    const t = small("أ");
    (t.nodes[3] as { ends: number[] }).ends = [17];
    (t as { ends: unknown[] }).ends = [{ hadith: 17, book: 1, title: "صحيح البخاري", number: "6953", part: 9, page: 20 }];
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(t) : notFound()));
    prefs.digits = "arabic";
    try {
      const w = await mountScreen(ChainTreeScreen);
      await w.find(byId("chain-tree-open-all")).trigger("click");
      await flushPromises();
      const end = w.find(byId("chain-tree-end"));
      expect(end.text()).toBe("صحيح البخاري ٦٩٥٣");
      // a reference (ReferenceLink.vue): the hadith in the card on hover, no tooltip saying it again
      expect(end.classes()).toContain("reflink");
      expect(end.attributes("href")).toBe("#/node/17");
      expect(end.attributes("title")).toBeUndefined();
      prefs.digits = "latin";
      await flushPromises();
      expect(end.text()).toBe("صحيح البخاري 6953");
    } finally {
      prefs.digits = "latin";
    }
  });
  it("draws a rank's digits as the books' own, in the app's digits (the Taqrib's «[8102]», al-Dhahabi's dates)", async () => {
    const tree = small("أ");
    Object.assign(tree.narrators[0] ?? {}, { rank_ibn_hajar: "مقبول [8102]", rank_dhahabi: "ولد 120 ، ومات 198" });
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(tree) : notFound()));
    const w = await mountScreen(ChainTreeScreen);
    await w.findAll(byId("chain-tree-node"))[0]?.trigger("click");
    await flushPromises();
    expect(w.find(byId("chain-tree-card-ibn-hajar")).attributes("data-digits")).toBe("book");
    expect(w.find(byId("chain-tree-card-dhahabi")).attributes("data-digits")).toBe("book");
  });

  it("draws the tree at the interface's size times its own zoom, the zoom said as its own", async () => {
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(small("أ")) : notFound()));
    prefs.uiScale = 150;
    const w = await mountScreen(ChainTreeScreen);
    const zoom = Number(w.find(byId("chain-tree-zoom")).attributes("data-zoom"));
    const canvas = w.find(".canvas").element as HTMLElement;
    const sizer = w.find(".sizer").element as HTMLElement;
    expect(canvas.style.transform).toBe(`scale(${zoom * 1.5})`);
    expect(parseFloat(sizer.style.width)).toBeCloseTo(parseFloat(canvas.style.width) * zoom * 1.5);
    prefs.uiScale = 100;
    await flushPromises();
    expect(canvas.style.transform).toBe(`scale(${zoom})`);
  });

  it("says on a phone, upright or sideways, that a larger screen shows it better, until that is closed for good", async () => {
    get.mockImplementation((path: string) => (path === "/v1/hadith/{id}/chain-tree" ? Promise.resolve(small("أ")) : notFound()));
    const w = await mountScreen(ChainTreeScreen);
    const note = () => w.find(byId("chain-tree-note")).exists();
    expect(note()).toBe(false);
    try {
      for (const phone of [low, narrow]) {
        low.value = narrow.value = false;
        phone.value = true;
        await flushPromises();
        expect(note()).toBe(true);
      }
      await w.get(byId("chain-tree-note-close")).trigger("click");
      expect(note()).toBe(false);
      expect(prefs.treeNoteClosed).toBe(true);
    } finally {
      low.value = narrow.value = false;
      prefs.treeNoteClosed = false;
    }
  });
});
