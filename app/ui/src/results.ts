// The results of a list followed from inside a hit opened from it: the
// tab of the hit knows the list it came from, and its reader shows «النتيجة ٣ من ١٢٠» with the previous and next
// results, each a step of that tab's history (Back finds the one before), and a way back to the list. The list gives
// what it knows (the results read so far, by their place in it) and, when it is read a page at a time, how to read
// another page.
import { reactive } from "vue";
import { activeTab } from "./tabs";
import type { TierRun } from "./tiers";

export interface ResultTrail {
  /** the results read so far (their nodes), by their place in the list, from 0 */
  ids: Record<number, number>;
  /** how many the list has */
  total: number;
  /** the results a page reads */
  size: number;
  /** the tiers of the nearest search (tiers.ts): a result's place is said in its tier */
  tiers?: readonly TierRun[];
  /** the tab the list is in, to go back to it */
  from: number;
  /** the list's place, shown when its tab was closed */
  place: string;
  /** reads the results of the page from `offset`, in order (a list read a page at a time) */
  more?: (offset: number) => Promise<number[] | undefined>;
  /** the result shown, told to the list (to mark it as the one opened last) */
  seen?: (at: number, node: number) => void;
  /** its tab was closed: puts the list back as it was in the step just made for `place`, in the hit's tab */
  reopen?: () => void;
  /** shows the list when it is in the hit's own tab (the reader's search in its book), in place of `from`'s tab */
  back?: () => void;
}

const trails = reactive(new Map<number, ResultTrail>());

/** A tab follows the results of a list: the one shown (call it as the hit's tab is opened), or the one named. */
export function followResults(trail: ResultTrail, tab = activeTab().id): void {
  trails.set(tab, trail);
}

/** The results a tab follows, if any. */
export const trailOf = (tab: number): ResultTrail | undefined => trails.get(tab);

/** Where a node is among the results read, or -1. */
export function positionOf(trail: ResultTrail, node: number): number {
  for (const [at, id] of Object.entries(trail.ids)) if (id === node) return Number(at);
  return -1;
}

/** The result at a place of the list, its page read when it is not yet; told to the list as seen. */
export async function resultAt(trail: ResultTrail, at: number): Promise<number | undefined> {
  if (at < 0 || at >= trail.total) return undefined;
  if (trail.ids[at] === undefined && trail.more) {
    const offset = Math.floor(at / trail.size) * trail.size;
    const page = await trail.more(offset);
    page?.forEach((id, i) => (trail.ids[offset + i] = id));
  }
  const node = trail.ids[at];
  if (node !== undefined) trail.seen?.(at, node);
  return node;
}
