// بحث نصي's options and scope, kept from one start to the next, in
// the webview's storage as the phrases searched last are (searchHistory.ts). A scope kept is said beside the hits'
// count, with a click to search all the books again, and an option that is not the usual one by a chip under the box
// (SearchScreen.vue), also when «خيارات» is closed: what is kept and forgotten hides nothing.
import { ref } from "vue";
import type { Schemas } from "./api";
import { scopeId, type ScopeId } from "./scopes";
import { pastSearches } from "./searchHistory";

export interface SearchOptions {
  mode: Schemas["SearchMode"];
  combine: Schemas["SearchCombine"];
  misspell: boolean;
  /** the scope chosen: one of the user's (مجال), the two Sahihs or the six books; null for all the books */
  scope: ScopeId | null;
  /** a topic picked comes with the topics under it */
  under: boolean;
}

/** An option that is not the usual one, as its chip says it. */
export type Unusual = { option: "mode" | "combine" | "misspell"; label: string };

/** The four search functions as the screens offer them (بحث نصي, the reader's search in a book). */
export const SEARCH_MODES = [
  { value: "exact", label: "مطابق", title: "الكلمة كما كُتبت بحروفها وحركاتها" },
  { value: "semiExact", label: "شبه مطابق", title: "الكلمة بحروفها دون الحركات وما يتصل بها" },
  { value: "stem", label: "الجذع", title: "الكلمة وما يشتق من جذعها" },
  { value: "root", label: "الجذر", title: "كل ما يشترك في جذر الكلمة" },
] as const;

/** How the words of a search combine. */
export const SEARCH_COMBINES = [
  { value: "nearest", label: "الأقرب", title: "ما فيه العبارة بلفظها أولًا، ثم ما فيه كل الكلمات، ثم ما فيه بعضها" },
  { value: "any", label: "أي كلمة", title: "ما فيه كلمة واحدة منها على الأقل، بترتيب الكتب" },
  { value: "all", label: "كل الكلمات", title: "ما فيه الكلمات كلها، متفرقة أو متتابعة" },
  { value: "phrase", label: "عبارة", title: "ما فيه الكلمات متتابعة بترتيبها" },
] as const;

const KEY = "talib.searchOptions";
const MODES: readonly string[] = ["exact", "semiExact", "stem", "root"];
const COMBINES: readonly string[] = ["nearest", "any", "all", "phrase"];

export const DEFAULT_OPTIONS: SearchOptions = { mode: "exact", combine: "nearest", misspell: true, scope: null, under: true };

/** The version of the record written: one without it was kept before «الأقرب» was the default. */
const VERSION = 2;

/** A record of the options before, with their defaults untouched (exact, any word, no tolerance): nobody chose them. */
const oldDefaults = (k: Record<string, unknown>): boolean =>
  k.v === undefined && k.mode === "exact" && k.combine === "any" && k.misspell !== true;

/** The record kept, empty when there is none or it is damaged. */
function record(): Record<string, unknown> {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return v !== null && typeof v === "object" ? (v as Record<string, unknown>) : {};
  } catch {
    return {};
  }
}

/** The options that are not the usual ones, in the order the screen has them. */
export function unusual(o: Pick<SearchOptions, "mode" | "combine" | "misspell">): Unusual[] {
  const d = DEFAULT_OPTIONS;
  const label = (of: readonly { value: string; label: string }[], value: string): string => of.find((x) => x.value === value)?.label ?? value;
  return [
    ...(o.mode === d.mode ? [] : [{ option: "mode" as const, label: `المطابقة: ${label(SEARCH_MODES, o.mode)}` }]),
    ...(o.combine === d.combine ? [] : [{ option: "combine" as const, label: `الكلمات: ${label(SEARCH_COMBINES, o.combine)}` }]),
    ...(o.misspell === d.misspell ? [] : [{ option: "misspell" as const, label: "دون تجاوز الأخطاء الإملائية" }]),
  ];
}

/** Whether «خيارات» stands open at the start: as it was left; of a person who has not met it yet, open when they used
 *  what is in it (an option kept that is not the usual one, a search kept with a topic, a narrator or words left out). */
export function readOpen(): boolean {
  const kept = record().open;
  if (typeof kept === "boolean") return kept;
  const o = readOptions();
  return unusual(o).length > 0 || !o.under || pastSearches.items.some((p) => p.topics ?? p.narrators ?? p.excluded);
}
/** «خيارات» of بحث نصي open or closed, in every tab. */
export const optionsOpen = ref(readOpen());

/** The options kept, each the default when it is missing or unknown. */
export function readOptions(): SearchOptions {
  let kept = record();
  const d = DEFAULT_OPTIONS;
  if (oldDefaults(kept)) kept = { ...kept, combine: d.combine, misspell: d.misspell };
  return {
    mode: MODES.includes(kept.mode as string) ? (kept.mode as SearchOptions["mode"]) : d.mode,
    combine: COMBINES.includes(kept.combine as string) ? (kept.combine as SearchOptions["combine"]) : d.combine,
    misspell: typeof kept.misspell === "boolean" ? kept.misspell : d.misspell,
    scope: scopeId(kept.scope),
    under: typeof kept.under === "boolean" ? kept.under : d.under,
  };
}

export function keepOptions(o: SearchOptions): void {
  try {
    localStorage.setItem(KEY, JSON.stringify({ ...o, open: optionsOpen.value, v: VERSION }));
  } catch {
    /* the options are a convenience */
  }
}
