// What our books say of a hadith's soundness (`GET /v1/hadith/soundness`), for the one quiet line under a text and
// under a search's hit (screens/SoundnessLine.vue). The lines of a page ask for themselves once they are drawn, and go
// in one request: the text and the results never wait for them. Each hadith is read once a session (the most used
// again: the books do not change), and a request that fails leaves no line: it is an addition, not an answer owed.
import { ref } from "vue";
import { get, type Schemas } from "./api";
import { ar } from "./prefs";

export type Soundness = Schemas["Soundness"];

/** The most ids of one request (the route's). */
const BATCH = 100;
const known = new Map<number, Promise<Soundness | null>>();
let waiting: { id: number; done: (s: Soundness | null) => void }[] = [];

async function send(): Promise<void> {
  const all = waiting;
  waiting = [];
  for (let i = 0; i < all.length; i += BATCH) {
    const batch = all.slice(i, i + BATCH);
    try {
      const rows = await get("/v1/hadith/soundness", { ids: batch.map((w) => w.id).join(",") });
      const by = new Map(rows.map((r) => [r.id, r]));
      for (const w of batch) w.done(by.get(w.id) ?? null);
    } catch {
      for (const w of batch) {
        known.delete(w.id);
        w.done(null);
      }
    }
  }
}

/** What our books say of a hadith; null for a text that is none (a heading), or when it could not be read. */
export function soundnessOf(id: number): Promise<Soundness | null> {
  let p = known.get(id);
  if (p === undefined) {
    p = new Promise((done) => {
      // the lines drawn together are asked together
      if (waiting.length === 0) setTimeout(() => void send(), 0);
      waiting.push({ id, done });
    });
    known.set(id, p);
  }
  return p;
}

/** Forgets what was read (for the tests). */
export function forgetSoundness(): void {
  known.clear();
  waiting = [];
}

/** The hadith whose sayings («الحكم على الحديث») are asked from its line in the results: the reader opens at them, once. */
export const sayingsOf = ref<number | null>(null);

/** «قول آخر», «٣ أقوال أخرى», «١٢ قولا آخر»: how many more sayings there are. */
export function moreSayings(n: number): string {
  if (n === 1) return "قول آخر";
  if (n === 2) return "قولان آخران";
  return n % 100 >= 3 && n % 100 <= 10 ? `${ar(n)} أقوال أخرى` : `${ar(n)} قولا آخر`;
}

/** «في بعضها نقد»: that there is criticism among sayings only counted, when no ruling against is shown beside them; «كلها
 *  نقد» when every one is (`all`). Of two that are not told so, «منهما», which holds whether it is in one or in both.
 *  Beside an origin in one of the two صحيح (`ofRoute`) it is said to be of this route, «نقد لهذه الرواية»: the hadith is
 *  sound there, and the criticism is of this chain. */
export function criticismIn(n: number, ofRoute = false, all = false): string {
  const what = ofRoute ? "نقد لهذه الرواية" : "نقد";
  if (n === 1) return `فيه ${what}`;
  if (all) return `${n === 2 ? "كلاهما" : "كلها"} ${what}`;
  return n === 2 ? `منهما ${what}` : `في بعضها ${what}`;
}

/** «فيه قول للعلماء»: the sayings on a text of which none is a ruling to show; named when one scholar said them. */
export function onlySayings(n: number, by: string | null): string {
  const what = n === 1 ? "قول" : n === 2 ? "قولان" : n % 100 >= 3 && n % 100 <= 10 ? `${ar(n)} أقوال` : `${ar(n)} قولا`;
  return by === null ? `فيه ${what} للعلماء` : `فيه ${what}: ${by}`;
}
