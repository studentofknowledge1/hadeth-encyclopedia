// Narrator names by id, for every screen that shows narrators it knows only by their numbers (chains, sayings,
// relations, classes, the narrators of books). Each id is asked once in a session; the ids not yet known go in
// `/v1/narrators/names` calls of up to BATCH ids, sent side by side.
import { get, type Schemas } from "./api";
import { filterable, type Filterable } from "./arabic";

const BATCH = 1000;
const known = new Map<number, string>();
const asked = new Map<number, Promise<void>>();

/** The short name (or the full one) of each narrator; an id with no narrator gets "". Rejects when a call fails. */
export async function narratorNames(ids: Iterable<number>): Promise<Map<number, string>> {
  const wanted = [...new Set(ids)];
  const missing = wanted.filter((id) => !known.has(id) && !asked.has(id));
  for (let i = 0; i < missing.length; i += BATCH) {
    const batch = missing.slice(i, i + BATCH);
    const done = get("/v1/narrators/names", { ids: batch.join(",") }).then(
      (rows) => {
        for (const { id, name } of rows) known.set(id, name ?? "");
        for (const id of batch) {
          if (!known.has(id)) known.set(id, "");
          asked.delete(id);
        }
      },
      (e: unknown) => {
        for (const id of batch) asked.delete(id);
        throw e;
      },
    );
    for (const id of batch) asked.set(id, done);
  }
  await Promise.all(new Set(wanted.flatMap((id) => (asked.has(id) ? [asked.get(id)] : []))));
  return new Map(wanted.map((id) => [id, known.get(id) ?? ""]));
}

/** Forgets the names (for the tests). */
export function forgetNames(): void {
  known.clear();
  asked.clear();
}

/** A narrator of the whole list, as قائمة الرواة lists them. */
export interface NarratorEntry {
  id: number;
  /** the name he is known by («الشعبي»), his lineage when the record has no other */
  name: string;
  /** his lineage («عامر بن شراحيل ، وقيل : …»), "" when it is the name above */
  lineage: string;
}

function entry(n: Schemas["ListedNarrator"]): NarratorEntry & { called: string[]; weight: number } {
  const lineage = (n.name ?? "").trim();
  const name = (n.short_name ?? "").trim() || lineage;
  return { id: n.id, name, lineage: lineage === name ? "" : lineage, called: n.called, weight: n.hadiths_count };
}

let all: Promise<Filterable<NarratorEntry>> | null = null;

/** Every narrator (30,087), read once a session (a failed read is tried again at the next call), found by the name he is
 *  known by, his lineage, his kunya, laqab and nisbas and the forms the chains name him by («ابن شهاب» finds الزهري): the
 *  lineage alone does not hold «الشعبي» or «الأعمش». Of those found equally close, the one of
 *  the most hadiths first. */
export function narratorList(): Promise<Filterable<NarratorEntry>> {
  all ??= get("/v1/narrators").then(
    (v) => {
      const list = filterable(v.map(entry), (n) => [n.name, n.lineage, ...n.called], (n) => n.weight);
      // what else he is called is in the keys: not kept twice
      return { ...list, items: list.items.map(({ id, name, lineage }) => ({ id, name, lineage })) };
    },
    (e: unknown) => {
      all = null;
      throw e;
    },
  );
  return all;
}

/** Forgets the list read (for the tests). */
export function forgetNarratorList(): void {
  all = null;
}
