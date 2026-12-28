// The backup of the user's data («التعليقات والمجالات»): one file with all that user.db holds (GET /v1/user/export) and
// all that the window keeps in the webview's storage, which another computer would not have. Left out: the loopback
// server's setting, as in the export, and the open tabs, which the app does not keep from one start to the next.
import { ref } from "vue";
import { ApiError, get, post, type Schemas } from "./api";
import { loadPrefs } from "./prefs";
import { loadRecent } from "./readingPlace";
import { loadNarrators } from "./recentNarrators";
import { loadSearches } from "./searchHistory";
import { loadOptions } from "./searchState";

export type Backup = Schemas["UserData"];

/** What the window keeps, each by its key in the storage: the settings (theme, font, sizes), the place in each book,
 *  the past searches, the options of the search, the narrators opened last. */
const KEPT = ["talib.prefs", "talib.recent", "talib.searches", "talib.searchOptions", "talib.narrators"] as const;

function windowPart(): Record<string, string> {
  return Object.fromEntries(KEPT.flatMap((k) => {
    const v = localStorage.getItem(k);
    return v === null ? [] : [[k, v]];
  }));
}

/** Puts back what the window kept, and shows it at once; only what this version keeps, each reader checking its own. */
function putWindowPart(part: Record<string, string>): void {
  for (const k of KEPT) {
    const v = part[k];
    if (typeof v === "string") localStorage.setItem(k, v);
    else localStorage.removeItem(k);
  }
  loadPrefs();
  loadRecent();
  loadSearches();
  loadNarrators();
  loadOptions();
}

/** All the user's data as it is now. */
export async function backupNow(): Promise<Backup> {
  return { ...(await get("/v1/user/export")), saved_at: new Date().toISOString().replace(/\.\d+Z$/, "Z"), window: windowPart() };
}

/** «27 ديسمبر 2026», the day of a time in this computer's own zone. */
export const dayOf = (time: string): string =>
  new Intl.DateTimeFormat("ar-EG-u-nu-latn", { day: "numeric", month: "long", year: "numeric" }).format(new Date(time));

/** `talib-backup-2026-12-27.json` */
export function fileName(now = new Date()): string {
  const day = [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
  return `talib-backup-${day}.json`;
}

export const NOT_A_BACKUP = "هذا الملف ليس نسخة احتياطية من هذا البرنامج، أو هو تالف. لم يتغير شيء من بياناتك.";

/** A file's text as a backup; an error that says so when it is none. */
export function readBackup(text: string): Backup {
  let v: unknown = null;
  try {
    v = JSON.parse(text);
  } catch {
    /* no JSON: said below */
  }
  const b = (typeof v === "object" ? v : null) as Partial<Backup> | null;
  if (b === null || ![b.categories, b.comments, b.scopes].every(Array.isArray)) throw new Error(NOT_A_BACKUP);
  const day = typeof b.saved_at === "string" && !Number.isNaN(Date.parse(b.saved_at)) ? b.saved_at : null;
  const part = typeof b.window === "object" && b.window !== null ? b.window : null;
  return { ...(b as Backup), saved_at: day, window: part };
}

/** The last restore, said on the screen until the app closes: where the data of before were kept, and those data for
 *  «تراجع» (none once it was undone). */
export const restored = ref<{ kept: string; before: Backup | null } | null>(null);

/** Replaces all the user's data with a backup, after a copy of the present ones is written in the app's data folder;
 *  on an error nothing is changed. A backup without the window's part (an older one) leaves the window's as it is. */
async function replaceWith(b: Backup): Promise<{ kept: string; before: Backup }> {
  const before = await backupNow();
  const kept = await post("/v1/user/keep", before);
  try {
    await post("/v1/user/restore", b);
  } catch (e) {
    // a record of another shape (400), or records that do not fit together (409)
    if (e instanceof ApiError && (e.code === "bad_request" || e.code === "conflict")) throw new Error(NOT_A_BACKUP);
    throw e;
  }
  if (b.window) putWindowPart(b.window);
  return { kept: kept.path, before };
}

export async function restoreBackup(b: Backup): Promise<void> {
  restored.value = await replaceWith(b);
}

/** Puts back the data of before the last restore. */
export async function undoRestore(): Promise<void> {
  const before = restored.value?.before;
  if (before) restored.value = { kept: (await replaceWith(before)).kept, before: null };
}
