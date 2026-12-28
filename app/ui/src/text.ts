// Arabic text drawn whole, on its line. WebKit draws a word moved by the vertical offset of its first drawn glyph, which in
// right-to-left text is the word's last character: a word ending in a haraka (اللهُ، رَضِيَ) is drawn off its line
// (measured 9-10 px in the reader with Amiri; e2e/hadith/ui/fonts-ui.robot). An invisible U+200C after each word-final
// mark keeps it on the line, on screen only: a copy gives the text as stored.
// A word-final لَا whose lam has a mark needs it too: a font that draws lam and alef as one glyph has the mark after it,
// drawn first (Scheherazade New drew لَا، إِلَّا and وَلَا 7-8 px above the line at 40 px).
// U+200C and not U+034F, because every bundled font has it (src/fonts.spec.ts): a character the chosen font lacks is
// drawn, with the word's last letter and its mark, in another font, cut from the word.

//
// The direction marks of the data (U+200E 8,405 times, U+200F 11,434 times, stray in the books' text, all of it drawn
// right to left) are left out on screen: no bundled font has U+200F, and WebKit would draw each in a system font,
// invisible but with its own line height.

import { ar } from "./prefs";

//
// The books store their own numbers in the Latin 0123 («( 1 ) كتاب بدء الوحي», «22 - حدثنا»), and none in the Arabic
// ٠١٢٣ (0 of 940,182 texts and headings, scanned on the full data). Text drawn from the books is marked with
// `data-digits="book"` (`data-digits="app"` inside it gives back the app's own words: a page mark, a popover's count):
// its digits are drawn as the app's own numbers are (`ar()`, the Arabic ٠١٢٣ by default), digit for digit, so a text
// keeps its length and a search's highlight its place. A copy gives them as stored, Latin: in a book's text every Arabic
// digit was a Latin one.

export const JOINER = "‌";

/** The attribute that marks text drawn from the books ("book") or the app's own words inside it ("app"). */
export const DIGITS = "data-digits";

/** Text as drawn: the direction marks left out, a joiner after each mark, and each لَا with a mark on its lam, that ends
 * a word (none added twice). */
export const onLine = (text: string): string =>
  text.replace(/[\u200e\u200f]/g, "").replace(/(?:\p{M}|ل\p{M}+[آأإاٱ])(?![\p{L}\p{M}‌])/gu, `$&${JOINER}`);

/** Drawn text as stored: the joiners taken out. */
export const plain = (text: string): string => text.replaceAll(JOINER, "");

/** A book's drawn digits as stored: the Arabic ٠١٢٣ as the Latin 0123. */
export const storedDigits = (text: string): string => text.replace(/[٠-٩]/g, (d) => String(d.charCodeAt(0) - 0x660));

/** Whether a text node is the books' own text (the nearest `data-digits` says "book"). */
function ofBook(t: Text): boolean {
  return t.parentElement?.closest(`[${DIGITS}]`)?.getAttribute(DIGITS) === "book";
}

/** Where text is typed or is code, it is left as it is. */
const UNTOUCHED = new Set(["TEXTAREA", "INPUT", "SCRIPT", "STYLE", "CODE", "PRE"]);

function untouched(el: Element | null): boolean {
  for (let at = el; at; at = at.parentElement) {
    if (UNTOUCHED.has(at.tagName) || (at as HTMLElement).isContentEditable) return true;
  }
  return false;
}

function fixText(t: Text): void {
  let drawn = onLine(t.data);
  if (/[0-9]/.test(drawn) && ofBook(t)) drawn = ar(drawn);
  if (drawn !== t.data) t.data = drawn;
}

/** Fields and code are not walked: their texts need no ancestor walk each. */
const skipUntouched = {
  acceptNode: (n: Node): number =>
    n.nodeType === Node.ELEMENT_NODE && (UNTOUCHED.has((n as Element).tagName) || (n as HTMLElement).isContentEditable)
      ? NodeFilter.FILTER_REJECT
      : NodeFilter.FILTER_ACCEPT,
};

function fix(node: Node): void {
  if (node.nodeType === Node.TEXT_NODE) {
    if (!untouched(node.parentElement)) fixText(node as Text);
    return;
  }
  if (node.nodeType !== Node.ELEMENT_NODE || untouched(node as Element)) return;
  const walker = document.createTreeWalker(node, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, skipUntouched);
  const texts: Text[] = [];
  while (walker.nextNode()) if (walker.currentNode.nodeType === Node.TEXT_NODE) texts.push(walker.currentNode as Text);
  texts.forEach(fixText);
}

/** Keeps every text under `root` drawn on its line, as the screens write and rewrite it: one place for every screen,
 * so no text of the books is missed. Each batch of changes is walked once: a node added and taken away again in the
 * same batch (a list redrawn) is not walked, nor one inside another added node, and the observer's own writes are
 * dropped instead of being looked at again. */
export function keepOnLine(root: Node): MutationObserver {
  fix(root);
  const watch = new MutationObserver((changes) => {
    const added = new Set<Node>();
    for (const c of changes) {
      if (c.type === "characterData") added.add(c.target);
      else c.addedNodes.forEach((n) => added.add(n));
    }
    for (const n of added) {
      if (!n.isConnected) continue;
      let inside = false;
      for (let up = n.parentNode; up !== null && up !== root; up = up.parentNode) {
        if (added.has(up)) {
          inside = true;
          break;
        }
      }
      if (!inside) fix(n);
    }
    // what this callback wrote is drawn already
    watch.takeRecords();
  });
  watch.observe(root, { subtree: true, childList: true, characterData: true });
  return watch;
}

/** The selected text nodes of the books that hold drawn (Arabic) digits. */
function bookDigitsIn(sel: Selection): Text[] {
  const found: Text[] = [];
  for (let i = 0; i < (sel.rangeCount ?? 0); i++) {
    const range = sel.getRangeAt(i);
    const top = range.commonAncestorContainer;
    const nodes: Node[] = [];
    if (top.nodeType === Node.TEXT_NODE) nodes.push(top);
    else {
      const walker = document.createTreeWalker(top, NodeFilter.SHOW_TEXT);
      while (walker.nextNode()) if (range.intersectsNode(walker.currentNode)) nodes.push(walker.currentNode);
    }
    for (const n of nodes) if (/[٠-٩]/.test((n as Text).data) && ofBook(n as Text)) found.push(n as Text);
  }
  return found;
}

/** The selection's text with the books' digits as stored: they are written back Latin for the time of reading it (the
 * same length, so the selection is put back where it was) and drawn again at once. */
function selectedAsStored(sel: Selection): string {
  const texts = bookDigitsIn(sel);
  if (texts.length === 0) return sel.toString();
  const { anchorNode, anchorOffset, focusNode, focusOffset } = sel;
  const reselect = (): void => {
    if (anchorNode && focusNode) sel.setBaseAndExtent(anchorNode, anchorOffset, focusNode, focusOffset);
  };
  const drawn = texts.map((t) => t.data);
  texts.forEach((t) => (t.data = storedDigits(t.data)));
  try {
    reselect();
    return sel.toString();
  } finally {
    texts.forEach((t, i) => (t.data = drawn[i] ?? t.data));
    reselect();
  }
}

/** The selected text as a copy gives it: as stored, without the joiners, the books' digits Latin. */
export const selectedText = (sel: Selection): string => plain(selectedAsStored(sel));

/** A copy of selected text by the keys (the menu copies `selectedText`) gives the text as stored, but for the direction
 * marks: without the joiners, the books' digits Latin. */
export function copyPlain(e: ClipboardEvent): void {
  const sel = getSelection();
  if (!sel || !e.clipboardData) return;
  const raw = sel.toString();
  const s = selectedAsStored(sel);
  if (s === raw && !s.includes(JOINER)) return;
  e.clipboardData.setData("text/plain", plain(s));
  e.preventDefault();
}
