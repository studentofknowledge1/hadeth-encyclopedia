// Where the person stands in each book («تابع القراءة», BooksScreen.vue), kept from one start to the next with the line.
// The place of a book moves only in the reader opened from the books screen (its card, «تابع القراءة»): by going on
// there (the next, the previous, the contents, a number) or by scrolling. A text opened from anywhere else (a search's
// result, a reference, a service) never moves it; going on from such a text is kept beside it, as the book's second
// place (`also`), or as its place when it has none. Which of the two a tab's step moves is kept in the step (`READS`).
import { reactive } from "vue";
import { startReading } from "./contents";
import { get, orNull } from "./api";
import { ar } from "./prefs";
import { go, open, show } from "./router";
import { pathOf, setStateOf, tabs, type Tab } from "./tabs";

/** A text, and the line at the top of the view when it was left: the letters before it (readingLine.ts). */
export interface Place {
  id: number;
  number: string;
  title: string;
  line?: number;
  /** Its volume (none in a book without volumes) and its page (none when the edition gives the text none). An item kept by
   *  an older version, and a heading, have neither key until `learnPages`. */
  part?: number | null;
  page?: number | null;
}
/** The place in a book, by its title and its id (an item kept by an older version has no id, no line, no second place). */
export interface Recent extends Place {
  book: string;
  bookId?: number;
  also?: Place;
}
export interface Book {
  id: number;
  title: string;
}
export type Slot = "place" | "also";
/** What a step of a tab moves: a place of a book. */
export interface Reads {
  book: number;
  slot: Slot;
}
/** The keys of a step's choices (tabs.ts `view`): what it moves, and the line it stands at. */
export const READS = "viewer.reads";
export const LINE = "viewer.line";

const KEY = "talib.recent";
export const recent = reactive<{ items: Recent[] }>({ items: [] });

/** Reads what is kept (at the start; again as a backup is restored). */
export function loadRecent(): void {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    recent.items = Array.isArray(kept) ? (kept as Recent[]).filter((r) => typeof r?.id === "number" && typeof r.book === "string") : [];
  } catch {
    recent.items = [];
  }
}
loadRecent();

/** The volume and the page of a text as a place keeps them: in a book of one volume the page alone tells the place. */
export function pageIn(n: { part_num: number | null; page_num: number | null; last_part: number | null }): Pick<Place, "part" | "page"> {
  const page = n.page_num || null;
  return { part: page !== null && (n.last_part ?? 0) > 1 ? n.part_num : null, page };
}

type Paged = Parameters<typeof pageIn>[0] & { id: number; paragraph_id: number | null };
/** The first text under a heading, which has no page of its own in the data: its page is the heading's. */
const pagedAt = (n: Paged): number | null => (!n.page_num && n.paragraph_id !== n.id ? n.paragraph_id : null);

/** The volume and the page of a text as it is kept: neither yet for a heading, `learnPages` reads them. */
export const pageKept = (n: Paged): Pick<Place, "part" | "page"> => (pagedAt(n) === null ? pageIn(n) : {});

/** «جزء ٥، صفحة ١٠٦», «صفحة ٣٠» in a book without volumes; a text without a page by its hadith's number, or "". */
export function placeName(p: Place): string {
  if (p.page) return p.part ? `جزء ${ar(p.part)}، صفحة ${ar(p.page)}` : `صفحة ${ar(p.page)}`;
  return p.number ? `حديث ${ar(p.number)}` : "";
}

/** The text itself, for the pointer on its place: «حديث ٣٤٠١ · حدثنا …». */
export const textName = (p: Place): string => [p.number && `حديث ${ar(p.number)}`, p.title].filter(Boolean).join(" · ");

/** Reads the volume and the page of the places kept without them (by an older version, or of a heading): they are kept
 *  with them from then on. */
export async function learnPages(): Promise<void> {
  const old = recent.items.flatMap((r) => [r, r.also]).filter((p) => p !== undefined && p.page === undefined) as Place[];
  if (old.length === 0) return;
  await Promise.all(
    old.map(async (p) => {
      try {
        const read = (id: number) => orNull(get("/v1/nodes/{id}", { id }));
        let n = await read(p.id);
        const under = n === null ? null : pagedAt(n);
        if (under !== null) n = (await read(under)) ?? n;
        Object.assign(p, n === null ? { part: null, page: null } : pageIn(n));
      } catch {
        /* the place is told by its number or its words until the next time */
      }
    }),
  );
  store();
}

const of = (book: Book) => (r: Recent): boolean => (r.bookId === undefined ? r.book === book.title : r.bookId === book.id);

export const placeIn = (book: Book): Recent | undefined => recent.items.find(of(book));

/** Puts a book first in the list, with what is kept of it. */
function put(book: Book, item: Recent): void {
  const isIt = of(book);
  recent.items = [item, ...recent.items.filter((r) => !isIt(r))];
  store();
}

function store(): void {
  try {
    localStorage.setItem(KEY, JSON.stringify(recent.items));
  } catch {
    /* the list is a convenience */
  }
}

/** Moves a place of a book to a text and its line. A second place that reaches the first is that one. */
export function keepPlace(book: Book, slot: Slot, at: Place): void {
  const now = placeIn(book);
  const head = { book: book.title, bookId: book.id };
  if (now === undefined || slot === "place") {
    put(book, { ...at, ...head, also: now?.also?.id === at.id ? undefined : now?.also });
  } else {
    put(book, { ...now, ...head, also: now.id === at.id ? undefined : at });
  }
}

const readsOf = (view: Record<string, unknown> | undefined): Reads | null => (view?.[READS] as Reads | null | undefined) ?? null;

/** The second place of a book becomes its place, and the place the second: the tabs go on moving the one they are at. */
export function takeUp(book: Book): void {
  const now = placeIn(book);
  if (now?.also === undefined) return;
  const { id, number, title, line, part, page, also } = now;
  put(book, { ...also, book: book.title, bookId: book.id, also: { id, number, title, line, part, page } });
  for (const view of tabs.list.flatMap((t) => t.view)) {
    const r = readsOf(view);
    if (r?.book === book.id) view[READS] = { book: book.id, slot: r.slot === "place" ? "also" : "place" } satisfies Reads;
  }
}

const moves = (book: Book) => (view: Record<string, unknown> | undefined): boolean => {
  const r = readsOf(view);
  return r?.book === book.id && r.slot === "place";
};
const inReader = (t: Tab): boolean => /^\/(node|book)\//.test(pathOf(t));

/** Opens a book to be read: the tab it is read in already, else at its place, else at its first text. A tab of it that
 *  shows another text now (a hit of the search in the book) steps back to the place. */
export function openBook(book: Book): void {
  const place = placeIn(book);
  const tab = tabs.list.filter((t) => inReader(t) && t.view.some(moves(book))).sort((a, b) => b.used - a.used)[0];
  if (tab !== undefined && moves(book)(tab.view[tab.at])) return show(tab.id);
  const path = place === undefined ? `/book/${book.id}` : `/node/${place.id}`;
  if (tab === undefined) open(path);
  else {
    show(tab.id);
    go(path);
  }
  startReading(tabs.active);
  setStateOf(tabs.active, READS, { book: book.id, slot: "place" } satisfies Reads);
  setStateOf(tabs.active, LINE, place?.line ?? 0);
}
