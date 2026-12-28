import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import NodeList from "./NodeList.vue";
import { resetTabs, tabs } from "../tabs";
import { refCard } from "../refCard";
import { sayingsOf } from "../soundness";
import { positionOf, resultAt, trailOf } from "../results";

const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const text = (id: number) => ({ id, book_id: 1, book_title: "كتاب", tarf: "ط" + id, number: null, content: "نص " + id });

/** The texts of the ids asked; nothing is said of their soundness. */
const texts = (p: string, ids: string) => (p === "/v1/hadith/soundness" ? [] : ids.split(",").map(Number).map(text));

describe("NodeList", () => {
  beforeEach(() => {
    get.mockReset();
  });

  it("shows the texts of the list given last, though a page of the earlier one was still coming", async () => {
    const held: (() => void)[] = [];
    get.mockImplementation((p: string, { ids }: { ids: string }) => new Promise((r) => held.push(() => r(texts(p, ids)))));
    const w = mount(NodeList, { props: { ids: [1, 2, 3] } });
    await w.setProps({ ids: [7, 8] });
    for (const r of held.reverse()) r();
    await flushPromises();
    const items = w.findAll(byId("nodes-item")).map((i) => i.find(".head").text());
    expect(items).toEqual(["ط7", "ط8"]);
  });

  it("reads its texts 20 a page, each page's texts asked for alone, from the first for another list", async () => {
    get.mockImplementation((p: string, { ids }: { ids: string }) => Promise.resolve(texts(p, ids)));
    const ids = Array.from({ length: 45 }, (_, i) => i + 1);
    const w = mount(NodeList, { props: { ids } });
    await flushPromises();
    const heads = () => w.findAll(byId("nodes-item")).map((i) => i.find(".head").text());
    expect(heads()).toHaveLength(20);
    const pager = () => w.find(byId("nodes-pager"));
    expect(pager().find(byId("pager-status")).text()).toBe("الصفحة 1 من 3 | 1–20 من 45");
    await pager().find("[data-page='3']").trigger("click");
    await flushPromises();
    expect(get).toHaveBeenCalledWith("/v1/nodes/texts", { ids: "41,42,43,44,45" });
    expect(heads()).toEqual(["ط41", "ط42", "ط43", "ط44", "ط45"]);
    await w.setProps({ ids: ids.slice(0, 30) });
    await flushPromises();
    expect(heads()[0]).toBe("ط1");
    expect(pager().find(byId("pager-current")).text()).toBe("1");
  });

  it("says of each text what our books say of its soundness, and its card has its part and page", async () => {
    vi.useFakeTimers();
    try {
      const nothing = { in_sahih: false, origins: [], rulings: [], others: 0, others_by: null, objection: null, others_all_object: false, more: [] };
      get.mockImplementation((p: string, { ids }: { ids: string }) => {
        const all = ids.split(",").map(Number);
        return Promise.resolve(p === "/v1/hadith/soundness" ? all.map((id) => ({ ...nothing, id, in_sahih: id === 61, others: id === 62 ? 2 : 0 })) : all.map((id) => ({ ...text(id), part: 3, page: 180 })));
      });
      const w = mount(NodeList, { props: { ids: [61, 62, 63] } });
      await vi.runAllTimersAsync();
      const rows = w.findAll("li").map((li) => li.text());
      expect(rows[0]).toContain("أحد الصحيحين");
      expect(rows[1]).toContain("فيه قولان للعلماء");
      expect(rows[2]).toBe("كتابط63نص 63");
      await w.findAll(byId("nodes-item"))[0]?.trigger("focus");
      expect(refCard.place).toMatchObject({ node: 61, part: 3, page: 180 });
      await w.find(byId("soundness-sayings")).trigger("click");
      expect(open).toHaveBeenLastCalledWith("/node/62");
      expect(sayingsOf.value).toBe(62);
    } finally {
      sayingsOf.value = null;
      vi.useRealTimers();
    }
  });

  it("says when its texts could not be read, apart from an empty list", async () => {
    get.mockRejectedValue(new Error("x"));
    const w = mount(NodeList, { props: { ids: [1] } });
    await flushPromises();
    expect(w.text()).toContain("تعذّرت قراءة هذه النصوص");
    const empty = mount(NodeList, { props: { ids: [], empty: "لا أحاديث." } });
    expect(empty.text()).toBe("لا أحاديث.");
  });
  it("lets the tab of a text opened from it follow the list, to the next and previous texts", async () => {
    resetTabs("/narrator/5");
    get.mockImplementation((p: string, { ids }: { ids: string }) => Promise.resolve(texts(p, ids)));
    const w = mount(NodeList, { props: { ids: [4, 8, 15, 16] } });
    await flushPromises();
    await w.findAll(byId("nodes-item"))[1]?.trigger("click");
    expect(open).toHaveBeenCalledWith("/node/8");
    // the router is mocked: the list's tab stands for the text's
    const trail = trailOf(tabs.active)!;
    expect(trail).toMatchObject({ total: 4, place: "/narrator/5" });
    expect(positionOf(trail, 8)).toBe(1);
    expect(await resultAt(trail, 2)).toBe(15);
    // the list, shown again, marks the text read last
    w.unmount();
    const again = mount(NodeList, { props: { ids: [4, 8, 15, 16] } });
    await flushPromises();
    expect(again.findAll(byId("nodes-item")).map((i) => i.classes().includes("opened"))).toEqual([false, false, true, false]);
  });
});
