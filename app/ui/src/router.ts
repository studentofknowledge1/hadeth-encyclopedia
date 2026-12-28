// A tiny hash router over the tabs (tabs.ts): `#/books`, `#/book/12`, `#/node/345`. No dependency. The route is the
// place the active tab shows, and the address follows it.
import { computed } from "vue";
import { activePath, goIn, goSection, keepScroll, nameStep, openTab, replaceIn, resetTabs, showTab, step, tabs } from "./tabs";

export interface Route {
  /** The first segment: `books`, `book`, `node`, `narrators`, `narrator`, `search`, `subjects`, `takhreej`, `statistics`, `comments`, `settings`. */
  name: string;
  /** The rest of the segments. */
  params: string[];
}

export function parseHash(hash: string): Route {
  const parts = hash.replace(/^#\/?/, "").split("/").filter((p) => p !== "").map(decodeURIComponent);
  return { name: parts[0] ?? "books", params: parts.slice(1) };
}

const pathOfHash = (hash: string): string => hash.replace(/^#/, "") || "/books";

resetTabs(typeof window === "undefined" ? "/books" : pathOfHash(window.location.hash));

/** The element whose scroll each tab keeps (the app's content). */
export const scroller: { el: HTMLElement | null } = { el: null };

/** The address as this module left or took it last. Another one there was set from outside, and the webview has not told of
 *  it yet (its `hashchange` comes a moment later). */
let taken = typeof window === "undefined" ? "" : window.location.hash;

/** Keeps the scroll of the place left, runs the move, and names the place shown in the address (no entry in the
 * browser's history: back and forward are each tab's). */
function move(change: () => void): void {
  if (scroller.el) keepScroll(scroller.el.scrollTop);
  change();
  if (typeof window !== "undefined" && pathOfHash(window.location.hash) !== activePath()) {
    history.replaceState(history.state, "", `#${activePath()}`);
  }
  if (typeof window !== "undefined") taken = window.location.hash;
}

/** Names the place shown (a search, once its hits are there). An address set from outside at that very moment stays: the
 *  name put over it, the step it asks for was lost. */
function nameIt(change: () => void): void {
  if (typeof window !== "undefined" && window.location.hash !== taken) change();
  else move(change);
}

/** Until when an address set by the webview itself is not a step: the mouse's back and forward buttons step in its
 *  own history too (WebKitGTK), whose places are not the tab's. */
let heldUntil = 0;

/** The webview's own step of the next moment, if one comes, is undone: the address goes back to the place the tab
 *  shows. Once: an address set after it is a step again. */
export function holdAddress(ms = 500): void {
  heldUntil = Date.now() + ms;
}

// an address set from outside (typed, or by a test) is a step in the active tab; an empty one («#», a link's whose own
// click was not heard) is no place, and never the way back to the first screen
if (typeof window !== "undefined") {
  window.addEventListener("hashchange", () => {
    taken = window.location.hash;
    const p = pathOfHash(taken);
    if (p === activePath()) return;
    const held = Date.now() < heldUntil || /^#?\/?$/.test(window.location.hash);
    heldUntil = 0;
    if (held) {
      history.replaceState(history.state, "", `#${activePath()}`);
      taken = window.location.hash;
    } else move(() => goIn(p));
  });
}

// parsed once per place: `go()` and then the browser's hashchange for the same hash give one change, not two
let last = { path: "", route: parseHash("") };
export const route = computed<Route>(() => {
  const path = activePath();
  if (path !== last.path) last = { path, route: parseHash(path) };
  return last.route;
});

const strip = (path: string): string => path.replace(/^#/, "");

/** Another place within the same content, in the active tab (the next hadith, a filter of the screen). */
export function go(path: string): void {
  move(() => goIn(strip(path)));
}

/** Other content, in a new tab as a link to `_blank` (or the tab that shows it already). */
export function open(path: string): void {
  move(() => openTab(strip(path)));
}

/** A screen of the side list: the tab on it, or the active tab goes to it. */
export function section(path: string): void {
  move(() => goSection(strip(path)));
}

/** Names the place shown without a new step in the tab's history (a book opened at its first text is that text). */
export function replace(path: string): void {
  nameIt(() => replaceIn(strip(path)));
}

/** Names a step of a tab after what its screen shows now (tabs.ts nameStep). */
export function rename(step: Record<string, unknown>, path: string, title?: string): void {
  nameIt(() => nameStep(step, path, title));
}

export function show(id: number): void {
  if (id !== tabs.active) move(() => showTab(id));
}

export function back(): void {
  move(() => step(-1));
}

export function forward(): void {
  move(() => step(1));
}

/** Runs a change of the tabs (a tab closed) keeping the scroll and the address in step. */
export function moveTabs(change: () => void): void {
  move(change);
}
