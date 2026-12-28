// The tags of the books' markup whose link (`ربط`) opens a reference work, in one place for the reader (PieceText),
// the services panel and the indexes screen. Which index a tag's links belong to is data: `index_kind.tag`, read once
// with `index-kinds` (the people, verses and poetry of the indexes). Which lexicon explains a word has no column in
// content.db, so the two lexicon tags are written here, once.
import { shallowRef } from "vue";
import { get, type Schemas } from "./api";

/** A read of service texts. */
export type Read = () => Promise<Schemas["ServiceText"][]>;

/** The tags whose link is an item of a lexicon (1 غريب الحديث, 3 البلدان). */
const LEXICONS: Record<string, number> = { غريب: 1, علم_مكان: 3 };
/** The tag of a lexicon's words in the texts. */
export const lexiconTag = (lexicon: number): string => Object.keys(LEXICONS).find((t) => LEXICONS[t] === lexicon) ?? "";
/** A verse of the Quran; a reading (قراءة) links to the verse it is read in. */
export const AYAH = "آية";
export const READING = "قراءة";
export const GHARIB = "غريب";
export const PLACE = "علم_مكان";

/** What explains a linked word: the lexicon's entries, or the tafsir of a verse; undefined for other tags. */
export function explanation(tag: string, id: number): Read | undefined {
  const lexicon = LEXICONS[tag];
  if (lexicon !== undefined) return () => get("/v1/lexicons/{lexicon}/items/{item}/texts", { lexicon, item: id });
  if (tag === AYAH) return () => get("/v1/ayahs/{ayah}/tafsir", { ayah: id });
  return undefined;
}

/** What معجم الغريب says of a word met in a text, marked there or not: the entries of the word itself, or of it without
 *  what is joined to it (the API's `word`); null when it has none. */
export async function meaning(word: string): Promise<Read | null> {
  const found = await get("/v1/trees/{tree}/search", { tree: "lexicon-1", q: word, word: true, limit: 10 });
  const links = [...new Set(found.hits.flatMap((h) => (h.item.link_id !== null && h.item.link_id > 0 ? [h.item.link_id] : [])))];
  if (links.length === 0) return null;
  return async () => {
    const texts = (await Promise.all(links.map((l) => explanation(GHARIB, l)?.() ?? []))).flat();
    return texts.filter((t, i) => texts.findIndex((x) => x.id === t.id) === i);
  };
}

/** The roles a passage plays in the books of «الربط بالمخالف», the element the markup wraps its matn in (the API's
 *  `ServiceText.roles`): the hadith discussed and one that seems to say otherwise, the abrogating and the abrogated.
 *  `main` is the first of each pair, drawn in the accent, the other in the warning colour. */
export const PASSAGE_ROLES: Record<string, { label: string; main: boolean }> = {
  أصل: { label: "الأصل", main: true },
  مخالف: { label: "المخالف", main: false },
  ناسخ: { label: "الناسخ", main: true },
  منسوخ: { label: "المنسوخ", main: false },
};

/** The kinds of a hadith and their names, in the order they are shown: what the markup's `<حديث>` says of
 *  itself, by attribute and value. Its other values (رواية_أخرى, قاعدة, متداخل) have no name. */
const HADITH_KINDS: [attribute: string, value: string, name: string][] = [
  ["نوع", "قدسي", "حديث قدسي"],
  ["نوع", "مرفوع", "حديث مرفوع للنبي صلى الله عليه وسلم"],
  ["تخصيص", "تقريرية", "سنة تقريرية"],
  ["تخصيص", "فعلية", "سنة فعلية"],
  ["تخصيص", "قولية", "سنة قولية"],
  ["تخصيص", "وصفية", "سنة وصفية"],
  ["نوع", "مرفوع_حكما", "حديث له حكم الرفع"],
  ["نوع", "مقطوع", "حديث مقطوع"],
  ["نوع", "موقوف", "حديث موقوف"],
];
/** The kinds a hadith's text gives it, each once; none when it gives none. */
export function hadithKinds(content: string | null): string[] {
  const tags = content?.match(/<حديث(?=[\s/>])[^>]*>/g) ?? [];
  return HADITH_KINDS.filter(([attribute, value]) => tags.some((t) => t.includes(` ${attribute}="${value}"`))).map(([, , name]) => name);
}

/** The readings (قراءات) of a verse. */
export const readings = (ayah: number): Read => () => get("/v1/ayahs/{ayah}/readings", { ayah });

export interface IndexKind {
  id: number;
  title: string;
  parent: number;
  /** The markup tag of the index's items ("" for a heading of kinds). */
  tag: string;
}

let asked: Promise<IndexKind[]> | undefined;
/** The kinds of index by their tag, once they are read (empty before). */
export const indexOfTag = shallowRef(new Map<string, IndexKind>());

/** The kinds of the indexes (read once; asked again after a failure). */
export function indexKinds(): Promise<IndexKind[]> {
  asked ??= get("/v1/index-kinds").then(
    (rows) => {
      const kinds = rows.map((k) => ({ id: k.id, title: k.title ?? "", parent: k.parent_id ?? 0, tag: k.tag ?? "" }));
      indexOfTag.value = new Map(kinds.filter((k) => k.tag !== "").map((k) => [k.tag, k]));
      return kinds;
    },
    (e: unknown) => {
      asked = undefined;
      throw e;
    },
  );
  return asked;
}

/** The tags of the index of notable people (الأعلام): the kinds under a heading of kinds that is not the root. */
export function peopleTags(kinds: IndexKind[]): string[] {
  const headings = new Set(kinds.filter((k) => k.tag === "" && k.parent !== 0).map((k) => k.id));
  return kinds.filter((k) => k.tag !== "" && headings.has(k.parent)).map((k) => k.tag);
}

/** Forgets the kinds (for the tests). */
export function forgetIndexKinds(): void {
  asked = undefined;
  indexOfTag.value = new Map();
}
