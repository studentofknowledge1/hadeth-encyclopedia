// What بحث نصي shows (its form, its hits and the page of them), kept in the step of the tab that shows it: each tab
// has its own search, found again when the person comes back to it, and two search tabs open at once never mix. A new
// step starts from the search shown last: its options and scope, and its conditions and hits too when the step asks no
// words of its own (`#/search`). One with words of its own (the box at the top of the app) is a fresh search: the
// topics, the narrators, the other phrases and the words left out of the last one do not narrow it unseen.
import { reactive } from "vue";
import type { Schemas } from "./api";
import { latest, type Tickets } from "./latest";
import type { NarratorCriterion, TopicCriterion } from "./multiSearch";
import { optionsOpen, readOpen, readOptions } from "./searchOptions";
import type { PastSearch } from "./searchHistory";
import type { Row } from "./hitRows";
import type { ScopeId } from "./scopes";
import { STEP_TITLE, type Tab } from "./tabs";

/** Words no hit has: the phrase as typed, or each of its words (`any`). They are matched as the search is. */
export interface Exclusion {
  text: string;
  any: boolean;
}
export const exclusionLabel = (e: Exclusion): string => `دون: ${e.any ? e.text.split(/\s+/).join(" أو ") : e.text}`;

/** A search as asked: what the API is asked (without the page), and the words to mark. */
export interface Ask {
  body: Omit<Schemas["SearchQuery"], "offset" | "limit">;
  words: string[];
  /** the phrase typed, kept among the searches made (searchHistory.ts) */
  typed: string;
  /** the other phrases, topics and narrators it was narrowed to, kept with the phrase */
  also: string[];
  topics: TopicCriterion[];
  narrators: NarratorCriterion[];
  excluded: Exclusion[];
  /** the conditions said in a few words */
  label: string;
  /** the scope searched in, if any (a book searched alone is not one) */
  scope: ScopeId | null;
  /** the book searched alone, if any */
  book: number | null;
  bookTitle: string | null;
}

export interface SearchState {
  text: string;
  mode: Schemas["SearchMode"];
  combine: Schemas["SearchCombine"];
  misspell: boolean;
  /** the scope chosen (scopes.ts), an option as the others: kept until another is chosen */
  scope: ScopeId | null;
  /** a topic picked comes with the topics under it */
  under: boolean;
  /** what the hits have too, and what is being typed in its field */
  also: string[];
  adding: string;
  topics: TopicCriterion[];
  narrators: NarratorCriterion[];
  /** what the hits do not have, and what is being typed in its field */
  excluded: Exclusion[];
  excluding: string;
  /** `#/search/<words>/<book>`: only this book (from the search box of the reader) */
  book: { id: number; title: string } | null;
  rows: Row[];
  total: number | null;
  /** how many hits each tier of the nearest search has (tiers.ts), null for another search */
  tiers: Schemas["SearchTier"][] | null;
  /** how many books were searched */
  books: number;
  /** the words asked that were searched without their vowel signs (marks.ts `asSearched`) */
  unsigned: string[];
  /** the topics the words asked name, or those near them when they are in no text */
  offered: Schemas["TopicOffer"][];
  /** the page of hits shown, from 1 */
  page: number;
  /** the search whose hits are shown, for their other pages */
  ask: Ask | null;
  /** the page of the result read last from a hit's tab (ResultBar.vue), shown when the screen is shown again */
  goto: number | null;
  /** a search under way, or waiting for the index */
  busy: boolean;
  queued: boolean;
  searches: Tickets;
}

const KEY = "search.state";

const empty = () => ({
  rows: [], total: null, tiers: null, books: 0, unsigned: [], offered: [], page: 1, ask: null, goto: null, busy: false, queued: false, searches: latest(),
});

/** The search shown last, in any tab. */
let last: SearchState = reactive({ text: "", ...readOptions(), also: [], adding: "", topics: [], narrators: [], excluded: [], excluding: "", book: null, ...empty() });

/** Reads the options kept again (a backup restored), for the searches made from now on: the search shown last is left as
 *  it was asked. */
export function loadOptions(): void {
  last = reactive({ ...last, ...readOptions() });
  optionsOpen.value = readOpen();
}

/** The search of the step a tab shows, made at its first showing. */
export function searchOfStep(tab: Tab, words: boolean): SearchState {
  const step = (tab.view[tab.at] ??= {});
  if (step[KEY] === undefined) {
    step[KEY] = words ? { ...last, text: "", book: null, also: [], adding: "", topics: [], narrators: [], excluded: [], excluding: "", ...empty() } : { ...last, goto: null, busy: false, searches: latest() };
    if (!words && last.ask !== null) step[STEP_TITLE] = titleOfAsk(last.ask);
  }
  last = step[KEY] as SearchState;
  return last;
}

/** Puts a search in the step a tab shows, when it has none (its own tab was closed). */
export function putSearch(tab: Tab, s: SearchState): void {
  (tab.view[tab.at] ??= {})[KEY] ??= s;
}

/** The place that names a search: its words, its book when it is searched alone, and what it was narrowed to, which
 *  only tells it from the search of the words alone: that one, asked at the top of the app, is another place. */
export function pathOfAsk(a: Ask): string {
  if (a.typed === "") return "/search";
  const narrowed = [
    ...a.topics.map((t) => `t${t.id}${t.only ? "!" : ""}`),
    ...a.narrators.map((n) => `n${n.id}`),
    ...(a.body.extra ?? []).map((c) => `w${c.text}`),
    ...a.excluded.map((e) => `x${e.any ? "~" : ""}${e.text}`),
  ].join(",");
  const parts = [a.typed, ...(a.book !== null ? [String(a.book)] : narrowed !== "" ? ["-"] : []), ...(narrowed !== "" ? [narrowed] : [])];
  return `/search/${parts.map(encodeURIComponent).join("/")}`;
}

/** A search as it is kept among the past ones (searchHistory.ts). */
export const pastOf = (a: Ask): PastSearch => ({
  text: a.typed, mode: a.body.mode, combine: a.body.combine, misspell: a.body.misspell ?? false,
  also: a.also, topics: a.topics, narrators: a.narrators, excluded: a.excluded,
  ...(a.book !== null ? { book: { id: a.book, title: a.bookTitle ?? "" } } : { scope: a.scope }),
});

/** What was asked, as it was answered: its words those that were searched in place of the ones typed (`searched`: «حديث
 *  عن الابتسامة» in no text), for its other pages, its marks and what is said of its hits. */
export const asAnswered = (a: Ask, searched: string | undefined): Ask =>
  searched === undefined ? a : { ...a, body: { ...a.body, text: searched }, words: [searched, ...a.words.slice(1)] };
/** The words searched in place of those typed; null when those typed were. */
export const searchedInstead = (a: Ask | null): string | null => (a !== null && a.typed !== "" && a.body.text !== a.typed ? a.body.text : null);

export const titleOfAsk = (a: Ask): string => `بحث: ${a.label}`;
