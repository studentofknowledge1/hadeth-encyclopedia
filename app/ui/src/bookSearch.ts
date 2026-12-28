// The reader's search in its book: the words typed in «ابحث في هذا
// الكتاب» are searched in the book open, and its hits shown beside the text, in the reader's own tab (BookSearch.vue),
// where بحث نصي used to open in another. The search is the tab's: it stays while the person moves in the book, and
// the tab's screen built anew (the tab shown again) shows it again.
import { reactive } from "vue";
import type { Schemas } from "./api";
import { asSearched, type Searched } from "./marks";
import { DEFAULT_OPTIONS, readOptions, type SearchOptions, type Unusual } from "./searchOptions";

export interface BookSearch {
  /** the book searched */
  book: number;
  /** the words, as typed */
  text: string;
  /** how they were matched, in all the pages of hits: another choice in بحث نصي meanwhile changes nothing here */
  mode: Schemas["SearchMode"];
  combine: Schemas["SearchCombine"];
  misspell: boolean;
  /** the mode chosen: the search's, or the next one's when the box was empty as it was chosen */
  chosen: Schemas["SearchMode"];
  /** the options of بحث نصي taken away here, as they were kept there: not followed in this tab until another is chosen there */
  dropped: Partial<Pick<SearchOptions, "combine" | "misspell">>;
  /** the hits are shown (Escape hides them; the result bar's «النتائج» shows them again) */
  open: boolean;
  /** the page of hits shown, from 1 */
  page: number;
  /** the words, when they are in no text of the book with their vowel signs and were searched without them (marks.ts) */
  unsigned: string[];
  /** the words searched in place of `text` («حديث عن الابتسامة»), when they were */
  searched?: string;
  /** counts the searches asked, so that the same words asked again search again */
  asked: number;
}

const searches = reactive(new Map<number, BookSearch>());

/** The search of a tab, if any. */
export const bookSearchOf = (tab: number): BookSearch | undefined => searches.get(tab);

/** Searches `text` in a book, in a tab: in the mode the tab's search had, else in بحث نصي's (searchOptions.ts); the other
 *  options are بحث نصي's, but for those taken away in the tab. */
export function searchBook(tab: number, book: number, text: string): void {
  const before = searches.get(tab);
  const o = readOptions();
  const mode = before?.chosen ?? o.mode;
  const dropped = before?.dropped ?? {};
  const combine = dropped.combine === o.combine ? DEFAULT_OPTIONS.combine : o.combine;
  const misspell = dropped.misspell === o.misspell ? DEFAULT_OPTIONS.misspell : o.misspell;
  searches.set(tab, { book, text, mode, combine, misspell, chosen: mode, dropped, open: true, page: 1, unsigned: [], asked: (before?.asked ?? 0) + 1 });
}

/** The mode chosen beside the hits: the words in the box (`typed`, searched already or not) are searched in it at once,
 *  as an option of بحث نصي does; with an empty box it is only set. */
export function chooseMode(tab: number, mode: Schemas["SearchMode"], typed: string): void {
  const s = searches.get(tab);
  if (s === undefined || s.chosen === mode) return;
  s.chosen = mode;
  if (typed.trim() !== "") searchBook(tab, s.book, typed.trim());
}

/** An option of the search that is not the usual one, the usual one again, as by its chip's cross in بحث نصي: searched at
 *  once, the words in the box or, when it is empty, those the hits are of. */
export function dropOption(tab: number, { option }: Unusual, typed: string): void {
  const s = searches.get(tab);
  if (s === undefined) return;
  if (option === "mode") s.chosen = DEFAULT_OPTIONS.mode;
  else s.dropped = { ...s.dropped, [option]: readOptions()[option] };
  searchBook(tab, s.book, typed.trim() || s.text);
}

/** The request of a page of hits (بحث نصي's way of matching the words, in the mode of the search). */
export function requestOf(s: BookSearch, offset: number, limit: number): Schemas["SearchQuery"] {
  return { mode: s.mode, combine: s.combine, misspell: s.misspell, text: s.searched ?? s.text, book_ids: [s.book], offset, limit };
}

/** What the search marks in the texts of the book. */
export const markedBy = (s: BookSearch): Searched => ({
  label: s.searched ?? s.text,
  words: asSearched({ mode: s.mode, combine: s.combine, misspell: s.misspell, text: s.searched ?? s.text, book_ids: [s.book] }, s.unsigned),
});
