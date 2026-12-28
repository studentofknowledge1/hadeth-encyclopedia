// The takhreej of a hadith whole (`GET /v1/hadith/{id}/takhreej`): it and every narration of it in the books, with what
// cites each. Read once a session for each hadith, for the tree of the texts (TakhreejScreen.vue) and for «انسخ › التخريج»
// (CopyMenu.vue), which has it before the click.
import { get, type Schemas } from "./api";

export type Narration = Schemas["Narration"];

const known = new Map<number, Promise<Narration[]>>();

export function takhreejOf(id: number): Promise<Narration[]> {
  let p = known.get(id);
  if (p === undefined) {
    p = get("/v1/hadith/{id}/takhreej", { id });
    known.set(id, p);
    p.catch(() => known.delete(id));
  }
  return p;
}

/** For the tests: every takhreej read again. */
export function forgetTakhreej(): void {
  known.clear();
}
