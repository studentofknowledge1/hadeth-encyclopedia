import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, mountScreen, choose, optionsOf } from "../test-helpers";
import { multi } from "../multiSearch";
import { activePath, activeTab, givenTitle, goIn, resetTabs, step } from "../tabs";
import { forgetSubjects } from "../subjects";
import SubjectsScreen from "./SubjectsScreen.vue";

const call = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => call(...a) }));
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

const item = (id: number, label: string, leaf = false) => ({
  id, label, is_leaf: leaf, node_id: null, link_id: null, rawy_id: null, results_count: null,
});
/** The topics: الحديث الشريف (1) › كتاب العلم (2), العقيدة (68) › الإيمان (70) › الملائكة (71); السيرة (80) with ten under it. */
const rows = [
  [1, "الحديث الشريف", 0], [2, "كتاب العلم", 1], [68, "العقيدة", 1], [80, "السيرة", 1], [70, "الإيمان", 68], [71, "الملائكة", 70],
  ...Array.from({ length: 10 }, (_, i) => [90 + i, `باب ${i}`, 80]),
].map(([id, title, parent_id]) => ({ id, title, parent_id }));

/** The first tab alone, there, and its address. */
const at = (path: string): void => {
  resetTabs(path);
  history.replaceState(null, "", "#" + path);
};

describe("SubjectsScreen", () => {
  beforeEach(() => {
    at("/subjects");
    open.mockReset();
    forgetSubjects();
    call.mockReset();
    call.mockImplementation((path: string, params: { id?: number } = {}) => {
      switch (path) {
        case "/v1/subjects":
          return Promise.resolve(rows);
        case "/v1/subjects/{id}/count":
          return Promise.resolve({ texts: 1000 + (params.id ?? 0) });
        case "/v1/trees/{tree}/search":
          return Promise.resolve({ total: 1, found_as: null, hits: [{ item: item(71, "الملائكة", true), above: [item(1, "الحديث الشريف"), item(68, "العقيدة"), item(70, "الإيمان")] }] });
        case "/v1/subjects/{id}/hits":
          return Promise.resolve([10154]);
        case "/v1/nodes/texts":
          return Promise.resolve([{ id: 10154, book_title: "صحيح البخاري", number: "1", tarf: "إنما الأعمال", content: "<متن>إنما الأعمال</متن>" }]);
        case "/v1/user/scopes":
          return Promise.resolve([
            { id: 3, name: "الصحيحان", definition: '{"books":[1,2]}' },
            { id: 4, name: "بلا كتب", definition: "{}" },
          ]);
        default:
          return Promise.resolve([]);
      }
    });
  });

  const mounted = async () => {
    const w = await mountScreen(SubjectsScreen);
    await flushPromises();
    return w;
  };
  type Screen = Awaited<ReturnType<typeof mounted>>;
  const press = async (w: Screen, id: string, topic: number) => {
    await w.get(`${byId(id)}[data-id="${topic}"]`).trigger("click");
    await flushPromises();
  };
  /** The columns: each its topics' titles, and the one of the way in it. */
  const columns = (w: Screen) =>
    w.findAll(byId("subjects-column")).map((c) => [c.findAll(byId("subjects-item")).length, c.find(".topic.on").exists() ? c.get(".topic.on").text() : null]);

  it("starts with the main topics as cards, each with its texts' count and its first topics, the root left out", async () => {
    const w = await mounted();
    const cards = w.findAll(byId("subjects-card"));
    expect(cards.map((c) => c.get("h3").text())).toEqual(["كتاب العلم", "العقيدة", "السيرة"]);
    expect(cards.map((c) => c.get(byId("subjects-card-count")).attributes("data-value"))).toEqual(["1002", "1068", "1080"]);
    expect(cards[2]?.findAll(byId("subjects-card-under"))).toHaveLength(8);
    expect(cards[2]?.get(".more").text()).toBe("+2");
    expect(w.text()).not.toContain("الحديث الشريف");
    expect(w.find(byId("subjects-columns")).exists()).toBe(false);
  });

  it("opens each level in a column beside the last, a topic of a card straight at it, and goes back a step at a time", async () => {
    const w = await mounted();
    await press(w, "subjects-card-under", 70);
    expect(columns(w)).toEqual([[3, "العقيدة"], [1, "الإيمان"], [1, null]]);
    expect(w.get(byId("subjects-title")).text()).toBe("الإيمان");
    expect(w.findAll(byId("subjects-path-part")).map((p) => p.text())).toEqual(["العقيدة"]);
    await press(w, "subjects-item", 71);
    expect(columns(w)).toEqual([[3, "العقيدة"], [1, "الإيمان"], [1, "الملائكة"]]);
    expect(activePath()).toBe("/subjects/71");
    await press(w, "subjects-item", 80);
    expect(columns(w)).toEqual([[3, "السيرة"], [10, null]]);
    for (const title of ["الملائكة", "الإيمان"]) {
      step(-1);
      await flushPromises();
      expect(w.get(byId("subjects-title")).text()).toBe(title);
    }
    step(-1);
    await flushPromises();
    expect(w.findAll(byId("subjects-card"))).toHaveLength(3);
  });

  it("goes along a column and between the columns by the keys", async () => {
    const w = mount(SubjectsScreen, { attachTo: document.body });
    await flushPromises();
    await press(w, "subjects-card-open", 68);
    const at = () => (document.activeElement as HTMLElement).dataset.id;
    const key = async (k: string) => {
      document.activeElement?.dispatchEvent(new KeyboardEvent("keydown", { key: k, bubbles: true, cancelable: true }));
      await flushPromises();
    };
    // the card is gone: the keyboard is on its topic
    expect(at()).toBe("68");
    const seen = [];
    for (const k of ["ArrowDown", "ArrowUp", "End", "Home", "ArrowDown", "ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowRight", "ArrowRight", "ArrowRight"]) {
      await key(k);
      seen.push(at());
    }
    // left goes into the column open beside, or opens the topic; a topic with none under it stays
    expect(seen).toEqual(["80", "68", "80", "2", "68", "70", "71", "71", "70", "68", "68"]);
    expect(activePath()).toBe("/subjects/70");
  });

  it("shows what is found with where it is, and opens the columns at the one picked, what was found a click away", async () => {
    const w = await mounted();
    await w.get(byId("reference-filter")).setValue("الملائكة");
    await vi.waitFor(() => expect(w.find(byId("reference-hit")).exists()).toBe(true));
    expect(w.get(byId("reference-hit-where")).text()).toBe("العقيدة › الإيمان");
    await w.get(byId("reference-filter")).trigger("keydown", { key: "Enter" });
    await flushPromises();
    expect(columns(w).map(([, on]) => on)).toEqual(["العقيدة", "الإيمان", "الملائكة"]);
    expect(w.find(byId("reference-hit")).exists()).toBe(false);
    await w.get(byId("reference-hits-back")).trigger("click");
    expect(w.find(byId("reference-hit")).exists()).toBe(true);
    // a step back: what was found; a topic by its address: the topic; the start from the line of the way: nothing typed
    step(-1);
    await flushPromises();
    expect(w.find(byId("reference-hit")).exists()).toBe(true);
    goIn("/subjects/2");
    await flushPromises();
    expect(w.find(byId("reference-hit")).exists()).toBe(false);
    expect(w.get(byId("subjects-title")).text()).toBe("كتاب العلم");
    await w.get(byId("subjects-path-all")).trigger("click");
    await flushPromises();
    expect((w.get(byId("reference-filter")).element as HTMLInputElement).value).toBe("");
    expect(w.findAll(byId("subjects-card"))).toHaveLength(3);
  });

  it("keeps the topic picked and marks the hadith opened from it when the screen is drawn anew", async () => {
    const w = await mounted();
    await press(w, "subjects-card-open", 2);
    await w.find(byId("nodes-item")).trigger("click");
    expect(open).toHaveBeenCalledWith("/node/10154");
    w.unmount();
    call.mockClear();
    const again = await mounted();
    expect(call).toHaveBeenCalledWith("/v1/subjects/{id}/hits", { id: 2 });
    expect(again.find("h3").text()).toBe("كتاب العلم");
    expect(again.find(byId("nodes-item")).classes()).toContain("opened");
  });

  it("lists a topic's texts alone or with the topics under it, in all books or in a scope, and keeps both choices", async () => {
    const hits = () => call.mock.calls.filter(([p]) => p === "/v1/subjects/{id}/hits").at(-1);
    const w = await mounted();
    await press(w, "subjects-card-open", 2);
    expect(hits()).toEqual(["/v1/subjects/{id}/hits", { id: 2 }]);
    expect(w.find(byId("reference-subject-only-under")).attributes("aria-checked")).toBe("true");
    await w.find(byId("reference-subject-only-only")).trigger("click");
    await flushPromises();
    expect(hits()).toEqual(["/v1/subjects/{id}/hits", { id: 2, only: true }]);
    // the scopes with books are offered (as in بحث نصي)
    expect(optionsOf(w, "reference-subject-scope")).toEqual(["جميع كتب الموسوعة", "الصحيحان"]);
    await choose(w, "reference-subject-scope", "الصحيحان");
    await flushPromises();
    expect(hits()).toEqual(["/v1/subjects/{id}/hits", { id: 2, only: true, books: "1,2" }]);
    w.unmount();
    call.mockClear();
    const again = await mounted();
    expect(call).toHaveBeenCalledWith("/v1/subjects/{id}/hits", { id: 2, only: true, books: "1,2" });
    expect(again.get(byId("reference-subject-scope")).text()).toBe("الصحيحان");
  });

  it("adds the topic picked to the multi search of بحث نصي, with or without the topics under it", async () => {
    multi.topics = [];
    const w = await mounted();
    expect(w.find(byId("reference-subject-to-search")).exists()).toBe(false);
    await press(w, "subjects-card-open", 2);
    await w.find(byId("reference-subject-only-only")).trigger("click");
    await w.find(byId("reference-subject-to-search")).trigger("click");
    expect(multi.topics).toEqual([{ id: 2, title: "كتاب العلم", only: true }]);
    expect(multi.pending).toBe(true);
    expect(open).toHaveBeenCalledWith("/search");
    multi.topics = [];
    multi.pending = false;
  });

  it("opens at the topic of its address, with its texts, and goes on from there to those around it", async () => {
    at("/subjects/70");
    const w = await mounted();
    await vi.waitFor(() => expect(w.find(byId("nodes-item")).exists()).toBe(true));
    expect(w.get(byId("subjects-title")).text()).toBe("الإيمان");
    expect(w.get(".topic.here").text()).toBe("الإيمان");
    expect(givenTitle(activeTab())).toBe("الإيمان");
    await press(w, "subjects-path-part", 68);
    // the address is the topic shown: a link to «الإيمان» does not find this tab on another
    expect(activePath()).toBe("/subjects/68");
    expect(call).toHaveBeenCalledWith("/v1/subjects/{id}/hits", { id: 68 });
  });

  it("starts with the cards when the address names no topic there is", async () => {
    at("/subjects/999");
    const w = await mounted();
    expect(w.findAll(byId("subjects-card"))).toHaveLength(3);
  });
});
