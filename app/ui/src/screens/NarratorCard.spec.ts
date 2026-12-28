import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import { CLOSE_AFTER, enterName, forgetCards, leave, OPEN_AFTER, stay } from "../narratorCard";
import NarratorCard from "./NarratorCard.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));

const narrator = {
  id: 7,
  name: "مالك بن أنس بن مالك",
  short_name: "مالك بن أنس",
  rank_ibn_hajar: "الفقيه ، إمام دار الهجرة",
  rank_dhahabi: null,
  tabaqa: "السابعة",
  death_year: "179",
  hadiths_count: 1200,
  book_ids: [],
  grade: { grade: "thiqa", rank: 2, by: "ibn_hajar", from: null },
};

describe("NarratorCard", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    forgetCards();
    get.mockReset();
    get.mockResolvedValue(narrator);
  });
  afterEach(() => vi.useRealTimers());

  const name = () => document.createElement("a");

  it("opens after the pointer rests on a name, with the grade and Ibn Hajar's words", async () => {
    const w = mount(NarratorCard);
    enterName(7, name());
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(false);
    vi.advanceTimersByTime(OPEN_AFTER);
    await flushPromises();
    expect(w.find(byId("narrator-card-name")).text()).toBe("مالك بن أنس");
    expect(w.find(byId("narrator-card-grade")).text()).toContain("ثقة");
    expect(w.find(byId("narrator-card-grade")).text()).toContain("المرتبة الثانية");
    expect(w.text()).toContain("إمام دار الهجرة");
    expect(w.find(".gdot").attributes("data-grade")).toBe("thiqa");
  });

  it("quotes a scholar on a weak narrator in the book he is read in, with the place, and nowhere else", async () => {
    const source = { node_id: 448126, book_id: 48, book_title: "تهذيب الكمال", part: 15, page: 332, hadith_number: null, link_ids: [48035983] };
    const inMuslim = { book_id: 2, text: "روى له مسلم مقرونا بغيره", scholar: "المزي", source };
    get.mockResolvedValue({ ...narrator, sahih_words: [inMuslim] });
    const w = mount(NarratorCard);
    const text = (book: string): HTMLElement => {
      const page = document.createElement("article");
      page.dataset.textOf = book;
      return page.appendChild(name());
    };
    enterName(7, text("2"), true);
    await flushPromises();
    expect(w.find(byId("narrator-card-sahih")).text()).toMatch(/^«روى له مسلم مقرونا بغيره»\s*المزي،\s*تهذيب الكمال 15\/332$/);
    expect(w.find(byId("narrator-card-sahih-ref")).attributes("href")).toBe("#/node/448126/48035983");
    // the same man in صحيح البخاري, in another book, in no text
    for (const el of [text("1"), text("3"), name()]) {
      enterName(7, el, true);
      await flushPromises();
      expect(w.find(byId("narrator-card-name")).exists()).toBe(true);
      expect(w.find(byId("narrator-card-sahih")).exists()).toBe(false);
    }
  });

  it("does not open for a pointer passing over the name", async () => {
    const w = mount(NarratorCard);
    enterName(7, name());
    leave();
    vi.advanceTimersByTime(OPEN_AFTER + CLOSE_AFTER);
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(false);
    expect(get).not.toHaveBeenCalled();
  });

  it("closes when the window changes its size, as it was placed for the one before", async () => {
    const w = mount(NarratorCard);
    enterName(7, name(), true);
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(true);
    window.dispatchEvent(new Event("resize"));
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(false);
  });

  it("stays while the pointer goes over to it, and closes when it leaves", async () => {
    const w = mount(NarratorCard);
    enterName(7, name(), true);
    await flushPromises();
    leave();
    stay();
    vi.advanceTimersByTime(CLOSE_AFTER * 2);
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(true);
    leave();
    vi.advanceTimersByTime(CLOSE_AFTER);
    await flushPromises();
    expect(w.find(byId("narrator-card")).exists()).toBe(false);
  });

  it("reads a narrator once", async () => {
    mount(NarratorCard);
    enterName(7, name(), true);
    await flushPromises();
    leave();
    vi.advanceTimersByTime(CLOSE_AFTER);
    enterName(7, name(), true);
    await flushPromises();
    expect(get).toHaveBeenCalledTimes(1);
    expect(get).toHaveBeenCalledWith("/v1/narrators/{id}", { id: 7 });
  });
  it("draws a rank's digits in the app's digits, as the books' text («[8102]», al-Dhahabi's dates)", async () => {
    const { keepOnLine } = await import("../text");
    const { prefs } = await import("../prefs");
    const was = prefs.digits;
    prefs.digits = "arabic";
    get.mockResolvedValue({ ...narrator, rank_ibn_hajar: "مقبول ، وقال في موضع آخر [8102]", rank_dhahabi: "ولد 120 ، ومات 198" });
    const w = mount(NarratorCard, { attachTo: document.body });
    const watch = keepOnLine(document.body);
    enterName(7, name());
    vi.advanceTimersByTime(OPEN_AFTER);
    await flushPromises();
    expect(w.find(byId("narrator-card-ibn-hajar")).attributes("data-digits")).toBe("book");
    expect(w.find(byId("narrator-card-ibn-hajar")).text()).toContain("[٨١٠٢]");
    expect(w.find(byId("narrator-card-dhahabi")).text()).toBe("ولد ١٢٠ ، ومات ١٩٨");
    watch.disconnect();
    prefs.digits = was;
    w.unmount();
  });
});
