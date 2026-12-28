// The hits of a page of results as their list shows them, in بحث نصي and in the reader's search in its book: each with
// the words of its text around those that matched, marked.
import { get, type Schemas } from "./api";
import { readMarks, type Searched } from "./marks";
import { excerpt, type Part, pastMatn } from "./snippet";

export interface Row {
  hit: Schemas["SearchHit"];
  parts: Part[];
  /** the words found stand after the hadith of the text: what is said of its soundness is not of them */
  past: boolean;
}

export async function rowsOf(hits: Schemas["SearchHit"][], searched: Searched | null): Promise<Row[]> {
  if (hits.length === 0) return [];
  const ids = hits.map((h) => h.node_id);
  const [texts, marksOf] = await Promise.all([get("/v1/nodes/texts", { ids: ids.join(",") }), readMarks(searched, ids)]);
  const by = new Map(texts.map((t) => [t.id, t.content ?? null]));
  return hits.map((hit) => {
    const content = by.get(hit.node_id) ?? null;
    const marks = marksOf(hit.node_id, content);
    return { hit, parts: excerpt(content, marks), past: pastMatn(content, marks) };
  });
}
