// What بحث نصي says when the phrase asked is in no text: the plain fact and where it was looked for, never a verdict on
// the saying (it is only absent from these books, in this wording).
import { num } from "./prefs";
import type { SearchPlace } from "./scopes";

/** Where the search looked. */
export interface Searched {
  /** how many books */
  books: number;
  /** the title of the book searched alone, the scope searched: null when it was not one */
  book: string | null;
  scope: Pick<SearchPlace, "id" | "name" | "in"> | null;
  /** it was narrowed to topics, narrators or other phrases (the line of the count names them) */
  narrowed: boolean;
}

/** «لم يرد بهذا اللفظ في كتب الحديث الـ٣٣»: `word` for a search of that one word. It names all the books only when nothing narrowed the search. */
export function absence(s: Searched, word: string | null = null): string {
  const what = word === null ? "لم يرد بهذا اللفظ" : `لم يرد «${word}»`;
  const where =
    s.book !== null ? ` في «${s.book}»`
    : s.scope !== null ? (typeof s.scope.id === "number" ? ` في كتب مجال «${s.scope.name}» (${num(s.books)})` : ` ${s.scope.in}`)
    : s.narrowed ? ""
    : ` في كتب الحديث الـ${num(s.books)}`;
  return `${what}${where}${s.narrowed ? " ضمن الشروط المختارة" : ""}`;
}
