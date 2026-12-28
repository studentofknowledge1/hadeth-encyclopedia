// What the person looks at stays where it is when a panel beside it folds or opens (work.ts). The width of everything
// beside the panel changes then: a text is laid out in other lines, and the word clicked, or under the pointer, would
// go up or down the screen. The line of it is brought back to its height by the scroll of its box, and, where the box
// has no scroll left for that (a text at its top), by room over it, taken away once out of sight.
// The pointer has not moved either: what comes under it, or goes from under it, is no wish of the person's. Until the
// pointer itself moves, a card just opened stays and no other opens in its place (`onceMoved`), the name it
// was on is lit and not the one now under it, and a click is still one on what the pointer was on (`held`).
import { nextTick } from "vue";

/** What a click is for: not the text around it. */
export const CONTROL = "a, button, input, textarea, label, summary, [role=button], [role=tab], [role=option], [role=radio], [role=treeitem]";

export interface Point {
  x: number;
  y: number;
}
/** What is kept at its height: the element, or the letter in it at a point, and where it is now (null when gone). */
export interface Anchor {
  el: Element;
  top: () => number | null;
}

/** The letter of a text of `el` at a point. */
function letterAt(el: Element, at: Point): Range | null {
  const caret = document.caretRangeFromPoint?.(at.x, at.y) ?? null;
  const text = caret?.startContainer;
  if (caret === null || !(text instanceof Text) || text.length === 0 || !el.contains(text)) return null;
  const from = Math.min(caret.startOffset, text.length - 1);
  caret.setStart(text, from);
  caret.setEnd(text, from + 1);
  return caret;
}

export function anchorAt(el: Element, at?: Point): Anchor {
  const letter = at === undefined ? null : letterAt(el, at);
  const seen = (r: DOMRect): number | null => (r.height > 0 ? r.top : null);
  return {
    el,
    top: () => (el.isConnected ? ((letter && seen(letter.getBoundingClientRect())) ?? seen(el.getBoundingClientRect())) : null),
  };
}

/** The line at the top of the view: the reader's, or the screen's. */
export function anchorInView(): Anchor | null {
  const box = document.querySelector(".reader") ?? document.querySelector(".content");
  if (box === null) return null;
  const b = box.getBoundingClientRect();
  const at = { x: b.left + b.width / 2, y: b.top + 40 };
  const el = document.elementFromPoint?.(at.x, at.y) ?? null;
  return el !== null && el !== box && box.contains(el) ? anchorAt(el, at) : null;
}

/** The box that scrolls an element up and down. */
function boxOf(el: Element): HTMLElement | null {
  for (let p = el.parentElement; p !== null; p = p.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(p).overflowY)) return p;
  }
  return null;
}

let room: { box: HTMLElement; over: number; under: number; own: [over: number, under: number] } | null = null;
let settle: ReturnType<typeof setTimeout> | undefined;

function drawRoom(): void {
  if (room === null) return;
  room.box.style.paddingTop = `${room.own[0] + room.over}px`;
  room.box.style.paddingBottom = `${room.own[1] + room.under}px`;
}

/** Once the scroll is at rest with the room over the text out of sight, the room goes and nothing seen moves. */
function scrolled(): void {
  clearTimeout(settle);
  settle = setTimeout(() => {
    if (room === null || room.over === 0 || room.box.scrollTop < room.over) return;
    const top = room.box.scrollTop - room.over;
    room.over = 0;
    drawRoom();
    room.box.scrollTop = top;
  }, 300);
}

/** Takes the room away: another text is shown in the box. */
export function dropRoom(box: HTMLElement | null): void {
  if (room === null || room.box !== box) return;
  clearTimeout(settle);
  room.box.removeEventListener("scroll", scrolled);
  room.box.style.paddingTop = room.box.style.paddingBottom = "";
  room = null;
}

function makeRoom(box: HTMLElement, over: number, under: number): void {
  if (room?.box !== box) {
    if (room !== null) dropRoom(room.box);
    const s = getComputedStyle(box);
    room = { box, over: 0, under: 0, own: [parseFloat(s.paddingTop) || 0, parseFloat(s.paddingBottom) || 0] };
    box.addEventListener("scroll", scrolled, { passive: true });
  }
  room.over += over;
  room.under += under;
  drawRoom();
}

/** Scrolls the box by `by` px down, with room where it has no scroll left. */
function shift(box: HTMLElement, by: number): void {
  if (Math.abs(by) < 1) return;
  const want = box.scrollTop + by;
  box.scrollTop = want;
  const left = want - box.scrollTop;
  if (left <= -1) makeRoom(box, -left, 0);
  else if (left >= 1) {
    makeRoom(box, 0, left);
    box.scrollTop = want;
  }
}

let holds = 0;
let holding = false;
const followers = new Set<() => void>();

/** Whether the layout is being changed by a fold just now: a scroll of this moment is none of the person's. */
export const heldNow = (): boolean => holding;
/** Called when the layout has changed: what is drawn beside a word goes with it (popover.ts). */
export function onHeld(follow: () => void): void {
  followers.add(follow);
}

const frame = (): Promise<void> =>
  new Promise((done) => (typeof requestAnimationFrame === "function" ? requestAnimationFrame(() => done()) : setTimeout(done, 0)));

/** Makes a change of the layout with the anchor kept at its height. */
export async function holdStill(anchor: Anchor | null, change: () => void): Promise<void> {
  const before = anchor?.top() ?? null;
  const hold = ++holds;
  holding = true;
  end();
  rest = pointer;
  const on = rest === null || anchor?.el.contains(under(rest)) !== true ? null : anchor.el;
  change();
  await nextTick();
  const box = anchor === null ? null : boxOf(anchor.el);
  const keep = (): void => {
    const now = anchor?.top() ?? null;
    if (before !== null && now !== null && box !== null) shift(box, now - before);
  };
  keep();
  for (const follow of followers) follow();
  // on it still, or gone with its screen: the pointer is on what it shows
  if (rest !== null && on !== null && (!on.isConnected || on.contains(under(rest)))) end();
  else if (rest !== null) {
    held = on;
    held?.setAttribute("data-held", "");
    came = under(rest)?.closest(CONTROL) ?? null;
    came?.setAttribute("data-under", "");
  }
  // rows out of sight take their own height once drawn (content-visibility): looked at once more
  await frame();
  if (hold === holds) keep();
  await frame();
  if (hold === holds) holding = false;
}

let pointer: Point | null = null;
/** Where the pointer was as the layout changed under it, until it moves. */
let rest: Point | null = null;
const waiting: (() => unknown)[] = [];
/** The hand's own unrest. */
const UNREST = 3;
/** What the pointer was on, gone from under it. */
let held: Element | null = null;
/** The link that came under it. */
let came: Element | null = null;
const under = (at: Point): Element | null => document.elementFromPoint?.(at.x, at.y) ?? null;

/** The page scrolled, or a list changed, under a pointer that has not moved since: what is under it now came there by
 *  that, and is not pointed at. */
let carried = false;
/** What the pointer's own last move brought it to, while it is on it: a scroll whose end is told only after the move
 *  carried nothing under it. */
let reached: Element | null = null;
/** Where its last move ended. */
let moving: Point | null = null;
export const pointerAtRest = (): void => void (carried = true);
/** Keeps for the pointer's next move what it does by being on `el` when it did not come to it itself; false when it did. */
export function onceItMoves(act: () => unknown, el?: Element): boolean {
  if (rest === null && (!carried || (reached !== null && el?.contains(reached) === true))) return false;
  waiting.push(act);
  return true;
}

/** Keeps for later what the layout, not the pointer, has done (a name left or entered); false when the pointer did it. */
export function onceMoved(act: () => unknown): boolean {
  if (rest === null) return false;
  waiting.push(act);
  return true;
}

function end(): void {
  rest = null;
  carried = false;
  held?.removeAttribute("data-held");
  came?.removeAttribute("data-under");
  held = came = null;
  for (const act of waiting.splice(0)) act();
}

/** The webview tells of a move after each new layout too, at the same point: that is none. */
function moved(e: MouseEvent): void {
  const was = rest ?? pointer;
  pointer = { x: e.clientX, y: e.clientY };
  // told in this order: what it left, what it came on, the move (or a press at once, without one)
  const same = pointer.x === moving?.x && pointer.y === moving.y;
  if (e.type === "pointerover") reached = same ? null : (e.target as Element);
  else if (e.type !== "pointerout" && !same) {
    reached = e.target as Element;
    moving = pointer;
  }
  if ((rest !== null || carried) && (pointer.x !== was?.x || pointer.y !== was.y)) end();
}
/** A click where the pointer rests is on what it was on. */
function clicked(e: MouseEvent): void {
  if (rest === null || e.detail === 0 || e.button !== 0) return;
  const on = Math.hypot(e.clientX - rest.x, e.clientY - rest.y) <= UNREST ? held : null;
  end();
  const inside = on?.querySelectorAll(CONTROL) ?? [];
  // of a text with several links in it, none was the one clicked
  const link = on?.isConnected === true ? (on.closest(CONTROL) ?? (inside.length === 1 ? inside[0] : null)) : null;
  if (!(link instanceof HTMLElement) || link.contains(e.target as Node)) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  link.click();
}

const POINTER = ["pointerout", "pointerover", "pointermove", "mousemove", "mousedown"] as const;
export const pointerAt = (): Point | undefined => pointer ?? undefined;
/** What the pointer is on. */
export const pointedAt = (): Element | null => (pointer === null ? null : under(pointer));

/** Follows the pointer; the answer stops it. */
export function watchPointer(root: Window = window): () => void {
  const others = (): void => {
    if (rest !== null) end();
  };
  for (const type of POINTER) root.addEventListener(type, moved as EventListener, true);
  root.addEventListener("click", clicked, true);
  for (const type of ["wheel", "keydown"]) root.addEventListener(type, others, { capture: true, passive: true });
  root.addEventListener("scroll", pointerAtRest, { capture: true, passive: true });
  return () => {
    for (const type of POINTER) root.removeEventListener(type, moved as EventListener, true);
    root.removeEventListener("click", clicked, true);
    for (const type of ["wheel", "keydown"]) root.removeEventListener(type, others, true);
    root.removeEventListener("scroll", pointerAtRest, true);
  };
}
