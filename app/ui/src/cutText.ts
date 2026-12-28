// A text cut with «…» (style.css .cut-end, .cut-two, and any other) tells its whole once the pointer is on it: the
// browser's own `title`, put there when the text is found cut, so no list has to say it for each of its rows. One that
// says it already is left as it is; one that says something else («اذهب إلى …») says it under the whole. A narrator's
// name is told by his card (narratorCard.ts).
import { nameAt } from "./narratorCard";

/** The letters of a text as drawn or as stored: without the joiners and the direction marks (text.ts). */
const letters = (s: string): string => s.replace(/[\u200c\u200e\u200f\s]/g, "");
const wholeOf = (s: string): string => s.replace(/[\u200c\u200e\u200f]/g, "").replace(/\s+/g, " ").trim();

/** What an element says: a list its choice, an empty field what to write in it. */
function textOf(el: Element): string {
  if (el instanceof HTMLSelectElement) return el.selectedOptions[0]?.text ?? "";
  if (el instanceof HTMLInputElement) return el.value === "" ? el.placeholder : "";
  return el.textContent;
}
const pen = typeof document === "undefined" ? null : document.createElement("canvas");
/** Whether the text of a list or a field is wider than its room (its `scrollWidth` does not say). */
function overflowsField(el: Element, s: CSSStyleDeclaration): boolean {
  const ctx = pen?.getContext("2d") ?? null;
  if (ctx === null) return false;
  ctx.font = `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;
  return ctx.measureText(textOf(el)).width > el.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight) + 1;
}

/** Whether an element shows less than its text: its line, or the lines after its last one, are cut. */
function isCut(el: Element): boolean {
  if (el instanceof HTMLSelectElement || el instanceof HTMLInputElement) return textOf(el) !== "" && overflowsField(el, getComputedStyle(el));
  if (el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight) return false;
  const s = getComputedStyle(el);
  if (s.textOverflow === "ellipsis") return el.scrollWidth > el.clientWidth;
  return /^\d/.test(s.webkitLineClamp) && el.scrollHeight > el.clientHeight + 1;
}

/** The titles put here, with what the element said of itself before. */
const put = new WeakMap<Element, { own: string; title: string }>();

function tell(el: HTMLElement): void {
  if (nameAt(el) !== null) return;
  const mine = put.get(el);
  // a title the screen has set since is its own again
  const own = mine !== undefined && mine.title === el.title ? mine.own : el.title;
  if (!isCut(el)) {
    if (own !== el.title) el.title = own;
    put.delete(el);
    return;
  }
  const whole = wholeOf(textOf(el));
  const said = own || (el.parentElement?.closest<HTMLElement>("[title]")?.title ?? "");
  if (letters(said).includes(letters(whole))) return;
  const title = said === "" ? whole : `${whole}\n${said}`;
  put.set(el, { own, title });
  if (el.title !== title) el.title = title;
}

function entered(e: Event): void {
  let el = e.target instanceof Element ? e.target : null;
  // the text is the element under the pointer or the one it is a part of
  for (let up = 0; el !== null && up < 4; up++, el = el.parentElement) if (el instanceof HTMLElement) tell(el);
}

/** Follows the pointer; the answer stops it. */
export function tellCutTexts(root: Document = document): () => void {
  root.addEventListener("pointerover", entered, { capture: true, passive: true });
  return () => root.removeEventListener("pointerover", entered, true);
}
