import { flushPromises, mount, type VueWrapper } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import { resetTabs, tabs } from "../tabs";
import { trailOf } from "../results";
import CounterpartList from "./CounterpartList.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const BUKHARI = { book_id: 1, title: "صحيح البخاري" };
const MUSLIM = { book_id: 2, title: "صحيح مسلم" };
const DAWUD = { book_id: 3, title: "سنن أبي داود" };
const place = (id: number, book_id: number) => ({ id, book_id, number: `${id} `, part: 1, page: id });
/** Each hadith has three counterparts in مسلم and one in أبي داود. */
const counterparts = (id: number) => [
  { ...place(id + 1000, 2), note: "بمثله  مختصرا." },
  { ...place(id + 2000, 2), note: null },
  { ...place(id + 3000, 2), note: "بمعناه." },
  { ...place(id + 4000, 3), note: null },
];
const TEXTS: Record<number, string> = {
  10: "حدثنا <متن ربط=\"1\">إنما الأعمال بالنيات</متن>",
  1010: "أخبرنا <متن>إنما الأعمال بالنية</متن>",
  2010: "أخبرنا فلان بنحوه",
};

let ids: number[];
let width: number;
const matns = (w: VueWrapper) => w.findAll(byId("compare-matn")).map((x) => x.text());
const reads = (path: string) => get.mock.calls.filter(([p]) => p === path).map(([, q]) => q as Record<string, string>);

async function show(others = [MUSLIM], page = 1): Promise<VueWrapper> {
  const w = mount(CounterpartList, {
    props: { ids, book: BUKHARI, others, page, "onUpdate:page": (p: number | undefined) => void w.setProps({ page: p ?? 1 }) },
    attachTo: document.body,
  });
  await flushPromises();
  return w;
}

describe("CounterpartList", () => {
  beforeEach(() => {
    resetTabs("/compare");
    ids = [10];
    width = 1000;
    vi.spyOn(HTMLElement.prototype, "clientWidth", "get").mockImplementation(() => width);
    get.mockReset();
    get.mockImplementation((path: string, q: { ids: string; books?: string }) => {
      const asked = q.ids.split(",").map(Number);
      if (path === "/v1/hadith/counterparts") {
        const books = (q.books ?? "").split(",").map(Number);
        return Promise.resolve(asked.map((id) => ({ ...place(id, 1), counterparts: id === 99 ? [] : counterparts(id).filter((c) => books.includes(c.book_id)) })));
      }
      return Promise.resolve(asked.map((id) => ({ ...place(id, 0), book_title: "", tarf: "", content: TEXTS[id] ?? `<متن>متن ${id}</متن>` })));
    });
  });

  it("shows each hadith with the nearest of the other book beside it, their references, the note and what differs", async () => {
    const w = await show();
    expect(matns(w)).toEqual(["إنما الأعمال بالنيات", "إنما الأعمال بالنية"]);
    expect(w.findAll(byId("compare-ref")).map((a) => a.text())).toEqual(["صحيح البخاري 1/10 برقم 10", "صحيح مسلم 1/1010 برقم 1010"]);
    expect(w.findAll(byId("compare-ref")).map((a) => a.attributes("href"))).toEqual(["#/node/10", "#/node/1010"]);
    expect(w.findAll(byId("compare-note")).map((x) => x.text())).toEqual(["بمثله مختصرا."]);
    expect(w.findAll(byId("compare-differs")).map((x) => x.text())).toEqual(["بالنيات", "بالنية"]);
    expect(w.find(byId("compare-beside")).exists()).toBe(false);
  });

  it("has every other place of the hadith one click away, with their count, and keeps the one chosen", async () => {
    const w = await show();
    expect(w.find(byId("compare-places")).text()).toContain("3 مواضع:");
    expect(w.findAll(byId("compare-place")).map((b) => b.attributes("title"))).toEqual([
      "صحيح مسلم 1/1010 برقم 1010، بمثله مختصرا.",
      "صحيح مسلم 1/2010 برقم 2010",
      "صحيح مسلم 1/3010 برقم 3010، بمعناه.",
    ]);
    await w.findAll(byId("compare-place"))[1]?.trigger("click");
    await flushPromises();
    // a text without a matn is shown whole, and nothing in it is marked
    expect(matns(w)).toEqual(["إنما الأعمال بالنيات", "أخبرنا فلان بنحوه"]);
    expect(w.findAll(byId("compare-differs"))).toHaveLength(0);
    w.unmount();
    const again = await show();
    expect(matns(again)[1]).toBe("أخبرنا فلان بنحوه");
  });

  it("reads the texts of the page shown only, and only those drawn", async () => {
    ids = Array.from({ length: 50 }, (_, i) => i + 10);
    const w = await show();
    expect(reads("/v1/hadith/counterparts")).toEqual([{ ids: ids.slice(0, 20).join(","), books: "2" }]);
    expect(reads("/v1/nodes/texts").map((q) => q.ids?.split(",").length)).toEqual([40]);
    await w.find(byId("compare-pager")).find("[data-page='3']").trigger("click");
    await flushPromises();
    expect(w.findAll(byId("compare-pair")).map((x) => x.attributes("data-node"))).toEqual(ids.slice(40).map(String));
  });

  it("gives a column to each book there is room for, else a row of the books to choose from", async () => {
    width = 1400;
    const w = await show([MUSLIM, DAWUD]);
    const books = () => w.findAll(byId("compare-counterpart")).map((x) => x.attributes("data-book"));
    expect(books()).toEqual(["2", "3"]);
    // beside two texts the hadith's own words are not marked, theirs are
    expect(w.find(byId("compare-own")).find(byId("compare-differs")).exists()).toBe(false);
    expect(w.find(byId("compare-beside")).exists()).toBe(false);
    w.unmount();
    width = 700;
    const narrow = await show([MUSLIM, DAWUD]);
    expect(narrow.findAll(byId("compare-counterpart")).map((x) => x.attributes("data-book"))).toEqual(["2"]);
    await narrow.find(byId("compare-beside-3")).trigger("click");
    await flushPromises();
    expect(narrow.findAll(byId("compare-counterpart")).map((x) => x.attributes("data-book"))).toEqual(["3"]);
    expect(matns(narrow)[1]).toBe("متن 4010");
  });

  it("opens a hadith in its tab, following the list, and marks the one opened", async () => {
    ids = [10, 11];
    const w = await show();
    await w.findAll(byId("compare-ref"))[0]?.trigger("click");
    expect(tabs.list.map((t) => t.stack[t.at])).toEqual(["/compare", "/node/10"]);
    expect(trailOf(tabs.active)?.total).toBe(2);
    trailOf(tabs.active)?.seen?.(1, 11);
    tabs.active = 0;
    w.unmount();
    const again = await show();
    expect(again.findAll(".opened").map((x) => x.attributes("data-node"))).toEqual(["11"]);
  });

  it("says so where the data does not tell the place", async () => {
    ids = [99];
    const w = await show();
    expect(w.find(byId("compare-counterpart")).text()).toBe("صحيح مسلم لا تذكر البيانات موضعه في هذا الكتاب.");
  });

  it("cuts a long matn, and unfolds the two of its row together", async () => {
    TEXTS[20] = `<متن>${Array.from({ length: 300 }, (_, i) => `ك${i}`).join(" ")}</متن>`;
    ids = [20];
    const w = await show();
    expect(matns(w)[0]?.split(" ").length).toBeLessThan(90);
    await w.find(byId("compare-whole")).trigger("click");
    expect(matns(w)[0]?.split(" ")).toHaveLength(300);
  });

  it("cuts two long matns to the same part of them", async () => {
    const words = (c: string, n: number): string[] => Array.from({ length: n }, (_, i) => `${c}${i}`);
    TEXTS[30] = `<متن>${[...words("ا", 200), ...words("م", 90)].join(" ")}</متن>`;
    TEXTS[1030] = `<متن>${[...words("م", 90), ...words("ب", 200)].join(" ")}</متن>`;
    ids = [30];
    const w = await show();
    const [own, beside] = matns(w).map((t) => t.replaceAll("…", "").trim().split(" "));
    expect(own?.every((x) => x.startsWith("م"))).toBe(true);
    expect(beside).toEqual(own);
  });

  it("says that the texts could not be read", async () => {
    get.mockImplementation(() => Promise.reject(new Error("no")));
    const w = await show();
    expect(w.text()).toContain("تعذّرت قراءة هذه النصوص.");
  });
});
