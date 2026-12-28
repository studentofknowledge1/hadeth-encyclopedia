// The phrases searched last in بحث نصي, each with its options, offered again on an empty form. Kept in the webview's storage,
// as the texts read lately are (prefs.ts `recent`): a convenience, not data.
import { reactive } from "vue";
import type { Schemas } from "./api";
import type { NarratorCriterion, TopicCriterion } from "./multiSearch";
import { scopeId, type ScopeId } from "./scopes";
import type { Exclusion } from "./searchState";

/** A search kept: its phrase with its options, the other phrases it asked, the topics and narrators it was narrowed to
 *  and the words left out of it (none kept when it had none), and where it searched: a book alone, or the scope, null
 *  for all the books. The searches kept by an older version may lack any of these: nothing was kept of them. */
export interface PastSearch {
  text: string;
  mode: Schemas["SearchMode"];
  combine: Schemas["SearchCombine"];
  misspell: boolean;
  also?: string[];
  topics?: TopicCriterion[];
  narrators?: NarratorCriterion[];
  excluded?: Exclusion[];
  book?: { id: number; title: string };
  scope?: ScopeId | null;
}

const KEY = "talib.searches";
const MAX = 8;

export const pastSearches = reactive<{ items: PastSearch[] }>({ items: [] });

const isTopic = (t: unknown): t is TopicCriterion =>
  typeof t === "object" && t !== null && typeof (t as TopicCriterion).id === "number" && typeof (t as TopicCriterion).title === "string";
const isNarrator = (n: unknown): n is NarratorCriterion =>
  typeof n === "object" && n !== null && typeof (n as NarratorCriterion).id === "number" && typeof (n as NarratorCriterion).name === "string";
const isExclusion = (e: unknown): e is Exclusion =>
  typeof e === "object" && e !== null && typeof (e as Exclusion).text === "string" && typeof (e as Exclusion).any === "boolean";
const isText = (t: unknown): t is string => typeof t === "string";
const listOf = <T,>(v: unknown, is: (x: unknown) => x is T): boolean => v === undefined || (Array.isArray(v) && v.every(is));

/** A search as stored, if it can be read. */
function readable(x: unknown): x is PastSearch {
  if (typeof x !== "object" || x === null) return false;
  const p = x as PastSearch;
  return typeof p.text === "string" && typeof p.mode === "string" && typeof p.combine === "string" &&
    listOf(p.also, isText) && listOf(p.topics, isTopic) && listOf(p.narrators, isNarrator) && listOf(p.excluded, isExclusion) &&
    // a book is kept as a topic is, by its number and its title
    (p.book === undefined || isTopic(p.book)) && (p.scope === undefined || p.scope === null || scopeId(p.scope) !== null);
}

/** Reads what is kept (at the start; again as a backup is restored). */
export function loadSearches(): void {
  try {
    const v: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    pastSearches.items = Array.isArray(v) ? v.filter(readable).map((p) => ({ ...p, misspell: p.misspell === true })) : [];
  } catch {
    pastSearches.items = [];
  }
}
loadSearches();

const alsoKey = (p: PastSearch): string => [...(p.also ?? [])].sort().join("\n");
const topicKey = (p: PastSearch): string => (p.topics ?? []).map((t) => `${t.id}${t.only ? "!" : ""}`).sort().join(",");
const narratorKey = (p: PastSearch): string => (p.narrators ?? []).map((n) => n.id).sort((a, b) => a - b).join(",");
const excludedKey = (p: PastSearch): string => (p.excluded ?? []).map((e) => `${e.any ? "~" : ""}${e.text}`).sort().join("\n");
const same = (a: PastSearch, b: PastSearch): boolean =>
  a.text === b.text && a.mode === b.mode && a.combine === b.combine && a.misspell === b.misspell &&
  a.book?.id === b.book?.id && (a.scope ?? null) === (b.scope ?? null) && alsoKey(a) === alsoKey(b) &&
  topicKey(a) === topicKey(b) && narratorKey(a) === narratorKey(b) && excludedKey(a) === excludedKey(b);

function store(): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(pastSearches.items));
  } catch {
    /* the list is a convenience */
  }
}

/** A search made, put first (once): a phrase, or other phrases, topics or narrators without one. `instead`: the same
 *  words asked with another option a moment ago, whose place it takes (four options tried are one search, not four). */
export function keepSearch(s: PastSearch, instead?: PastSearch): void {
  const { also, topics, narrators, excluded, ...rest } = s;
  const item: PastSearch = {
    ...rest,
    text: s.text.trim(),
    ...(also && also.length > 0 ? { also: [...also] } : {}),
    ...(topics && topics.length > 0 ? { topics: topics.map((t) => ({ id: t.id, title: t.title, only: t.only })) } : {}),
    ...(narrators && narrators.length > 0 ? { narrators: narrators.map((n) => ({ id: n.id, name: n.name })) } : {}),
    ...(excluded && excluded.length > 0 ? { excluded: excluded.map((e) => ({ ...e })) } : {}),
  };
  if (item.text === "" && item.also === undefined && item.topics === undefined && item.narrators === undefined) return;
  const others = pastSearches.items.filter((x) => !same(x, item) && (instead === undefined || !same(x, instead)));
  pastSearches.items = [item, ...others].slice(0, MAX);
  store();
}

/** Forgets them (for the tests). */
export function forgetSearches(): void {
  pastSearches.items = [];
  store();
}
