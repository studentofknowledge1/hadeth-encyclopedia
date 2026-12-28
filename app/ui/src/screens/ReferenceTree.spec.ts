import { flushPromises, type VueWrapper } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen } from "../test-helpers";
import { resetTabs } from "../tabs";
import ReferenceTree from "./ReferenceTree.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const item = (id: number, label: string, leaf = false) => ({
  id, label, is_leaf: leaf, node_id: null, link_id: null, rawy_id: id + 1000, results_count: null,
});

/** A first level as long as the chains' (3,730 Companions), each with two students. */
const COMPANIONS = Array.from({ length: 400 }, (_, i) => item(i + 1, i === 7 ? "أَبُو هُرَيْرَةَ" : `صحابي ${i + 1}`));

/** What the API finds: for «هريرة» the Companion, and one under another of them; «ص» 120 items; else nothing. */
const step = (i: ReturnType<typeof item>) => ({ id: i.id, label: i.label, rawy_id: i.rawy_id });
function search(q: string, offset: number) {
  if (q === "ص") return { total: 120, hits: Array.from({ length: Math.min(50, 120 - offset) }, (_, i) => ({ item: item(5000 + offset + i, `ص ${offset + i}`), above: [] })) };
  if (q !== "هريرة") return { total: 0, hits: [] };
  const [c, other] = [COMPANIONS[7]!, COMPANIONS[70]!];
  return { total: 2, hits: [{ item: c, above: [] }, { item: item(712, "آخر", true), above: [step(other)] }] };
}
const searches = () => get.mock.calls.filter(([p, a]) => p === "/v1/trees/{tree}/search" && (a as { q: string }).q !== "");

const treeHidden = (w: VueWrapper) => (w.find(byId("reference-tree")).element as HTMLElement).style.display === "none";

async function type(w: VueWrapper, text: string): Promise<void> {
  await w.find(byId("reference-filter")).setValue(text);
  await new Promise((r) => setTimeout(r, 140));
  await flushPromises();
}

const PROPS = { tree: "asaned", find: "ابحث عن راوٍ في الأسانيد…" } as const;

describe("ReferenceTree", () => {
  beforeEach(() => {
    resetTabs("/reference/chains");
    get.mockReset();
    get.mockImplementation((path: string, { parent, q, offset }: { tree: string; parent: number; q: string; offset: number }) => {
      if (path === "/v1/trees/{tree}/search") return Promise.resolve(search(q, offset));
      return Promise.resolve(parent === 0 ? COMPANIONS : [item(parent * 10 + 1, "تابعي", true), item(parent * 10 + 2, "آخر", true)]);
    });
  });

  it("finds what is typed at every level, each with where it is, and opens the tree at the one picked", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    await type(w, "هريرة");
    expect(searches()).toHaveLength(1);
    expect(searches()[0]?.[1]).toEqual({ tree: "asaned", q: "هريرة", offset: 0, limit: 50 });
    expect(w.findAll(byId("reference-hit")).map((h) => h.text())).toEqual(["أَبُو هُرَيْرَةَ", "آخرصحابي 71"]);
    expect(w.find(byId("reference-filter-found")).attributes("data-value")).toBe("2");
    // the names of the chains have their cards, those above them too
    expect(w.findAll("[data-robotframework-id='reference-hits'] [data-card-of]").map((e) => e.attributes("data-card-of"))).toEqual(["1008", "1712", "1071"]);
    await w.findAll(byId("reference-hit"))[1]?.trigger("click");
    await flushPromises();
    const picked = w.emitted("pick")?.[0]?.[0] as { id: number; path: number[]; trail: string[] };
    expect([picked.id, picked.path, picked.trail]).toEqual([712, [1071, 1712], ["صحابي 71", "آخر"]]);
    // the tree at his page, his branch open, he chosen; the words stay in the field
    expect(w.find(byId("reference-hits")).exists()).toBe(false);
    expect(w.find(byId("reference-tree-pager")).find(byId("pager-status")).text()).toContain("51–100");
    expect(w.find('.chosen [data-id="712"]').text()).toBe("آخر");
    expect((w.find(byId("reference-filter")).element as HTMLInputElement).value).toBe("هريرة");
    // and the others are one click away
    await w.find(byId("reference-hits-back")).trigger("click");
    expect(w.findAll(byId("reference-hit"))).toHaveLength(2);
    expect(w.findAll(byId("reference-hit"))[1]?.classes()).toContain("opened");
  });

  it("is searched by the keyboard: the arrows choose, Enter picks, Escape gives the tree back", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    const field = () => w.find(byId("reference-filter"));
    await type(w, "هريرة");
    await field().trigger("keydown", { key: "ArrowDown" });
    await field().trigger("keydown", { key: "ArrowDown" });
    await field().trigger("keydown", { key: "ArrowUp" });
    expect(w.find("[role=option][aria-selected=true]").text()).toContain("آخر");
    expect(field().attributes("aria-activedescendant")).toBe(w.find("[role=option][aria-selected=true]").attributes("id"));
    await field().trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect((w.emitted("pick")?.[0]?.[0] as { id: number }).id).toBe(712);
    await field().trigger("keydown", { key: "Escape" });
    expect((field().element as HTMLInputElement).value).toBe("");
    expect(w.find(byId("reference-hits-back")).exists()).toBe(false);
    expect(treeHidden(w)).toBe(false);
  });

  it("says when nothing is found, and the emptied field gives the tree back", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    await type(w, "زكاة");
    expect(w.find(byId("no-match")).text()).toBe("لا نتائج تطابق «زكاة».");
    expect(treeHidden(w)).toBe(true);
    await w.find(byId("reference-filter-clear")).trigger("click");
    expect(w.find(byId("no-match")).exists()).toBe(false);
    expect(w.findAll(byId("reference-tree-item"))).toHaveLength(50);
    expect(treeHidden(w)).toBe(false);
  });

  it("reads what is found a page at a time", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    await type(w, "ص");
    expect(w.findAll(byId("reference-hit"))).toHaveLength(50);
    await w.find(byId("reference-hits-pager")).find("[data-page='3']").trigger("click");
    await flushPromises();
    expect(w.findAll(byId("reference-hit")).map((h) => h.text())[0]).toBe("ص 100");
    expect(w.findAll(byId("reference-hit"))).toHaveLength(20);
  });

  it("keeps what was typed, found and picked when it is drawn anew", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    await type(w, "هريرة");
    w.unmount();
    const again = await mountScreen(ReferenceTree, PROPS);
    await flushPromises();
    expect((again.find(byId("reference-filter")).element as HTMLInputElement).value).toBe("هريرة");
    expect(again.findAll(byId("reference-hit"))).toHaveLength(2);
    await again.findAll(byId("reference-hit"))[1]?.trigger("click");
    await flushPromises();
    again.unmount();
    // the tree opened at the one picked, his branch open
    const third = await mountScreen(ReferenceTree, PROPS);
    await flushPromises();
    expect(third.find(".chosen .tree-label").text()).toBe("آخر");
    expect(third.find(byId("reference-hits-back")).exists()).toBe(true);
  });

  it("reads a long level a page at a time, under its pager", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    expect(w.findAll(byId("reference-tree-item"))).toHaveLength(50);
    const pager = w.find(byId("reference-tree-pager"));
    await pager.find(byId("pager-next")).trigger("click");
    expect(w.findAll(byId("reference-tree-item"))).toHaveLength(50);
    expect(pager.find(byId("pager-status")).text()).toContain("51–100");
  });

  it("opens a branch with its students, fetched once, and gives the path of a pick", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    const fold = w.find(byId("reference-tree-fold"));
    await fold.trigger("click");
    await flushPromises();
    expect(w.findAll(byId("reference-tree-item")).map((b) => b.text()).slice(0, 3)).toEqual(["صحابي 1", "تابعي", "آخر"]);
    await fold.trigger("click");
    await fold.trigger("click");
    await flushPromises();
    expect(get).toHaveBeenCalledTimes(2);
    expect(get).toHaveBeenLastCalledWith("/v1/trees/{tree}/children", { tree: "asaned", parent: 1 });
    await w.findAll(byId("reference-tree-item"))[1]?.trigger("click");
    const picked = w.emitted("pick")?.[0]?.[0] as { path: number[]; trail: string[] };
    expect(picked.path).toEqual([1001, 1011]);
    expect(picked.trail).toEqual(["صحابي 1", "تابعي"]);
  });

  it("shows no loading sign for a call that answers at once", async () => {
    const w = await mountScreen(ReferenceTree, PROPS);
    expect(w.text()).not.toContain("جارٍ التحميل");
  });
});
