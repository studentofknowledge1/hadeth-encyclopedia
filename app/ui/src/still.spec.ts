import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { card, closeCard, enterName, leave } from "./narratorCard";
import { anchorAt, dropRoom, holdStill, onceItMoves, onceMoved, watchPointer } from "./still";

vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  get: () => Promise.resolve({ id: 4, name: "آدم" }),
}));

/** A box that scrolls (`most` px at most) over a word at `y` px of its text (jsdom has no layout). */
function laidOut(y: number, scroll: number, most: number) {
  document.body.innerHTML = '<div style="overflow-y: auto; padding-top: 5px"><b>كلمة</b></div>';
  const box = document.querySelector("div")!;
  const word = document.querySelector("b")!;
  const at = { y };
  let top = scroll;
  const pad = (side: "paddingTop" | "paddingBottom"): number => parseFloat(box.style[side]) || 0;
  Object.defineProperty(box, "scrollTop", {
    get: () => top,
    set: (v: number) => (top = Math.max(0, Math.min(most + pad("paddingBottom"), v))),
  });
  word.getBoundingClientRect = () => ({ top: at.y + pad("paddingTop") - 5 - top, height: 20 }) as DOMRect;
  return { box, word, at };
}
const seen = (word: Element): number => word.getBoundingClientRect().top;

describe("holdStill", () => {
  let stop: () => void;
  beforeEach(() => (stop = watchPointer()));
  afterEach(() => {
    dropRoom(document.querySelector("div"));
    window.dispatchEvent(new WheelEvent("wheel"));
    closeCard();
    stop();
  });

  it("keeps the word at its height by the scroll of its box", async () => {
    const { box, word, at } = laidOut(500, 300, 900);
    await holdStill(anchorAt(word), () => (at.y = 380));
    expect(box.scrollTop).toBe(180);
    expect(seen(word)).toBe(200);
    expect(box.style.paddingBottom).toBe("");
  });

  it("makes room over a text at its top, gone with the next text", async () => {
    const { box, word, at } = laidOut(200, 0, 900);
    box.style.paddingTop = "5px";
    await holdStill(anchorAt(word), () => (at.y = 140));
    expect(seen(word)).toBe(200);
    expect(box.style.paddingTop).toBe("65px");
    dropRoom(box);
    expect(box.style.paddingTop).toBe("");
  });

  it("makes room under a text at its end", async () => {
    const { box, word, at } = laidOut(500, 300, 300);
    await holdStill(anchorAt(word), () => (at.y = 540));
    expect(seen(word)).toBe(200);
    expect(box.style.paddingBottom).toBe("40px");
  });

  it("takes the room over the text away once it is out of sight, nothing seen moving", async () => {
    const { box, word, at } = laidOut(200, 0, 900);
    box.style.paddingTop = "5px";
    await holdStill(anchorAt(word), () => (at.y = 140));
    box.scrollTop = 100;
    const before = seen(word);
    box.dispatchEvent(new Event("scroll"));
    await new Promise((done) => setTimeout(done, 350));
    expect(box.style.paddingTop).toBe("5px");
    expect(box.scrollTop).toBe(40);
    expect(seen(word)).toBe(before);
  });

  it("keeps the card of a name that went from under the pointer until the pointer moves", async () => {
    const { word } = laidOut(200, 0, 900);
    const move = (x: number): boolean => word.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: x, clientY: 9 }));
    move(50);
    enterName(4, word, true);
    await holdStill(anchorAt(word), () => undefined);
    // the webview's own events after a new layout: the pointer is where it was
    leave();
    move(50);
    const other = vi.fn();
    expect(onceMoved(other)).toBe(true);
    await new Promise((done) => setTimeout(done, 250));
    expect(card.id).toBe(4);
    expect(other).not.toHaveBeenCalled();
    move(60);
    expect(other).toHaveBeenCalledTimes(1);
    await new Promise((done) => setTimeout(done, 250));
    expect(card.id).toBeNull();
    expect(onceMoved(other)).toBe(false);
  });

  it("gives a click where the pointer rests to the name it was on, and to what is there once the pointer moved", async () => {
    const { word } = laidOut(200, 0, 900);
    const box = word.parentElement!;
    box.insertAdjacentHTML("beforeend", "<a class='was'>قبل</a><a class='now'>بعد</a>");
    const [was, now] = [box.querySelector<HTMLElement>(".was")!, box.querySelector<HTMLElement>(".now")!];
    let there: Element = was;
    document.elementFromPoint = () => there;
    const clicks: string[] = [];
    for (const a of [was, now]) a.onclick = () => void clicks.push(a.className);
    const mouse = (on: Element, type: string, x: number): boolean =>
      on.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, detail: 1, clientX: x, clientY: 9 }));
    mouse(was, "mousemove", 50);
    await holdStill(anchorAt(was), () => (there = now));
    expect(was.hasAttribute("data-held")).toBe(true);
    expect(now.hasAttribute("data-under")).toBe(true);
    mouse(now, "click", 50);
    expect(clicks).toEqual(["was"]);
    expect(box.querySelector("[data-held], [data-under]")).toBeNull();
    await holdStill(anchorAt(now), () => (there = was));
    mouse(was, "mousemove", 51);
    mouse(was, "click", 51);
    expect(clicks).toEqual(["was", "was"]);
    // gone with its screen: nothing is held
    await holdStill(anchorAt(was), () => {
      was.remove();
      there = now;
    });
    mouse(now, "click", 51);
    expect(clicks).toEqual(["was", "was", "now"]);
    // a text with several links, clicked beside them: none of them is opened for it
    box.insertAdjacentHTML("beforeend", "<p><a class='one'>أ</a><a class='two'>ب</a></p>");
    const text = box.querySelector("p")!;
    text.onclick = () => void clicks.push("text");
    for (const a of text.querySelectorAll("a")) a.onclick = () => void clicks.push(a.className);
    there = text;
    mouse(text, "mousemove", 60);
    await holdStill(anchorAt(text), () => (there = box));
    mouse(box, "click", 60);
    expect(clicks).toEqual(["was", "was", "now"]);
    Reflect.deleteProperty(document, "elementFromPoint");
  });

  it("points at nothing the scroll brought under the pointer, until the pointer moves", async () => {
    const { box } = laidOut(200, 0, 900);
    const move = (x: number): boolean => box.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: x, clientY: 9 }));
    const act = vi.fn();
    move(5);
    expect(onceItMoves(act)).toBe(false);
    box.dispatchEvent(new Event("scroll"));
    expect(onceItMoves(act)).toBe(true);
    // the webview tells of a move after a scroll, at the same point
    move(5);
    expect(act).not.toHaveBeenCalled();
    // what the layout did not do is done at once: the card of what was left closes
    expect(onceMoved(act)).toBe(false);
    move(6);
    expect(act).toHaveBeenCalledOnce();
    expect(onceItMoves(act)).toBe(false);
  });

  it("points at what the pointer came to itself, though the scroll before it is told of after", async () => {
    const { box, word } = laidOut(200, 0, 900);
    const tell = (on: Element, type: string, x: number): boolean => on.dispatchEvent(new MouseEvent(type, { bubbles: true, clientX: x, clientY: 9 }));
    const act = vi.fn();
    tell(box, "pointermove", 20);
    // as the webview tells of a move: what was left, what is entered, the move
    tell(box, "pointerout", 21);
    tell(word, "pointerover", 21);
    tell(word, "pointermove", 21);
    box.dispatchEvent(new Event("scroll"));
    expect(onceItMoves(act, word)).toBe(false);
    // another that the scroll brings under it is not pointed at, nor the first when it comes back
    tell(word, "pointerout", 21);
    tell(box, "pointerover", 21);
    expect(onceItMoves(act, box)).toBe(true);
    tell(word, "pointerover", 21);
    expect(onceItMoves(act, word)).toBe(true);
    // a press told without a move before it: what the list it closes leaves under the pointer is not pointed at
    tell(box, "pointerover", 30);
    tell(box, "mousedown", 30);
    box.dispatchEvent(new Event("scroll"));
    tell(word, "pointerover", 30);
    expect(onceItMoves(act, word)).toBe(true);
  });

  it("closes the card left by the keyboard, wherever the pointer rests", async () => {
    const { word } = laidOut(200, 0, 900);
    word.dispatchEvent(new MouseEvent("mousemove", { bubbles: true, clientX: 5, clientY: 9 }));
    enterName(4, word, true);
    await holdStill(anchorAt(word), () => undefined);
    leave(new FocusEvent("blur"));
    await new Promise((done) => setTimeout(done, 250));
    expect(card.id).toBeNull();
  });
});
