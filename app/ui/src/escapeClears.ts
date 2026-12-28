// Escape empties a list's filter box, as the pickers of بحث نصي do
// (FindPicker.vue): a card or a popover open takes the first Escape (each closes itself on it), the next one empties
// the box, and the list goes back to its start as a box emptied by hand does (listState.ts keptFilter).
import type { Directive } from "vue";
import { refCard } from "./refCard";
import { card } from "./narratorCard";

/** A card, a word's explanation or another popover is open. */
export function somethingOpen(): boolean {
  if (refCard.place !== null || card.id !== null) return true;
  try {
    return document.querySelector(":popover-open") !== null;
  } catch {
    // a page without popovers (the tests' document) has none open
    return false;
  }
}

function onKey(e: KeyboardEvent): void {
  const box = e.currentTarget as HTMLInputElement;
  if (e.key !== "Escape" || box.value === "") return;
  // the box's own clearing (a search box's) waits too
  e.preventDefault();
  if (somethingOpen()) return;
  box.value = "";
  box.dispatchEvent(new Event("input", { bubbles: true }));
  e.stopPropagation();
}

/** `v-escape-clears` on a list's filter box. */
export const vEscapeClears: Directive<HTMLInputElement> = {
  mounted: (el) => el.addEventListener("keydown", onKey),
  beforeUnmount: (el) => el.removeEventListener("keydown", onKey),
};
