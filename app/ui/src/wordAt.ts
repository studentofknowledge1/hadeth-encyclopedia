// The word of a text at a point, for its meaning asked for by the right click (ContextMenu.vue): the text it is in
// (PieceText.vue) opens what the lexicon says beside it, as for a word the text marks.
import type { Target } from "./popover";
import type { Point } from "./still";
import type { Read } from "./vocabulary";

/** The word asked of (the event «meaning», sent to its text), where it is, and the reading of what it means. */
export interface AskedWord {
  word: string;
  at: Target;
  read: Read;
}

/** A letter of a word, with its marks and the joiners the text is drawn with. */
const LETTER = /[\p{L}\p{M}\u200C\u200D]/u;
/** What in a text is no word of it, or has a card or a page of its own. */
const APART = ".who, .term-pop, .pg, .note-at, .note-no, .role-tag, .gdot";

export function wordAt(target: Element, at: Point): { word: string; at: Target } | null {
  if (target.closest(".text") === null || target.closest(APART) !== null) return null;
  const caret = document.caretRangeFromPoint?.(at.x, at.y) ?? null;
  const node = caret?.startContainer;
  if (caret === null || !(node instanceof Text) || !target.contains(node)) return null;
  const text = node.data;
  let from = caret.startOffset;
  let to = from;
  while (from > 0 && LETTER.test(text[from - 1] ?? "")) from--;
  while (to < text.length && LETTER.test(text[to] ?? "")) to++;
  const word = text.slice(from, to).replace(/[\u200C\u200D]/g, "");
  if (word.replace(/\p{M}/gu, "").length < 2) return null;
  const range = document.createRange();
  range.setStart(node, from);
  range.setEnd(node, to);
  // the caret of a point beside the words is at the nearest of them
  const box = range.getBoundingClientRect();
  if (at.x < box.left || at.x > box.right || at.y < box.top || at.y > box.bottom) return null;
  return {
    word,
    at: {
      get isConnected() {
        return node.isConnected;
      },
      getBoundingClientRect: () => range.getBoundingClientRect(),
    },
  };
}
