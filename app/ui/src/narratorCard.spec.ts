import { flushPromises } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { card, CLOSE_AFTER, forgetCards, OPEN_AFTER, watchNames } from "./narratorCard";

const get = vi.fn();
vi.mock("./api", async (original) => ({ ...(await original<typeof import("./api")>()), get: (...a: unknown[]) => get(...a) }));

describe("the names that have the card", () => {
  let stop: () => void;
  const at = (id: string): HTMLElement => document.getElementById(id)!;
  const say = (el: Element, type: string, init: MouseEventInit = {}) => el.dispatchEvent(new MouseEvent(type, { bubbles: true, ...init }));
  /** The pointer moved to an element, and at rest there. */
  let x = 0;
  const rest = async (el: Element, ms = OPEN_AFTER) => {
    say(el, "mouseover", { clientX: ++x });
    vi.advanceTimersByTime(ms);
    await flushPromises();
  };

  beforeEach(() => {
    vi.useFakeTimers();
    forgetCards();
    get.mockReset();
    get.mockImplementation((_: string, { id }: { id: number }) => Promise.resolve({ id, name: "راو " + id }));
    document.body.innerHTML = `
      <ul data-card-beside><li><a id="row" href="#/narrator/7"><span id="word">مالك</span></a></li></ul>
      <a id="link" href="#/narrator/8" tabindex="0">نافع</a>
      <span id="choice" data-card-of="9">سالم</span>
      <span id="none" data-card-of="">لا أحد</span>
      <a id="tab" href="#/narrators">الرواة</a>
      <div data-no-card><a id="own" href="#/narrator/7">مالك</a></div>
      <div class="ncard"><a id="in-card" href="#/narrator/7">ترجمته</a></div>
      <p id="text">نص</p>`;
    stop = watchNames();
  });
  afterEach(() => {
    stop();
    document.body.innerHTML = "";
    vi.useRealTimers();
  });

  it("are every link to a narrator, a list made later too, and what says whose it is", async () => {
    await rest(at("link"));
    expect(card.id).toBe(8);
    await rest(at("choice"));
    expect(card.id).toBe(9);
    document.body.insertAdjacentHTML("beforeend", `<a id="later" href="#/narrator/10">عمر</a>`);
    await rest(at("later"));
    expect(card.id).toBe(10);
  });

  it("are not other links, a name without a man, nor where the card is not wanted", async () => {
    for (const id of ["tab", "none", "own", "in-card", "text"]) {
      await rest(at(id));
      expect(card.id, id).toBeNull();
    }
  });

  it("open once for all the parts of a name, and close when it is left, or gone with its list", async () => {
    await rest(at("row"));
    expect(card.id).toBe(7);
    expect(card.beside).toBe(true);
    say(at("word"), "mouseover");
    vi.advanceTimersByTime(CLOSE_AFTER * 2);
    expect(card.id).toBe(7);
    at("row").remove();
    say(at("text"), "mouseover");
    vi.advanceTimersByTime(CLOSE_AFTER);
    expect(card.id).toBeNull();
    await rest(at("link"));
    expect(card.beside).toBe(false);
    say(at("link"), "mouseout", { relatedTarget: null });
    vi.advanceTimersByTime(CLOSE_AFTER);
    expect(card.id).toBeNull();
  });

  it("have none after a click on them until the pointer has left: what it opened is looked at", async () => {
    await rest(at("row"));
    say(at("word"), "mousedown");
    expect(card.id).toBeNull();
    at("row").focus();
    await rest(at("word"));
    expect(card.id).toBeNull();
    say(at("text"), "mouseover");
    await rest(at("word"));
    expect(card.id).toBe(7);
  });

  it("open at once for the keyboard on them", async () => {
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    at("link").focus();
    await flushPromises();
    expect(card.id).toBe(8);
    at("link").blur();
    vi.advanceTimersByTime(CLOSE_AFTER);
    expect(card.id).toBeNull();
  });

  it("open none in a list that changes under a pointer at rest as its filter is typed", async () => {
    document.body.insertAdjacentHTML("beforeend", `<input id="filter">`);
    say(at("text"), "mousemove", { clientX: 5, clientY: 9 });
    at("filter").dispatchEvent(new KeyboardEvent("keydown", { key: "م", bubbles: true }));
    say(at("link"), "mouseover", { clientX: 5, clientY: 9 });
    say(at("link"), "mousemove", { clientX: 5, clientY: 9 });
    vi.advanceTimersByTime(OPEN_AFTER);
    expect(card.id).toBeNull();
    say(at("link"), "mousemove", { clientX: 6, clientY: 9 });
    vi.advanceTimersByTime(OPEN_AFTER);
    expect(card.id).toBe(8);
  });

  it("open none when the list moves and another name comes under a pointer that did not", async () => {
    const at10 = { clientX: 10, clientY: 10 };
    say(at("row"), "mouseover", at10);
    say(at("row"), "mousedown", at10);
    // the man opened is added over the list: the next one is under the pointer now
    say(at("link"), "mouseover", at10);
    say(at("link"), "mousemove", at10);
    vi.advanceTimersByTime(OPEN_AFTER * 2);
    await flushPromises();
    expect(card.id).toBeNull();
    say(at("link"), "mousemove", { clientX: 11, clientY: 10 });
    vi.advanceTimersByTime(OPEN_AFTER);
    await flushPromises();
    expect(card.id).toBe(8);
    // and a card open closes when its name goes from under the pointer
    say(at("choice"), "mouseover", { clientX: 11, clientY: 10 });
    vi.advanceTimersByTime(CLOSE_AFTER);
    expect(card.id).toBeNull();
  });

  it("close again for a man with no record", async () => {
    const { notFound } = await import("./test-helpers");
    get.mockImplementation(notFound);
    await rest(at("choice"));
    await flushPromises();
    expect(card.id).toBeNull();
  });
});
