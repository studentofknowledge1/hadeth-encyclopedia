// What the cards that a pointer at rest opens have in common (the reference's, refCard.ts; a term's, termCard.ts): when they
// open and close, where they stand, and that they go with the page they were opened on.
import { onBeforeUnmount, type Ref } from "vue";
import { CLOSE_AFTER, OPEN_AFTER } from "./narratorCard";
import { onceItMoves, onceMoved } from "./still";

/** Where what opened a card is, in the window's coordinates. */
export interface Box {
  top: number;
  bottom: number;
  left: number;
  right: number;
}
export const boxOf = (el: Element): Box => {
  const r = el.getBoundingClientRect();
  return { top: r.top, bottom: r.bottom, left: r.left, right: r.right };
};

/** The times of a card: `enter` opens it after a moment (at once by the keyboard, or when it is the one open already),
 *  `leave` closes it unless the pointer comes over it, or back, in time. */
export function hoverTimes(close: () => void) {
  let opening: ReturnType<typeof setTimeout> | undefined;
  let closing: ReturnType<typeof setTimeout> | undefined;
  const stop = (): void => {
    clearTimeout(opening);
    clearTimeout(closing);
  };
  /** What came under a pointer at rest, by the scroll or by a list that changed, is entered (`again`) once the pointer
   *  moves on it. */
  function enter(el: Element, show: () => void, again: () => void, at: { now: boolean; open: boolean }): void {
    const later = (): boolean => onceItMoves(() => el.matches(":hover") && again(), el);
    if (!at.now && later()) return;
    stop();
    if (at.now || at.open) show();
    else opening = setTimeout(() => later() || show(), OPEN_AFTER);
  }
  /** Left by a panel's folding that took it from under the pointer: once the pointer moves. */
  function leave(e?: Event): void {
    if (e?.type !== "blur" && e?.type !== "focusout" && onceMoved(leave)) return;
    stop();
    closing = setTimeout(close, CLOSE_AFTER);
  }
  const stay = (): void => clearTimeout(closing);
  return { enter, leave, stay, stop };
}

const GAP = 6;
const EDGE = 8;

/** Under what opened it, or above it when there is more room there and less than `enough` under it; inside the window, no
 *  taller than the room. Never over it: the pointer resting on it must still click it. */
export function cardStyle(at: Box, size: { width: number; tallest: number; enough: number }): Record<string, string> {
  const width = Math.min(size.width, window.innerWidth - 2 * EDGE);
  const under = window.innerHeight - at.bottom - GAP - EDGE;
  const over = at.top - GAP - EDGE;
  const below = under >= size.enough || under >= over;
  const right = Math.min(window.innerWidth - EDGE, Math.max(width + EDGE, at.right));
  return {
    width: `${width}px`,
    left: `${right - width}px`,
    maxHeight: `${Math.min(size.tallest, below ? under : over)}px`,
    ...(below ? { top: `${at.bottom + GAP}px` } : { bottom: `${window.innerHeight - at.top + GAP}px` }),
  };
}

/** Closes a card on Escape wherever the keyboard is, when the page is scrolled under it, which leaves it behind (a scroll
 *  of its own text, or in a card opened over it, is none), and when the window changes its size. */
export function closesWithPage(el: Ref<HTMLElement | null>, close: () => void, over?: string): void {
  const onKey = (e: KeyboardEvent): void => {
    if (e.key === "Escape") close();
  };
  const onScroll = (e: Event): void => {
    const at = e.target as Node;
    if (el.value === null || el.value.contains(at)) return;
    if (over === undefined || !(at instanceof Element) || at.closest(over) === null) close();
  };
  document.addEventListener("keydown", onKey);
  document.addEventListener("scroll", onScroll, { capture: true, passive: true });
  window.addEventListener("resize", close);
  onBeforeUnmount(() => {
    document.removeEventListener("keydown", onKey);
    document.removeEventListener("scroll", onScroll, { capture: true });
    window.removeEventListener("resize", close);
  });
}
