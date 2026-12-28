// What a list keeps for the person who reads from it and comes back, one way for every list of
// the app: its filter stays, as typed, when an item is opened and on Back, and emptied it goes back to where the list
// starts; the item opened last is marked by its border (the global class `opened`, style.css) when they come back:
// "this is where you are, this is what you opened before moving to the other tab". Both are kept in the step of the
// tab (tabs.ts tabState), so they survive switching tabs and Back.
import { nextTick, watch, type Ref } from "vue";
import { tabState } from "./tabs";

export interface Opened<T> {
  /** the item opened last from the list, or null */
  last: Ref<T | null>;
  /** notes an item as opened (call it where the item is opened) */
  note: (id: T) => void;
  /** whether this item is the one opened last (give its element the class `opened`) */
  is: (id: T | null | undefined) => boolean;
}

/** The item opened last from a list, kept in the tab's step under `key` (the screen's name first). `carry`: a step
 *  opened from it in the same tab (the list still shown beside the item) keeps the mark. */
export function useOpened<T extends string | number>(key: string, carry = false): Opened<T> {
  const last = tabState<T | null>(key, null, carry);
  return {
    last,
    note: (id) => (last.value = id),
    is: (id) => id !== null && id !== undefined && last.value === id,
  };
}

/** A list's filter, kept in the tab's step under `key`: as it was typed when the person comes back to the list (from
 *  another tab, or by Back). `carry`: an item opened from the list in the same tab (a new step) keeps it too, as the
 *  narrators' list does. Emptied, `restart` runs once the list is drawn again (bring its top into view; the pager goes
 *  back to its first page by itself, `usePager(…, [filter])`). */
export function keptFilter(key: string, opts: { carry?: boolean; restart?: () => void } = {}): Ref<string> {
  const filter = tabState(key, "", opts.carry ?? false);
  const restart = opts.restart;
  if (restart !== undefined) {
    watch(filter, (f, was) => {
      if (f.trim() === "" && (was ?? "").trim() !== "") void nextTick(restart);
    });
  }
  return filter;
}

/** The top of a list brought back: its own scroll to the start, and the list itself into view when the page scrolls. */
export function toTop(list: HTMLElement | null | undefined): void {
  if (!list) return;
  list.scrollTop = 0;
  if (list.getBoundingClientRect().top < 0) list.scrollIntoView({ block: "start" });
}
