// Letters the way a reader compares them: no harakat or tatweel, one form of alef, ya and ta marbuta, so that a
// filter typed as إبراهيم finds ابراهيم and a word typed without vowels finds its vowelled text.
const FOLDED: Record<string, string> = { أ: "ا", إ: "ا", آ: "ا", ٱ: "ا", ى: "ي", ة: "ه" };

export function fold(s: string): string {
  return s.replace(/[ً-ٰـأإآٱىة]/g, (c) => FOLDED[c] ?? "").toLowerCase();
}

/** The folded words of what is typed (none for an empty filter). */
function words(needle: string): string[] {
  return fold(needle)
    .split(/\s+/)
    .filter((w) => w !== "");
}

/** Whether every word of `needle` occurs in `haystack`, in the folded form of both (an empty needle matches). */
export function has(haystack: string | null | undefined, needle: string): boolean {
  const ws = words(needle);
  if (ws.length === 0) return true;
  const h = fold(haystack ?? "");
  return ws.every((w) => h.includes(w));
}

/** A list made ready to be filtered as the person types: the text of each item is folded once, here, so that a
 * keystroke folds only what is typed (30,087 narrators: 35 ms a keystroke folding every name, 2 ms this way). */
export interface Filterable<T> {
  items: readonly T[];
  keys: string[];
  /** the places of the items, the likeliest first: the order of those found equally close; the list's own without it */
  order?: readonly number[];
}

/** `text` gives what an item is found by; several texts are found as one (each word in any of them). `weight`: of the
 * items found equally close, the heaviest first (the narrator of 7,834 hadiths before his namesake of none). */
export function filterable<T>(
  items: readonly T[],
  text: (item: T) => string | null | undefined | (string | null | undefined)[],
  weight?: (item: T) => number,
): Filterable<T> {
  const weights = weight && items.map(weight);
  return {
    items,
    ...(weights ? { order: items.map((_, i) => i).sort((a, b) => (weights[b] as number) - (weights[a] as number)) } : {}),
    keys: items.map((it) => {
      const t = text(it);
      return Array.isArray(t) ? t.map((x) => fold(x ?? "")).join("\n") : fold(t ?? "");
    }),
  };
}

/** How closely a folded text holds what was typed, best first: the whole of one of its texts, at the start of one,
 * as whole words, inside a word, every word whole in the order typed, every word whole, any other text holding every
 * word. */
type Rank = 0 | 1 | 2 | 3 | 4 | 5 | 6;

const LETTER = /[\p{L}\p{N}]/u;
/** Whether `k` has no letter or digit at `i` (a space, «،», «:», the line between an item's texts, either end). */
const edge = (k: string, i: number): boolean => i < 0 || i >= k.length || !LETTER.test(k[i] as string);
const lineEdge = (k: string, i: number): boolean => i < 0 || i >= k.length || k[i] === "\n";

/** Where `w` is a whole word in `k` from `from` on, -1 when it is not. */
function wordAt(k: string, w: string, from = 0): number {
  for (let i = k.indexOf(w, from); i >= 0; i = k.indexOf(w, i + 1)) if (edge(k, i - 1) && edge(k, i + w.length)) return i;
  return -1;
}

/** The ranks of `ws` (the folded words typed), plain searches (regular expressions over 30,087 names cost 36 ms a
 * keystroke for «بن ع»). */
function ranker(ws: readonly string[]): (key: string) => Rank {
  const phrase = ws.join(" ");
  return (k) => {
    let best: Rank | undefined;
    for (let i = k.indexOf(phrase); i >= 0 && best !== 0; i = k.indexOf(phrase, i + 1)) {
      const end = i + phrase.length;
      const r: Rank = !edge(k, i - 1) || !edge(k, end) ? 3 : !lineEdge(k, i - 1) ? 2 : lineEdge(k, end) ? 0 : 1;
      if (best === undefined || r < best) best = r;
    }
    if (best !== undefined) return best;
    let at = 0;
    let ordered = true;
    for (const w of ws) {
      const i = ordered ? wordAt(k, w, at) : -1;
      if (i >= 0) at = i + w.length;
      else if (wordAt(k, w) >= 0) ordered = false;
      else return 6;
    }
    return ordered ? 4 : 5;
  };
}

/** The items whose text holds every word of `needle` (all of them for an empty needle), the closest first: what was
 * typed as it was typed, as a phrase, before the items that only hold its words apart («زياد بن سليم ،
 * ويقال : ابن سليمان» for «سليمان بن زياد»), each rank in the list's order, or the likeliest first in a list that knows
 * it (`Filterable.order`). `keepOrder` keeps the list's order instead, for a list whose order is its meaning (a
 * narrator's sayings, drawn in runs under each critic). */
export function filterBy<T>(list: Filterable<T>, needle: string, opts: { keepOrder?: boolean; whole?: boolean } = {}): readonly T[] {
  const ws = words(needle);
  if (ws.length === 0) return list.items;
  const { items, keys } = list;
  const order = opts.keepOrder ? undefined : list.order;
  // one letter has nothing to rank by (a name of that letter alone?), and would cost 9 ms a keystroke over the names
  const rank = opts.keepOrder || (ws.length === 1 && (ws[0] as string).length === 1) ? () => 0 : ranker(ws);
  // a bucket a rank, each in the list's order
  const buckets: T[][] = [[], [], [], [], [], [], []];
  for (let at = 0; at < items.length; at++) {
    const i = order?.[at] ?? at;
    const k = keys[i] ?? "";
    if (!ws.every((w) => k.includes(w))) continue;
    const r = rank(k);
    if (!opts.whole || r <= 2) (buckets[r] as T[]).push(items[i] as T);
  }
  return buckets.flat();
}

const ARTICLE = /^(?:[وف]?[بك]?ال|[وف]?لل)(?=.{2})/;
/** A word as an index may have it instead of as it stands in a text: `forms` of the core's filter.rs, to the letter.
 *  `true`: only as a whole word. */
export function forms(typed: string): [form: string, whole: boolean][] {
  const bare = typed.trim().replace(/[\u064B-\u065F\u0670\u0640]/g, "");
  if (/\s/.test(bare)) return [];
  const rest = bare.replace(ARTICLE, "");
  const article = rest === bare ? null : rest;
  const joined = article === null && /^[وفبلك].{3}/.test(bare) ? bare.slice(1) : null;
  const short = [joined, article ?? bare].filter((f) => f !== null && /.{3}ء$/.test(f)).map((f): [string, boolean] => [(f as string).slice(0, -1), true]);
  return [...(article === null ? [] : [[article, article.length < 3] as [string, boolean]]), ...(joined === null ? [] : [[joined, true] as [string, boolean]]), ...short];
}

/** `filterBy`, and when nothing holds what is typed, what holds it as an index may have it («الجعظري»: «جعظري»), `as`
 *  the word it was found by. */
export function filterNear<T>(list: Filterable<T>, needle: string): { items: readonly T[]; as: string | null } {
  const items = filterBy(list, needle);
  if (items.length > 0 || list.items.length === 0) return { items, as: null };
  for (const [as, whole] of forms(needle)) {
    const near = filterBy(list, as, { whole });
    if (near.length > 0) return { items: near, as };
  }
  return { items, as: null };
}
