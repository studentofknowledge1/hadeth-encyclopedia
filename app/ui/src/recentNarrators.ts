// The narrators opened last on قائمة الرواة, offered again above its list while its filter is empty, as «تابع القراءة»
// offers the texts read lately on the books' screen. Kept in the webview's
// storage as those are (prefs.ts `recent`, searchHistory.ts): a convenience, not data.
import { reactive } from "vue";

export interface RecentNarrator {
  id: number;
  /** his short name as the screen heads him */
  name: string;
  /** his year of death, when known */
  died?: string;
}

const KEY = "talib.narrators";
const MAX = 8;

export const recentNarrators = reactive<{ items: RecentNarrator[] }>({ items: [] });

/** What was stored, what can be read of it (an entry of another shape is dropped). */
function read(): RecentNarrator[] {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    if (!Array.isArray(v)) return [];
    return v.filter((x): x is RecentNarrator =>
      typeof x === "object" && x !== null && typeof (x as RecentNarrator).id === "number" && typeof (x as RecentNarrator).name === "string");
  } catch {
    return [];
  }
}

/** Reads what is kept (at the start; again as a backup is restored). */
export function loadNarrators(): void {
  recentNarrators.items = read();
}
loadNarrators();

function store(): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(recentNarrators.items));
  } catch {
    /* the list is a convenience */
  }
}

/** A narrator opened, put first (once). */
export function keepNarrator(n: RecentNarrator): void {
  const item: RecentNarrator = { ...n, name: n.name.trim() };
  if (item.name === "") return;
  recentNarrators.items = [item, ...recentNarrators.items.filter((x) => x.id !== item.id)].slice(0, MAX);
  store();
}

/** Forgets them (for the tests). */
export function forgetNarrators(): void {
  recentNarrators.items = [];
  store();
}
