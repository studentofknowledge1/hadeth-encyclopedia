// A double click on a link does what one click does. A link opens other content at once, so the
// second click of a double click fell on whatever the new screen has under the pointer: «التالي» of the book just
// opened, a narrator's name in the hadith, another narrator of a list whose order had changed. That second click, and
// the word its press would select, are dropped here, once for every link of the app.
import { activePath, activeTab, tabs } from "./tabs";

/** The time and the distance within which two clicks are one double click (the systems' own: 400 to 500 ms, 5 px). */
export const TOGETHER_MS = 500;
const TOGETHER_PX = 5;

interface Click {
  time: number;
  x: number;
  y: number;
  /** what was clicked: the button or the link, not the icon or the word in it */
  on: Element | null;
  /** whether it showed another place */
  led: boolean;
}

/** The tab shown, its step and its place. */
const placeShown = (): string => `${tabs.active}:${activeTab().at}:${activePath()}`;
const clicked = (e: MouseEvent): Element | null => (e.target instanceof Element ? (e.target.closest("a, button") ?? e.target) : null);

/** Watches the clicks of a window; the answer stops it. */
export function oneClickPerPlace(root: Window = window): () => void {
  let first: Click | null = null;

  /** Whether a press or a click is the second one of a double click whose first showed another place. The same button
   *  pressed again quickly («التالي», a step back) is asked twice. */
  function strays(e: MouseEvent): boolean {
    if (first === null || !first.led) return false;
    const together = e.timeStamp - first.time <= TOGETHER_MS && Math.hypot(e.clientX - first.x, e.clientY - first.y) <= TOGETHER_PX;
    return together && clicked(e) !== first.on;
  }

  function watch(e: MouseEvent): void {
    // the click of a key, or of a script, has no count: never half of a double click
    if (e.button !== 0 || e.detail === 0) return;
    if (strays(e)) {
      e.preventDefault();
      e.stopImmediatePropagation();
    } else if (clicked(e)?.closest(".tabbar")) {
      // tabs are closed one after the other, the next coming under the pointer
      first = null;
    } else if (e.type === "click") {
      const click: Click = { time: e.timeStamp, x: e.clientX, y: e.clientY, on: clicked(e), led: false };
      const before = placeShown();
      first = click;
      // once the click's own handlers have run: a place shown later, by something else, is not its doing
      setTimeout(() => (click.led = placeShown() !== before), 0);
    }
  }

  root.addEventListener("mousedown", watch, true);
  root.addEventListener("click", watch, true);
  return () => {
    root.removeEventListener("mousedown", watch, true);
    root.removeEventListener("click", watch, true);
  };
}
