import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";
import { defineComponent, h, nextTick, ref } from "vue";
import { pageCount, pageItems, pageOf, usePager } from "../pager";
import { prefs } from "../prefs";
import ListPager from "./ListPager.vue";

const pages = (w: ReturnType<typeof mount>): string[] =>
  w.findAll(".pager-pages > *").map((e) => e.text());

describe("pageItems", () => {
  it("keeps the first, the last and the pages around the current one, «…» for each run left out", () => {
    expect(pageItems(2, 30)).toEqual([1, 2, 3, "…", 30]);
    expect(pageItems(1, 30)).toEqual([1, 2, "…", 30]);
    expect(pageItems(15, 30)).toEqual([1, "…", 14, 15, 16, "…", 30]);
    expect(pageItems(30, 30)).toEqual([1, "…", 29, 30]);
  });

  it("shows a page rather than a «…» standing for it alone", () => {
    expect(pageItems(4, 30)).toEqual([1, 2, 3, 4, 5, "…", 30]);
    expect(pageItems(3, 5)).toEqual([1, 2, 3, 4, 5]);
  });

  it("has nothing for no pages and the one page for one", () => {
    expect(pageItems(1, 0)).toEqual([]);
    expect(pageItems(1, 1)).toEqual([1]);
  });

  it("counts the pages and slices the page shown, kept on the last when the list grows shorter", () => {
    expect(pageCount(1494, 50)).toBe(30);
    expect(pageCount(0, 50)).toBe(0);
    const pager = usePager(2);
    pager.page.value = 3;
    expect(pageOf([1, 2, 3, 4, 5, 6], pager)).toEqual([5, 6]);
    expect(pageOf([1, 2, 3], pager)).toEqual([3]);
  });
});

describe("ListPager", () => {
  afterEach(() => {
    prefs.digits = "latin";
  });

  it("draws the agreed look in the reader's digits: the pages, the current one marked, and where the page is", () => {
    prefs.digits = "arabic";
    const w = mount(ListPager, { props: { total: 1494, page: 2 } });
    expect(pages(w)).toEqual(["السابق", "١", "٢", "٣", "…", "٣٠", "التالي"]);
    const current = w.get(".pager-current");
    expect(current.element.tagName).toBe("SPAN");
    expect(current.attributes("aria-current")).toBe("page");
    expect(current.text()).toBe("٢");
    expect(w.get(".pager-status").text()).toBe("الصفحة ٢ من ٣٠ | ٥١–١٠٠ من ١٬٤٩٤");
    expect(w.get("nav").attributes("aria-label")).toBe("الصفحات");
    expect(w.get("[data-page='3']").attributes("aria-label")).toBe("الصفحة ٣");
  });

  it("is not there when the list fits in one page", () => {
    expect(mount(ListPager, { props: { total: 50, page: 1 } }).find("nav").exists()).toBe(false);
    expect(mount(ListPager, { props: { total: 0, page: 1 } }).find("nav").exists()).toBe(false);
    expect(mount(ListPager, { props: { total: 51, page: 1 } }).find("nav").exists()).toBe(true);
  });

  it("waits at the ends: السابق on the first page, التالي on the last", async () => {
    const w = mount(ListPager, { props: { total: 120, page: 1 } });
    expect(w.get("[data-robotframework-id='pager-prev']").attributes("disabled")).toBeDefined();
    expect(w.get("[data-robotframework-id='pager-next']").attributes("disabled")).toBeUndefined();
    await w.setProps({ page: 3 });
    expect(w.get("[data-robotframework-id='pager-prev']").attributes("disabled")).toBeUndefined();
    expect(w.get("[data-robotframework-id='pager-next']").attributes("disabled")).toBeDefined();
    expect(w.get(".pager-status").text()).toBe("الصفحة 3 من 3 | 101–120 من 120");
  });

  it("turns the pages by a number, السابق and التالي, and not while a page is read", async () => {
    const w = mount(ListPager, { props: { total: 1494, page: 2, size: 50 } });
    await w.get("[data-page='3']").trigger("click");
    await w.get("[data-robotframework-id='pager-next']").trigger("click");
    await w.get("[data-robotframework-id='pager-prev']").trigger("click");
    await w.get("[data-page='30']").trigger("click");
    expect(w.emitted("update:page")).toEqual([[3], [3], [1], [30]]);
    await w.setProps({ busy: true });
    await w.get("[data-robotframework-id='pager-next']").trigger("click");
    expect(w.emitted("update:page")).toHaveLength(4);
    expect(w.find(".pi-spinner").exists()).toBe(true);
  });

  it("takes the page size: 20 for the lists of texts", () => {
    const w = mount(ListPager, { props: { total: 45, page: 3, size: 20 } });
    expect(pages(w)).toEqual(["السابق", "1", "2", "3", "التالي"]);
    expect(w.get(".pager-status").text()).toBe("الصفحة 3 من 3 | 41–45 من 45");
  });

  it("keeps the last page when the list grows shorter than the page shown", async () => {
    const w = mount(ListPager, { props: { total: 500, page: 8 } });
    await w.setProps({ total: 120 });
    expect(w.emitted("update:page")).toEqual([[3]]);
  });

  it("goes back to the first page when the filter changes, and the list shows that page", async () => {
    const filter = ref("");
    const all = Array.from({ length: 130 }, (_, i) => `row ${i + 1}`);
    const List = defineComponent({
      setup() {
        const pager = usePager(50, [filter]);
        return () => {
          const rows = all.filter((r) => r.includes(filter.value));
          return h("div", [
            h("ul", pageOf(rows, pager).map((r) => h("li", r))),
            h(ListPager, {
              total: rows.length,
              page: pager.page.value,
              "onUpdate:page": (p: number) => (pager.page.value = p),
            }),
          ]);
        };
      },
    });
    const w = mount(List, { attachTo: document.body });
    await w.get("[data-robotframework-id='pager-next']").trigger("click");
    expect(w.findAll("li")[0]?.text()).toBe("row 51");
    expect(w.get(".pager-status").text()).toBe("الصفحة 2 من 3 | 51–100 من 130");
    filter.value = "row ";
    await nextTick();
    await nextTick();
    expect(w.findAll("li")[0]?.text()).toBe("row 1");
    expect(w.get(".pager-status").text()).toBe("الصفحة 1 من 3 | 1–50 من 130");
    w.unmount();
  });
});
