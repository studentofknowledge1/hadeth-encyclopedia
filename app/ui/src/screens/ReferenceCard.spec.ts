import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { byId } from "../test-helpers";
import { CLOSE_AFTER, OPEN_AFTER } from "../narratorCard";
import { enterRef, forgetRefCards } from "../refCard";
import { prefs } from "../prefs";
import { NO_MATN } from "../copy";
import ReferenceCard from "./ReferenceCard.vue";
import ReferenceLink from "./ReferenceLink.vue";

const get = vi.fn();
vi.mock("../api", async (original) => ({ ...(await original<typeof import("../api")>()), get: (...a: unknown[]) => get(...a) }));
const open = vi.fn();
vi.mock("../router", async (original) => ({ ...(await original<typeof import("../router")>()), open: (p: string) => open(p) }));

// العلل الواردة 7/111 (node 755060): al-Daraqutni's judgment on Abu Dawud 1, its passage `ربط` 75012442
const entry =
  '<مسألة>وسئل عن حديث أبي سلمة عن المغيرة. <قول ربط="75012441" نوع="المصنف">فقال: يرويه محمد بن عمرو. ' +
  '<قول ربط="75012442" نوع="حكم">والصحيح حديث المغيرة</قول>.</قول></مسألة>';

describe("ReferenceLink and ReferenceCard", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    forgetRefCards();
    get.mockReset();
    open.mockReset();
    get.mockResolvedValue({ id: 755060, content: entry });
  });
  afterEach(() => vi.useRealTimers());

  const mountBoth = () => {
    const card = mount(ReferenceCard);
    const link = mount(ReferenceLink, {
      props: { node: 755060, links: [75012442], book: "العلل الواردة في الأحاديث النبوية", part: 7, page: 111 },
    });
    return { card, link };
  };

  it("cites the book, part and page, and opens the passage's card when the pointer rests on it", async () => {
    const { card, link } = mountBoth();
    expect(link.text()).toBe("العلل الواردة في الأحاديث النبوية 7/111");
    expect(link.attributes("href")).toBe("#/node/755060/75012442");
    await link.trigger("mouseenter");
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(false);
    vi.advanceTimersByTime(OPEN_AFTER);
    await flushPromises();
    expect(card.find(byId("reference-card-title")).text()).toBe("العلل الواردة في الأحاديث النبوية 7/111");
    expect(get).toHaveBeenCalledWith("/v1/nodes/{id}", { id: 755060 });
    expect(card.findAll(byId("viewer-passage")).map((m) => m.text())).toEqual(["والصحيح حديث المغيرة"]);
    expect(card.find(byId("reference-card-text")).text()).toContain("وسئل عن حديث أبي سلمة");
  });

  it("opens the book at the passage in a new tab when clicked, and closes its card", async () => {
    const { card, link } = mountBoth();
    await link.trigger("focus");
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(true);
    await link.trigger("click");
    await flushPromises();
    expect(open).toHaveBeenCalledWith("/node/755060/75012442");
    expect(card.find(byId("reference-card")).exists()).toBe(false);
  });

  it("stays while the pointer goes over to it, closes when it leaves, and reads a node once", async () => {
    const { card, link } = mountBoth();
    await link.trigger("mouseenter");
    vi.advanceTimersByTime(OPEN_AFTER);
    await flushPromises();
    await link.trigger("mouseleave");
    await card.find(byId("reference-card")).trigger("mouseenter");
    vi.advanceTimersByTime(CLOSE_AFTER * 2);
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(true);
    await card.find(byId("reference-card")).trigger("mouseleave");
    vi.advanceTimersByTime(CLOSE_AFTER);
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(false);
    await link.trigger("focus");
    await flushPromises();
    expect(card.find(byId("viewer-passage")).exists()).toBe(true);
    expect(get).toHaveBeenCalledTimes(1);
  });

  it("closes on Escape wherever the keyboard is, on the page's scroll and on the window's new size", async () => {
    const { card, link } = mountBoth();
    await link.trigger("focus");
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(true);
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(false);
    await link.trigger("focus");
    await flushPromises();
    document.body.dispatchEvent(new Event("scroll"));
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(false);
    await link.trigger("focus");
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(true);
    window.dispatchEvent(new Event("resize"));
    await flushPromises();
    expect(card.find(byId("reference-card")).exists()).toBe(false);
  });

  it("opens no card for a reference inside the card itself", async () => {
    const { card, link } = mountBoth();
    await link.trigger("focus");
    await flushPromises();
    // a reference in a word's explanation opened from the card's passage
    const inner = mount(ReferenceLink, {
      props: { node: 1, book: "غريب الحديث", part: 1, page: 2 },
      attachTo: card.find(byId("reference-card-text")).element as HTMLElement,
    });
    await inner.trigger("focus");
    await inner.trigger("mouseenter");
    vi.advanceTimersByTime(OPEN_AFTER * 2);
    await flushPromises();
    expect(card.find(byId("reference-card")).attributes("data-node")).toBe("755060");
    expect(get).toHaveBeenCalledTimes(1);
    inner.unmount();
  });

  it("puts a large card above or under what opened it, never over it (the pointer on a hit must still click it)", async () => {
    const card = mount(ReferenceCard);
    const hit = document.createElement("a");
    // a hit in the middle of the window (768 high): too little room on either side for a large card's 360 px
    hit.getBoundingClientRect = () => ({ top: 300, bottom: 450, left: 0, right: 900, width: 900, height: 150, x: 0, y: 0, toJSON: () => ({}) });
    enterRef({ node: 755060, links: [], book: "كتاب", part: null, page: null, number: null, large: true }, hit, true);
    await flushPromises();
    const style = (card.find(byId("reference-card")).element as HTMLElement).style;
    expect(parseFloat(style.top)).toBeGreaterThanOrEqual(450);
    expect(parseFloat(style.maxHeight)).toBeLessThanOrEqual(768 - 450);
    card.unmount();
  });
  it("is half the window at most where the window holds few lines", async () => {
    const card = mount(ReferenceCard);
    const hit = document.createElement("a");
    hit.getBoundingClientRect = () => ({ top: 10, bottom: 40, left: 0, right: 900, width: 900, height: 30, x: 0, y: 0, toJSON: () => ({}) });
    const place = { node: 755060, links: [], book: "كتاب", part: null, page: null, number: null, large: true };
    enterRef(place, hit, true);
    await flushPromises();
    const style = (card.find(byId("reference-card")).element as HTMLElement).style;
    expect(style.maxHeight).toBe("553px");
    prefs.uiScale = 150;
    await flushPromises();
    expect(style.maxHeight).toBe("384px");
    prefs.uiScale = 100;
    card.unmount();
  });
  it("is as much wider as the interface is larger (its words are), within the window", async () => {
    const card = mount(ReferenceCard);
    const at = document.createElement("a");
    at.getBoundingClientRect = () => ({ top: 10, bottom: 30, left: 0, right: 900, width: 900, height: 20, x: 0, y: 0, toJSON: () => ({}) });
    prefs.uiScale = 150;
    enterRef({ node: 755060, links: [], book: "كتاب", part: null, page: null, number: null }, at, true);
    await flushPromises();
    const style = (card.find(byId("reference-card")).element as HTMLElement).style;
    expect(style.width).toBe("840px");
    prefs.uiScale = 100;
    await flushPromises();
    expect(style.width).toBe("560px");
    card.unmount();
  });

  it("copies the text with its reference by its button or Ctrl+C, and says so a moment", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    const card = mount(ReferenceCard, { attachTo: document.body });
    enterRef({ node: 755060, links: [], book: "العلل الواردة", part: 7, page: 111, number: "12", large: true }, document.body);
    await vi.advanceTimersByTimeAsync(OPEN_AFTER + 10);
    await flushPromises();
    const copy = card.get(byId("reference-card-copy"));
    expect(copy.attributes("title")).toBe("انسخ النص كله مع مرجعه (Ctrl+C)");
    await copy.trigger("click");
    // what is said of its soundness is asked first
    await vi.advanceTimersByTimeAsync(1);
    await flushPromises();
    expect(writeText).toHaveBeenCalledWith(
      "وسئل عن حديث أبي سلمة عن المغيرة. فقال: يرويه محمد بن عمرو. والصحيح حديث المغيرة.\n\n(العلل الواردة، حديث 12، جزء 7 صفحة 111)",
    );
    expect(copy.text()).toBe("نُسخ");
    await vi.advanceTimersByTimeAsync(2000);
    expect(copy.text()).toBe("");
    // no matn is tagged in it: its button is off, and says why
    expect(card.get(byId("reference-card-copy-matn")).attributes()).toMatchObject({ disabled: "", title: NO_MATN });
    // Ctrl+C with nothing selected copies the card too (the keyboard's way to it)
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "c", code: "KeyC", ctrlKey: true, bubbles: true }));
    await vi.advanceTimersByTimeAsync(1);
    await flushPromises();
    expect(writeText).toHaveBeenCalledTimes(2);
    card.unmount();
  });
});
