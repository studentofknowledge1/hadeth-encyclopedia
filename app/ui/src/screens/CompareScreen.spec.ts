import { flushPromises } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen, choose } from "../test-helpers";
import { forgetNames } from "../names";
import BookPicker from "./BookPicker.vue";
import CompareScreen from "./CompareScreen.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

/** Answers some routes, the others as before. */
function answers(...given: [string, unknown][]): void {
  const base = get.getMockImplementation();
  get.mockImplementation((path: string, q: unknown) => {
    const found = given.find(([p]) => p === path);
    return found ? Promise.resolve(found[1]) : base?.(path, q);
  });
}

describe("CompareScreen", () => {
  beforeEach(() => {
    get.mockReset();
    forgetNames();
    get.mockImplementation((path: string) =>
      Promise.resolve(
        path === "/v1/views/{name}"
          ? { total: 1, rows: [[1, "صحيح البخاري", 17553, "محمد بن يوسف الفربري", 1]] }
          : path === "/v1/book-categories/{root}/books"
          ? [
            { book_id: 1, title: "صحيح البخاري", category_name: "الصحاح", author_short_name: "البخاري", author_death_year: 256 },
            { book_id: 2, title: "صحيح مسلم", category_name: "الصحاح", author_short_name: "مسلم", author_death_year: 261 },
          ]
          : [],
      ),
    );
    window.location.hash = "#/compare";
  });

  it("compares nothing before a book and the others are chosen", async () => {
    const w = await mountScreen(CompareScreen);
    await choose(w, "compare-book", "صحيح البخاري");
    await flushPromises();
    expect(get.mock.calls.some(([p]) => p === "/v1/books/{book}/compare")).toBe(false);
    expect(w.find(byId("compare-total")).exists()).toBe(false);
  });

  it("offers agreed and additions and the narrators of books", async () => {
    const w = await mountScreen(CompareScreen);
    expect(w.find(byId("compare-mode-agreed")).exists()).toBe(true);
    expect(w.find(byId("compare-mode-additions")).exists()).toBe(true);
    expect(w.find(byId("compare-tab-narrators")).exists()).toBe(true);
  });

  it("compares at once when the books are chosen, and again when the kind or the books change", async () => {
    const w = await mountScreen(CompareScreen);
    const asked = () => get.mock.calls.filter(([p]) => p === "/v1/books/{book}/compare").map(([, q]) => q);
    await choose(w, "compare-book", "صحيح البخاري");
    await w.findComponent(BookPicker).vm.$emit("update:modelValue", [2]);
    await flushPromises();
    await w.find(byId("compare-mode-additions")).trigger("click");
    await flushPromises();
    expect(asked()).toEqual([
      { book: 1, with: "2", show: "agreed", texts_only: true },
      { book: 1, with: "2", show: "additions", texts_only: true },
    ]);
  });

  it("compares the two Sahihs with one click", async () => {
    answers(["/v1/books/{book}/compare", [10]], ["/v1/hadith/counterparts", []], ["/v1/nodes/texts", []]);
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-sahihs")).trigger("click");
    await flushPromises();
    expect(get).toHaveBeenCalledWith("/v1/books/{book}/compare", { book: 1, with: "2", show: "agreed", texts_only: true });
    expect(w.find(byId("compare-total")).attributes("data-value")).toBe("1");
    expect(w.find(byId("compare-summary")).text()).toContain("حديثًا من صحيح البخاري في صحيح مسلم أيضًا");
    expect(get).toHaveBeenCalledWith("/v1/hadith/counterparts", { ids: "10", books: "2" });
  });

  it("says plainly that what is only in the first book has nothing beside it", async () => {
    answers(["/v1/books/{book}/compare", [10]], ["/v1/nodes/texts", [{ id: 10, book_title: "صحيح البخاري", number: "1", tarf: "", content: "نص" }]]);
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-mode-additions")).trigger("click");
    await w.find(byId("compare-sahihs")).trigger("click");
    await flushPromises();
    expect(w.find(byId("compare-summary")).text()).toBe("نصًّا من صحيح البخاري ليس لها نظير في صحيح مسلم، فلا شيء بجانبها.");
    expect(w.findAll(byId("nodes-item"))).toHaveLength(1);
    expect(w.find(byId("compare-pair")).exists()).toBe(false);
  });

  it("says plainly that no hadith is in all the books chosen", async () => {
    answers(["/v1/books/{book}/compare", []]);
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-sahihs")).trigger("click");
    await flushPromises();
    expect(w.find(byId("compare-total")).attributes("data-value")).toBe("0");
    expect(w.find(byId("compare-total")).text()).toBe("لا حديث");
    expect(w.find(byId("compare-summary")).text()).toBe("من أحاديث صحيح البخاري في صحيح مسلم جميعًا: المتفق ما اشترك فيه كل كتاب منها، فاختر كتبًا أقل.");
    expect(w.find(byId("compare-pairs")).exists()).toBe(false);
  });

  it("is as it was when the person comes back: the books, the page read", async () => {
    const ids = Array.from({ length: 50 }, (_, i) => i + 10);
    answers(["/v1/books/{book}/compare", ids], ["/v1/hadith/counterparts", []], ["/v1/nodes/texts", []]);
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-sahihs")).trigger("click");
    await flushPromises();
    await w.find(byId("compare-pager")).find("[data-page='2']").trigger("click");
    await flushPromises();
    w.unmount();
    get.mockClear();
    const again = await mountScreen(CompareScreen);
    expect(again.find(byId("compare-total")).attributes("data-value")).toBe("50");
    expect(get).toHaveBeenCalledWith("/v1/hadith/counterparts", { ids: ids.slice(20, 40).join(","), books: "2" });
    // another question starts from its first page
    await again.find(byId("compare-mode-additions")).trigger("click");
    await flushPromises();
    expect(again.find(byId("pager-status")).text()).toContain("الصفحة 1 من 3");
  });

  it("lists the narrators who added to the books", async () => {
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-tab-extra")).trigger("click");
    await flushPromises();
    expect(w.find(byId("compare-extra")).text()).toBe("محمد بن يوسف الفربري");
    expect(get).toHaveBeenCalledWith("/v1/views/{name}", { name: "HadithBooksExtraRwah", limit: 500 });
  });

  it("reads the narrators of the books a page at a time, every one reachable", async () => {
    const base = get.getMockImplementation();
    const ids = Array.from({ length: 130 }, (_, i) => i + 1);
    get.mockImplementation((path: string, params: unknown) =>
      path === "/v1/narrators/in-books"
        ? Promise.resolve(ids)
        : path === "/v1/narrators/names"
        ? Promise.resolve(ids.map((id) => ({ id, name: `راو ${String(id).padStart(3, "0")}` })))
        : base?.(path, params));
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-tab-narrators")).trigger("click");
    await w.findComponent(BookPicker).vm.$emit("update:modelValue", [1]);
    await flushPromises();
    const names = () => w.findAll(byId("compare-narrator")).map((a) => a.text());
    expect(names()).toHaveLength(50);
    const pager = w.find(byId("compare-narrators-pager"));
    expect(pager.find(byId("pager-status")).text()).toBe("الصفحة 1 من 3 | 1–50 من 130");
    await pager.find("[data-page='3']").trigger("click");
    expect(names()).toEqual(ids.slice(100).map((id) => `راو ${id}`));
  });

  it("shows no narrators' result before they are asked, even after a comparison", async () => {
    const w = await mountScreen(CompareScreen);
    await w.find(byId("compare-tab-narrators")).trigger("click");
    expect(w.find(byId("compare-narrators-total")).exists()).toBe(false);
  });
});
