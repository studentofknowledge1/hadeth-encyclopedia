// The line of a text at the top of the view, told by the letters before it: the same line whatever the size and the
// font of the text and the width of the window, and after a restart (pixels would be another line in each).
import { onBeforeUnmount, watch, type Ref } from "vue";
import { dropRoom, heldNow } from "./still";

/** What the app draws in a text that is not of the book, or comes after it: page marks, grades, a role, a popover. */
const APART = ".pg, .who-dot, .role-tag, .term-pop";
const LETTER = /\p{L}/gu;
/** The room kept over the line brought to the top. */
const GAP = 8;

interface Letters {
  total: number;
  /** The place of a letter in the window. */
  rect(i: number): DOMRect;
}

function lettersOf(root: HTMLElement): Letters {
  const nodes: { text: Text; from: number }[] = [];
  let total = 0;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, (n) =>
    n instanceof Element && n.matches(APART) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT);
  while (walker.nextNode()) {
    const n = walker.currentNode;
    if (!(n instanceof Text)) continue;
    const count = n.data.match(LETTER)?.length ?? 0;
    if (count > 0) nodes.push({ text: n, from: total });
    total += count;
  }
  return {
    total,
    rect(i) {
      let k = nodes.length - 1;
      while (k > 0 && nodes[k]!.from > i) k--;
      const at = nodes[k]!;
      const letter = [...at.text.data.matchAll(LETTER)][i - at.from];
      const range = document.createRange();
      range.setStart(at.text, letter?.index ?? 0);
      range.setEnd(at.text, (letter?.index ?? 0) + (letter?.[0].length ?? 0));
      return range.getBoundingClientRect();
    },
  };
}

/** The letters before the first line at or under `top` (more than half of it seen); null when the text ends above it. */
export function lineAt(root: HTMLElement, top: number): number | null {
  const letters = lettersOf(root);
  let from = 0;
  let to = letters.total;
  while (from < to) {
    const mid = (from + to) >> 1;
    const r = letters.rect(mid);
    if ((r.top + r.bottom) / 2 >= top) to = mid;
    else from = mid + 1;
  }
  return from < letters.total ? from : null;
}

/** Where the line with that letter starts in the window (the last line of a text that has fewer); null without letters. */
export function topOfLine(root: HTMLElement, line: number): number | null {
  const letters = lettersOf(root);
  return letters.total === 0 ? null : letters.rect(Math.min(line, letters.total - 1)).top;
}

/** Keeps the line of the text shown in `line` as the person scrolls `box`, telling each move of his (`moved`), and
 *  holds it at the top when the layout changes: the size of the text or of the window, the grades that come later. `put`
 *  sets the line shown; null leaves the scroll as it is, past the text. */
export function useLine(o: {
  box: Readonly<Ref<HTMLElement | null>>;
  text: () => HTMLElement | null;
  line: Ref<number>;
  moved: () => void;
  /** the person has scrolled: past the text, to what is under it, or not */
  past?: (is: boolean) => void;
}): { leave: () => void; put: (line: number | null) => void } {
  /** The line held; null while another text comes, or when the person is past the text (its services). */
  let held: number | null = null;
  let waiting = false;
  /** The scroll set here, whose event is no move of the person. */
  let own = -1;

  function align(): void {
    const box = o.box.value;
    const text = o.text();
    if (box === null || text === null || held === null) return;
    const y = held === 0 ? null : topOfLine(text, held);
    box.scrollTop = y === null ? 0 : box.scrollTop + y - box.getBoundingClientRect().top - GAP;
    own = box.scrollTop;
  }

  function scrolled(): void {
    const box = o.box.value;
    const text = o.text();
    if (waiting || box === null || text === null || Math.abs(box.scrollTop - own) < 2) return;
    own = -1;
    held = lineAt(text, box.getBoundingClientRect().top);
    o.past?.(held === null);
    if (held === null || held === o.line.value) return;
    o.line.value = held;
    o.moved();
  }

  const resized = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(() => {
    const box = o.box.value;
    const text = o.text();
    if (waiting || held === null || box === null || text === null) return;
    // a panel beside the text folded, its line kept where the person looks (still.ts): the line now at the top is held
    if (heldNow()) held = box.scrollTop === 0 ? 0 : lineAt(text, box.getBoundingClientRect().top);
    else if (held > 0) align();
  });
  // the grades' dots come later than the text and can move its words from line to line in the same height, which the size
  // does not tell: the line held is brought back when another has taken its place
  const drawn = new MutationObserver(() => {
    const box = o.box.value;
    const text = o.text();
    if (waiting || held === null || held === 0 || box === null || text === null || heldNow()) return;
    if (lineAt(text, box.getBoundingClientRect().top) !== held) align();
  });
  watch(o.box, (box, was) => {
    was?.removeEventListener("scroll", scrolled);
    box?.addEventListener("scroll", scrolled, { passive: true });
  });
  onBeforeUnmount(() => {
    resized?.disconnect();
    drawn.disconnect();
  });

  return {
    leave: () => (waiting = true),
    put(line) {
      waiting = false;
      held = line;
      dropRoom(o.box.value);
      align();
      resized?.disconnect();
      // the text itself, and what is over it (the bar of the results comes after the text)
      const text = o.text();
      for (const el of [text, ...(o.box.value?.querySelectorAll(".results") ?? [])]) if (el) resized?.observe(el);
      drawn.disconnect();
      if (text) drawn.observe(text, { childList: true, subtree: true });
    },
  };
}
