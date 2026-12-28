// The panels beside the page fold by themselves once the person starts working in it: the side
// menu (nav.ts) and the contents of a book (contents.ts). Work is what the person does in the page: a click, a word
// typed, a choice by the keyboard. It is none of: a click in the panel itself; what the page does by itself after it (it
// opens, loads, puts the cursor in its box); the pointer passing over the page, or resting on a name to read its card:
// the text would move from under it, and the click that follows would open another name than the one read of; the
// scroll, by which a page is looked over, and whose text would be laid out anew as it moves. A panel folded by hand
// stays folded; one opened by hand stays until the next work.
import { TOGETHER_MS } from "./clicks";
import { anchorAt, CONTROL, holdStill, pointedAt, type Point } from "./still";

export interface Panel {
  /** whether work at this place of the page folds it */
  over: (on: Element) => boolean;
  open: () => boolean;
  /** counts the times the person asked for it: one asked for by the very click that is work stays */
  asked: () => number;
  fold: () => void;
}
const panels = new Set<Panel>();

/** A panel that folds at work, until the answer is called. */
export function foldsAtWork(panel: Panel): () => void {
  panels.add(panel);
  return () => panels.delete(panel);
}

/** A mouse button is down: a fold would take the link from under it before it is let go, and the click would be lost. */
let pressed = false;
let pending: ReturnType<typeof setTimeout> | undefined;

/** The person works at a place of the page: the panels it folds go after what the click itself does (`wait` ms), the
 *  line clicked kept at its height. Not while the pointer, gone on since the click, is on a link or a button: it stays
 *  there, and the next work folds them. */
export function worked(on: Element, at?: Point, wait = 0): void {
  if (pressed) return;
  const beside = [...panels].filter((p) => p.open() && p.over(on)).map((p) => ({ panel: p, asked: p.asked() }));
  if (beside.length === 0) return;
  const anchor = anchorAt(on, at);
  clearTimeout(pending);
  pending = setTimeout(() => {
    const now = beside.filter(({ panel, asked }) => panel.open() && panel.asked() === asked);
    const under = wait > 0 ? (pointedAt()?.closest(CONTROL) ?? null) : null;
    if (pressed || now.length === 0 || (under !== null && !under.contains(on))) return;
    void holdStill(anchor, () => now.forEach(({ panel }) => panel.fold()));
  }, wait);
}

function clicked(e: MouseEvent): void {
  pressed = false;
  // a list opened over the page (OptionPicker.vue): the choice made in it is the work
  if (!(e.target instanceof Element) || e.target.closest("[aria-haspopup=listbox]") !== null) return;
  // a word is selected by a second click on it: the text stays until it has come, or not
  const wait = e.detail > 0 && e.target.closest(CONTROL) === null ? TOGETHER_MS : 0;
  worked(e.target, e.detail > 0 ? { x: e.clientX, y: e.clientY } : undefined, wait);
}

function typed(e: Event): void {
  pressed = false;
  if (e.target instanceof Element) worked(e.target);
}

/** A key the page took: the arrows on a row of choices, in a list. Not the shortcuts (App.vue), nor what only closes. */
function keyed(e: KeyboardEvent): void {
  if (!e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.key === "Escape" || e.key === "Tab") return;
  if (e.target instanceof Element) worked(e.target);
}

const buttons = (e: MouseEvent): void => void (pressed = (e.buttons & 1) !== 0);

/** Watches the work in a window; the answer stops it. */
export function watchWork(root: Window = window): () => void {
  const heard: [string, EventListener, boolean][] = [
    ["mousedown", buttons as EventListener, true],
    ["mouseup", buttons as EventListener, true],
    ["mousemove", buttons as EventListener, true],
    ["click", clicked as EventListener, true],
    ["input", typed, true],
    ["keydown", keyed as EventListener, false],
  ];
  for (const [type, f, capture] of heard) root.addEventListener(type, f, capture);
  return () => {
    for (const [type, f, capture] of heard) root.removeEventListener(type, f, capture);
  };
}
