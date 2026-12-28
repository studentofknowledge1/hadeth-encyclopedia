// A popover (the platform's `popover` attribute: drawn above everything, closed by a click outside or Escape) placed
// beside what opened it, as a word's explanation or a list of books.

import { heldNow, onHeld } from "./still";

/** What a popover is beside: an element, or a word of a text. */
export type Target = Pick<Element, "isConnected" | "getBoundingClientRect">;
/** The popovers placed, each with what it is beside: when a panel folds, or the window changes its size, they go with it. */
const beside = new Map<HTMLElement, Target>();
function follow(): void {
  for (const [pop, target] of beside) {
    if (target.isConnected && pop.matches(":popover-open")) place(pop, target);
    else beside.delete(pop);
  }
}
onHeld(follow);
if (typeof window !== "undefined") window.addEventListener("resize", follow);

/** Opens the popover, if closed, and places it under `target` (above it when the window has no room below), its right
 * edge on the target's (the page is right-to-left), kept inside the window. */
export function showBeside(pop: HTMLElement, target: Target): void {
  if (typeof pop.showPopover !== "function") return;
  if (!pop.matches(":popover-open")) pop.showPopover();
  place(pop, target);
}

/** Places an open popover again, as its content grew or shrank. One higher than the room under and over its target
 *  takes the larger of the two, no higher than it, and scrolls. */
export function place(pop: HTMLElement, target: Target): void {
  beside.set(pop, target);
  pop.style.maxHeight = "";
  const gap = 6;
  const r = target.getBoundingClientRect();
  // a target scrolled out of the window counts as at its edge
  const start = Math.min(r.top, window.innerHeight);
  const end = Math.max(r.bottom, 0);
  const under = window.innerHeight - end - 2 * gap;
  const over = start - 2 * gap;
  let p = pop.getBoundingClientRect();
  const below = p.height <= under || (p.height > over && under >= over);
  if (p.height > Math.max(under, over)) {
    pop.style.maxHeight = `${Math.max(under, over)}px`;
    p = pop.getBoundingClientRect();
  }
  const top = below ? end + gap : start - gap - p.height;
  const left = Math.min(Math.max(gap, r.right - p.width), window.innerWidth - p.width - gap);
  pop.style.top = `${Math.max(gap, top)}px`;
  pop.style.left = `${Math.max(gap, left)}px`;
}

/** Closes the popover when the page scrolls under it (a scroll inside it is its own), as it would be left behind. */
export function closeOnScroll(pop: HTMLElement): () => void {
  const onScroll = (e: Event): void => {
    if (!heldNow() && !pop.contains(e.target as Node)) pop.hidePopover();
  };
  document.addEventListener("scroll", onScroll, { capture: true, passive: true });
  return () => document.removeEventListener("scroll", onScroll, { capture: true });
}

/** The card raised last (raise). */
let top: HTMLElement | null = null;

/** Puts a card (popover="manual") in the top layer, over everything shown before it: a reference's card over the
 *  explanation of a word it was opened from, a narrator's card over the reference's card whose passage names him.
 *  Shown again when another was raised after it, so the one opened last is on top (an open card already on top is
 *  left as it is: hiding it would lose the scroll of its text). */
export function raise(el: HTMLElement | null): void {
  if (el === null || typeof el.showPopover !== "function") return;
  const open = el.matches(":popover-open");
  if (open && top === el) return;
  if (open) el.hidePopover();
  el.showPopover();
  top = el;
}
