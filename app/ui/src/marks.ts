// The words to mark in a text shown for a search, or for an entry of an index: the same in the list, in the large card
// and in the reader. What a search matched is said by the server, by places in the text as stored (POST
// /v1/search/marks): the harakat, the roots and the spellings it went by are its own, and no word is guessed here from
// its letters. A text listed for a link of its markup (a narrator's name, a rare word) is marked where the link is.
import { post, type Schemas } from "./api";
import type { Ask } from "./searchState";

/** A word marked: its place in the stored text and which of the words asked it is. */
export type Mark = Schemas["WordMark"];

type Words = Omit<Schemas["MarksQuery"], "nodes">;

/** What the texts were found by. */
export type Searched = {
  /** in the person's words, said above a text marked */
  label: string;
} & ({ words: Words } | { link: { tag: string; id: number } });

/** The words as they were searched: those in no text with their vowel signs (`unsigned`, the answer's of POST /v1/search)
 *  without them, as talib_core's `without_signs` takes them off. */
export function asSearched(words: Words, unsigned: readonly string[] = []): Words {
  const plain = (text: string): string => (unsigned.includes(text) ? text.replace(/[\u064B-\u0653\u0670\u06D6-\u06ED]/g, "") : text);
  return { ...words, text: plain(words.text), ...(words.extra ? { extra: words.extra.map((c) => ({ ...c, text: plain(c.text) })) } : {}) };
}

/** That words were searched without their vowel signs; empty when none were. `asked`: the only words asked, which need
 *  no name. */
export const unsignedLine = (unsigned: readonly string[], asked: string): string =>
  unsigned.length === 0 ? ""
  : `لم يرد ${unsigned.length === 1 && unsigned[0] === asked ? "" : `${unsigned.map((u) => `«${u}»`).join(" و")} `}بهذه الحركات، فهذا البحث دونها.`;

/** That the words were searched without what opens them («حديث عن الابتسامة»), the answer's `searched`. */
export const shorterLine = (typed: string, searched: string): string => `لم يرد «${typed}» بهذا اللفظ، فهذا البحث عن «${searched}».`;

/** What a search of بحث نصي marks; null when it asked no words. */
export function searchedBy(ask: Ask | null, unsigned: readonly string[] = []): Searched | null {
  if (ask === null || ask.words.length === 0) return null;
  const { mode, combine, misspell, text, book_ids, extra } = ask.body;
  return { label: ask.words.join(" "), words: asSearched({ mode, combine, misspell, text, book_ids, extra }, unsigned) };
}

/** The marks read, by search: the texts of a list are asked again by the card and by the reader. */
const known = new Map<string, Map<number, Mark[]>>();
const SEARCHES_KEPT = 8;

function readOf(words: Words): Map<number, Mark[]> {
  const key = JSON.stringify(words);
  const read = known.get(key) ?? new Map<number, Mark[]>();
  known.delete(key);
  known.set(key, read);
  for (const old of known.keys()) {
    if (known.size <= SEARCHES_KEPT) break;
    known.delete(old);
  }
  return read;
}

/** The marks of a text, by its number and its content. */
export type MarksOf = (id: number, content: string | null) => Mark[];

const NONE: MarksOf = () => [];

/** Reads the marks of some texts. They are only marks: when they cannot be read the texts are shown without them. */
export async function readMarks(searched: Searched | null, ids: number[]): Promise<MarksOf> {
  if (searched === null) return NONE;
  if ("link" in searched) return (_, content) => linkMarks(content ?? "", searched.link.tag, searched.link.id);
  const read = readOf(searched.words);
  const missing = ids.filter((id) => !read.has(id));
  if (missing.length > 0) {
    try {
      for (const n of await post("/v1/search/marks", { ...searched.words, nodes: missing })) read.set(n.node_id, n.marks);
    } catch {
      return (id) => read.get(id) ?? [];
    }
  }
  return (id) => read.get(id) ?? [];
}

/** The words inside the elements of a tag that carry a link (`<غريب ربط="15819">`), by their places. */
export function linkMarks(content: string, tag: string, id: number): Mark[] {
  const marks: Mark[] = [];
  let depth = 0;
  for (const m of content.matchAll(/<(\/?)([^\s/>]+)([^>]*)>|&[^;\s<]{1,9};|[\p{L}\p{M}\p{N}ـ]+/gu)) {
    const [whole, close, name, rest = ""] = m;
    if (name === undefined) {
      if (depth > 0 && !whole.startsWith("&")) marks.push({ start: m.index, end: m.index + whole.length, word: 0 });
    } else if (name === tag && !rest.endsWith("/")) {
      if (close !== "") depth = Math.max(0, depth - 1);
      else if (depth > 0 || linked(rest, id)) depth++;
    }
  }
  return marks;
}

function linked(attributes: string, id: number): boolean {
  const links = /(?:^|\s)ربط="([^"]*)"/.exec(attributes)?.[1] ?? "";
  return links.split(/\s+/).includes(String(id));
}

/** For the tests: every mark read again. */
export function forgetMarks(): void {
  known.clear();
}

// A mark is carried through the markup by two characters no text of the books has: they stand around its word while the
// tags are taken off or parsed, and are taken off as the word is drawn.
const FIRST = 0xe100;
const END = "\uE001";
const MARKED = /([\uE100-\uE8FF])([^\uE001]*)\uE001/g;

/** The text with its marks' characters put in; the parts of what is made of it are told by [`splitMarks`]. */
export function putMarks(content: string, marks: readonly Mark[]): string {
  let out = "";
  let at = 0;
  for (const m of marks) {
    out += content.slice(at, m.start) + String.fromCharCode(FIRST + Math.min(m.word, 0x7ff)) + content.slice(m.start, m.end) + END;
    at = m.end;
  }
  return out + content.slice(at);
}

/** A part of a text; `word` is the word asked it is, when it is marked. */
export interface Split {
  text: string;
  word?: number;
}

/** The parts of a text that [`putMarks`] marked, none empty. */
export function splitMarks(text: string): Split[] {
  const out: Split[] = [];
  let at = 0;
  for (const m of text.matchAll(MARKED)) {
    if (m.index > at) out.push({ text: text.slice(at, m.index) });
    out.push({ text: m[2] ?? "", word: (m[1] ?? "").charCodeAt(0) - FIRST });
    at = m.index + m[0].length;
  }
  if (at < text.length) out.push({ text: text.slice(at) });
  return out;
}

/** The text without the marks' characters. */
export const withoutMarks = (text: string): string => text.replace(/[\uE001\uE100-\uE8FF]/g, "");
