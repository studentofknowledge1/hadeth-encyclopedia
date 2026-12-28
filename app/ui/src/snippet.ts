// A short extract of a text around the words that were searched, for the list of search results.
import { plainText } from "./markup";
import { type Mark, putMarks, type Split, splitMarks } from "./marks";

/** Letters only, the way a search sees them: no harakat or tatweel, one form of alef, ya and ta marbuta. */
export function bare(s: string): string {
  return s
    .replace(/[ً-ٰٟـ]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ى/g, "ي")
    .replace(/ة/g, "ه");
}

/** How many words a text typed has. */
export const wordCount = (text: string): number => text.split(/\s+/).filter((w) => /\p{L}/u.test(bare(w))).length;

export interface Part {
  text: string;
  hit: boolean;
}

/** The words of a text, each in its parts: a mark covers the word, not the comma after it. */
function wordsOf(marked: string): Split[][] {
  const text = plainText(marked).replace(/\s+/g, " ").trim();
  return text === "" ? [] : text.split(" ").map(splitMarks);
}

/** What each word searched weighs in choosing the place shown, its letters: «النظافة» tells more than «من». */
function weights(words: Split[][]): Map<number, number> {
  const by = new Map<number, number>();
  for (const p of words.flat()) if (p.word !== undefined) by.set(p.word, Math.max(by.get(p.word) ?? 0, bare(p.text).length));
  return by;
}

/** Where the words searched stand: at the word `at`, with this weight, together within so many words (`wide`). */
interface Place {
  at: number;
  weight: number;
  wide: number;
}
const NOWHERE: Place = { at: 0, weight: 0, wide: 0 };

/** The first hit that has the most of the words searched, by their weight, within `span` words of it; of several with
 *  as many, the one where they stand closest together. */
function densest(words: Split[][], span: number, weight: Map<number, number>): Place {
  const hits = words.flatMap((w, i) => w.flatMap((p) => (p.word === undefined ? [] : [{ i, k: p.word }])));
  let best = NOWHERE;
  for (const [n, { i }] of hits.entries()) {
    const found = new Set<number>();
    let wide = 0;
    for (let m = n; m < hits.length && (hits[m]?.i ?? 0) < i + span; m++) {
      const { i: at, k } = hits[m]!;
      if (found.has(k)) continue;
      found.add(k);
      wide = at - i;
    }
    const sum = [...found].reduce((all, k) => all + (weight.get(k) ?? 0), 0);
    if (sum > best.weight || (sum === best.weight && wide < best.wide)) best = { at: i, weight: sum, wide };
  }
  return best;
}

/** The words an extract shows after the place it is of. */
const AFTER = 18;

/** The words of a text and the place in them with the most of the words searched (`marks`): those of the hadith (matn)
 *  when it has as many of them there as any other place; else the whole text's, as they may be in the chain, or in a
 *  chapter title, or after the hadith (`past`). */
function placeOf(content: string, marks: readonly Mark[], span: number): { words: Split[][]; best: Place; past: boolean } {
  const marked = putMarks(content, marks);
  const matn = /<متن(?=[\s>])[^>]*>([\s\S]*)<\/متن>/.exec(marked);
  const inMatn = matn === null ? null : wordsOf(matn[1] ?? "");
  if (marks.length === 0) return { words: inMatn ?? wordsOf(marked), best: NOWHERE, past: false };
  const whole = wordsOf(marked);
  const weight = weights(whole);
  const place = densest(whole, span, weight);
  if (matn === null || inMatn === null) return { words: whole, best: place, past: false };
  const best = densest(inMatn, span, weight);
  if (place.weight <= best.weight) return { words: inMatn, best, past: false };
  return { words: whole, best: place, past: place.at >= wordsOf(marked.slice(0, matn.index + matn[0].length)).length };
}

/** Whether the words searched stand together after the hadith of a text, in what its author says there: often of another
 *  hadith, of which what is said of this one's soundness says nothing («اطلبوا العلم ولو بالصين» in مسند البزار 81). */
export const pastMatn = (content: string | null, marks: readonly Mark[]): boolean =>
  content !== null && marks.length > 0 && placeOf(content, marks, AFTER).past;

/** Which of the marks of a text, in their order, begins the place where most of the words searched stand together. */
export function markToOpenAt(content: string, marks: readonly Mark[]): number {
  const words = wordsOf(putMarks(content, marks));
  const { at } = densest(words, AFTER, weights(words));
  return words.slice(0, at).flat().filter((p) => p.word !== undefined).length;
}

/** About `before + after` words of the text around the place with the most of the words searched (`marks`, [`placeOf`]), as
 *  parts to show. */
export function excerpt(content: string | null, marks: readonly Mark[], before = 7, after = AFTER): Part[] {
  if (content === null || content === "") return [];
  const { words, best } = placeOf(content, marks, after);
  const from = Math.max(0, best.at - before);
  const to = Math.min(words.length, best.at + after);
  const parts: Part[] = [];
  const add = (text: string, hit: boolean): void => {
    const last = parts[parts.length - 1];
    if (last !== undefined && !hit && !last.hit) last.text += text;
    else parts.push({ text, hit });
  };
  if (from > 0) add("… ", false);
  for (let i = from; i < to; i++) {
    for (const p of words[i] ?? []) add(p.text, p.word !== undefined);
    if (i < to - 1) add(" ", false);
  }
  if (to < words.length) add(" …", false);
  return parts;
}
