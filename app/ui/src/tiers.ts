// The tiers of the nearest search («الأقرب»): the texts with the phrase, then those with all its words, then those with
// some of them, in one list (POST /v1/search's `tiers`). Each begins under a heading with its count, in بحث نصي and in
// the reader's search in its book.
import type { Schemas } from "./api";
import { wordCount } from "./snippet";

type Tier = Schemas["SearchTier"];

export interface TierRun extends Tier {
  /** the place of its first hit in the whole list, from 0 */
  start: number;
}

export const TIER_LABELS: Record<Schemas["SearchTierName"], string> = {
  phrase: "بهذا اللفظ",
  all: "فيها كل الكلمات",
  some: "فيها بعض الكلمات",
};

/** Whether a phrase has more than one word: the search of one word has nothing to tell apart. */
export const severalWords = (text: string): boolean => wordCount(text) > 1;

/** The tiers with hits, in the order of the list; none for another search, or for one word. */
export function tierRuns(tiers: readonly Schemas["SearchTier"][] | null | undefined, text: string): TierRun[] {
  if (!tiers || !severalWords(text)) return [];
  let start = 0;
  return tiers
    .map((t) => {
      const run = { ...t, start };
      start += t.count;
      return run;
    })
    .filter((t) => t.count > 0);
}

/** The heading above the hit at a place of the list: where its tier begins, and at the top of a page (`first`). */
export const headingAt = (runs: readonly TierRun[], at: number, first: boolean): TierRun | undefined =>
  runs.find((t) => t.start === at || (first && at > t.start && at < t.start + t.count));

/** A result's place in its tier (from 0), how many the tier has and its name; none when the list has no tiers. */
export function placeInTiers(runs: readonly TierRun[] | undefined, at: number): { at: number; of: number; label: string } | undefined {
  const t = runs?.find((r) => at >= r.start && at < r.start + r.count);
  return t && { at: at - t.start, of: t.count, label: TIER_LABELS[t.tier] };
}
