// Two matns side by side (متفق in مقارنة المصنفات): which of their words the other has not, by the letters alone (no
// harakat, one form of alef, ya and ta marbuta), in their order (the longest run of words both have); and a long matn
// cut to the part where the two meet.
import { bare } from "./snippet";

export interface Word {
  text: string;
  /** its letters; "" for a mark that stands alone («،») */
  key: string;
}

export const wordsOf = (text: string): Word[] =>
  text.split(/\s+/).filter((w) => w !== "").map((w) => ({ text: w, key: bare(w).replace(/[^\p{L}\p{N}]/gu, "") }));

export interface Compared {
  /** for each word of the first text, and of the second, where the other has it; -1 where it has not, and for a mark
   *  that stands alone */
  a: number[];
  b: number[];
  /** how much of the two is the same words, from 0 to 1 */
  share: number;
}

/** Past this many pairs of words (two texts of 2,000 words) the two are not compared: it would be felt. */
const MOST = 4_000_000;

export function compare(first: readonly Word[], second: readonly Word[]): Compared {
  const at = (ws: readonly Word[]): number[] => ws.flatMap((w, i) => (w.key === "" ? [] : [i]));
  const [ia, ib] = [at(first), at(second)];
  const a = first.map(() => -1);
  const b = second.map(() => -1);
  const same = (i: number, j: number): boolean => first[ia[i] as number]?.key === second[ib[j] as number]?.key;
  const both = (i: number, j: number): void => {
    a[ia[i] as number] = ib[j] as number;
    b[ib[j] as number] = ia[i] as number;
  };
  const n = ia.length;
  const m = ib.length;
  if (n === 0 || m === 0 || n * m > MOST) return { a, b, share: 0 };
  // the longest run of common words from each place to the two ends
  const wide = m + 1;
  const runs = new Uint16Array((n + 1) * wide);
  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      runs[i * wide + j] = same(i, j)
        ? (runs[(i + 1) * wide + j + 1] as number) + 1
        : Math.max(runs[(i + 1) * wide + j] as number, runs[i * wide + j + 1] as number);
    }
  }
  for (let i = 0, j = 0; i < n && j < m;) {
    if (same(i, j)) both(i++, j++);
    else if ((runs[(i + 1) * wide + j] as number) >= (runs[i * wide + j + 1] as number)) i++;
    else j++;
  }
  return { a, b, share: (2 * (runs[0] as number)) / (n + m) };
}

/** A part of a text: its words from `from` on, up to `to`. */
export interface Part {
  from: number;
  to: number;
}

/** The words of a matn longer than this are cut, to a part of `CUT`: a list of twenty stays one to read down. */
export const LONG = 100;
const CUT = 80;

/** The part of a text drawn: all of it, or of a long one the part with the most words that `hit` says the other has. */
export function partOf(words: readonly Word[], hit: (i: number) => boolean): Part {
  if (words.length <= LONG) return { from: 0, to: words.length };
  let from = 0;
  let sum = 0;
  for (let i = 0; i < CUT; i++) sum += Number(hit(i));
  let best = sum;
  for (let i = 1; i + CUT <= words.length; i++) {
    sum += Number(hit(i + CUT - 1)) - Number(hit(i - 1));
    if (sum > best) [best, from] = [sum, i];
  }
  return { from, to: from + CUT };
}

export interface Run {
  text: string;
  /** the other text has not these words */
  differs: boolean;
}

/** A part of a text as it is drawn, the runs of words the other has not (`other`, from `Compared`) apart; none apart
 *  without it. «…» where the text is cut. */
export function runsOf(words: readonly Word[], other: readonly number[] | null, part: Part = { from: 0, to: words.length }): Run[] {
  const runs: Run[] = [];
  const add = (text: string, differs: boolean): void => {
    const last = runs[runs.length - 1];
    if (last === undefined) runs.push({ text, differs });
    // the space between two runs is no part of what is marked
    else if (last.differs === differs) last.text += ` ${text}`;
    else {
      if (differs) last.text += " ";
      runs.push({ text: differs ? text : ` ${text}`, differs });
    }
  };
  const differs = (i: number): boolean => other !== null && words[i]?.key !== "" && other[i] === -1;
  if (part.from > 0) add("…", false);
  for (let i = part.from; i < part.to; i++) {
    const w = words[i] as Word;
    // a mark that stands alone is marked only between two words that are
    add(w.text, w.key === "" ? i + 1 < part.to && runs[runs.length - 1]?.differs === true && differs(i + 1) : differs(i));
  }
  if (part.to < words.length) add("…", false);
  return runs;
}

/** Under this share of common words, marking what differs would mark nearly all: nothing is marked. */
export const ALIKE = 0.25;

/** A comparison's note as it reads: its spaces single, none before the full stop («بمثله  مختصرا .»). */
export const noteText = (note: string | null): string => (note ?? "").replace(/\s+/g, " ").replace(/ \./g, ".").trim();
