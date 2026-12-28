// What a text was found by: the reader marks its words in the text that a result opens. It belongs to the tab the result
// opened, and goes with it from text to text until the person clears it; a book opened by itself has none.
import type { Searched } from "./marks";
import { activeTab, type Tab } from "./tabs";

const KEY = "viewer.searched";
/** Set at a step whose text is still to be opened at its words. */
const LAND = "viewer.land";

/** Marks what is read in a tab (the one shown) from its step on; null marks nothing. */
export function mark(searched: Searched | null, tab: Tab = activeTab()): void {
  (tab.view[tab.at] ??= {})[KEY] = searched;
}

/** Marks the text just opened for its words, at the step shown, and asks the reader to open at the first of them, once.
 *  A step opened by the same words already keeps the place the person left it at; `again` asks all the same. */
export function openAt(searched: Searched | null, again = false): void {
  const tab = activeTab();
  const step = (tab.view[tab.at] ??= {});
  if (searched !== null && (again || JSON.stringify(step[KEY]) !== JSON.stringify(searched))) step[LAND] = true;
  mark(searched, tab);
}

/** Whether the step a tab shows is still to be opened at its words. */
export const toOpenAt = (tab: Tab): boolean => tab.view[tab.at]?.[LAND] === true;
export function openedAt(tab: Tab): void {
  delete tab.view[tab.at]?.[LAND];
}

/** What the text a tab shows was found by: said at its step, or at one before it in the same reading. */
export function searchedIn(tab: Tab): Searched | null {
  for (let at = tab.at; at >= 0 && /^\/(book|node)\//.test(tab.stack[at] ?? ""); at--) {
    const step = tab.view[at];
    if (step !== undefined && KEY in step) return step[KEY] as Searched | null;
  }
  return null;
}
