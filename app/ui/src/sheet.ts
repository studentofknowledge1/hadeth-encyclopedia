// The hadiths a person gathered in a category, as one sheet to copy or to print (a preacher or a teacher gathers them
// for his people): each as its short copy, the matn from who tells it, its reference, the scholars'
// rulings (copy.ts), and the person's comment under it, in the order of the category's page.
import { get, type Schemas } from "./api";
import { reference, rulingsOf, toldMatn } from "./copy";
import { plainLines } from "./markup";
import { ar } from "./prefs";
import { soundnessOf } from "./soundness";

export interface SheetText {
  /** the matn, or the whole text where none is tagged */
  text: string;
  reference: string;
  rulings: string[];
  comment: string;
}

/** The texts of one request. */
const BATCH = 100;

/** The texts of the comments, a comment a text; one whose text is not in the books is left with its comment. */
export async function sheetOf(comments: readonly Schemas["UserComment"][]): Promise<SheetText[]> {
  const ids = [...new Set(comments.map((c) => c.node_id))];
  const batches = Array.from({ length: Math.ceil(ids.length / BATCH) }, (_, i) => ids.slice(i * BATCH, (i + 1) * BATCH));
  const [texts, said] = await Promise.all([
    Promise.all(batches.map((b) => get("/v1/nodes/texts", { ids: b.join(",") }))),
    Promise.all(ids.map(async (id) => [id, await soundnessOf(id)] as const)),
  ]);
  const by = new Map(texts.flat().map((t) => [t.id, t]));
  const rulings = new Map(said.map(([id, s]) => [id, rulingsOf(s)]));
  return comments.map((c) => {
    const t = by.get(c.node_id);
    return {
      text: toldMatn(t?.content ?? null) ?? plainLines(t?.content ?? ""),
      reference: t === undefined ? "" : reference({ book: t.book_title, number: t.number, part: t.part, page: t.page }),
      rulings: rulings.get(c.node_id) ?? [],
      comment: c.body.trim(),
    };
  });
}

/** The sheet as text: its title, then each numbered, a blank line between two. */
export const sheetText = (title: string, texts: readonly SheetText[]): string =>
  [title, ...texts.map((t, i) => [`${ar(i + 1)}. ${t.text}`, t.reference, ...t.rulings, t.comment === "" ? "" : `التعليق: ${t.comment}`].filter(Boolean).join("\n"))].join("\n\n");
