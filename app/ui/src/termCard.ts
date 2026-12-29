// The card of a term of the science of hadith (`TermText.vue`): a pointer resting on it, or the keyboard on it, shows what
// the books of the science say it is, without leaving the text; a click opens its entry in «المصطلحات». One card for the
// whole app (screens/TermCard.vue, in App.vue), as the reference's (refCard.ts). Where several texts define it the person
// chooses one. The definition is the data's own mark in the text (`<شرح_مصطلح ربط=" 54 ">`); the texts are named in terms.ts,
// and those of a term are read once a session.
import { reactive } from "vue";
import { get } from "./api";
import { type Box, boxOf, hoverTimes } from "./cards";
import { inside, plainLines } from "./markup";
import type { Place } from "./refCard";
import { termOf } from "./terms";

/** What one text of a book says a term is, in one place of it or several. */
export interface Definition {
  place: Place;
  texts: string[];
}

export const termCard = reactive({
  /** the term's entry (terms.ts) */
  term: null as number | null,
  name: "",
  definitions: null as Definition[] | null,
  /** the one chosen; the only one is */
  chosen: null as Definition | null,
  failed: false,
  at: { top: 0, bottom: 0, left: 0, right: 0 } as Box,
});

/** The definitions of a term marked in a text. */
export const definitionsIn = (content: string, term: number): string[] =>
  inside(content, "شرح_مصطلح", term).map(plainLines).filter(Boolean);

const known = new Map<number, Promise<Definition[]>>();
const times = hoverTimes(closeTermCard);

async function readAll(term: number): Promise<Definition[]> {
  const nodes = await Promise.all((termOf(term)?.defs ?? []).map((id) => get("/v1/nodes/{id}", { id })));
  const found = nodes.map((n) => ({
    place: { node: n.id, links: [term], book: n.book_title ?? null, part: n.part_num ?? null, page: n.page_num ?? null, number: null },
    texts: definitionsIn(n.content ?? "", term),
  })).filter((d) => d.texts.length > 0);
  if (found.length === 0) throw new Error(`no definition of the term ${term}`);
  return found;
}

function read(term: number): Promise<Definition[]> {
  let p = known.get(term);
  if (p === undefined) {
    p = readAll(term);
    known.set(term, p);
    p.catch(() => known.delete(term));
  }
  return p;
}

/** Which opening of the card is the current one: what is read for an earlier one is dropped. */
let shown = 0;

async function show(term: number, el: Element): Promise<void> {
  termCard.at = boxOf(el);
  if (termCard.term === term) return;
  const ticket = ++shown;
  Object.assign(termCard, { term, name: termOf(term)?.name ?? "", definitions: null, chosen: null, failed: false });
  try {
    const found = await read(term);
    if (ticket !== shown) return;
    termCard.definitions = found;
    termCard.chosen = found.length === 1 ? found[0] : null;
  } catch {
    if (ticket === shown) termCard.failed = true;
  }
}

/** A term is entered (or focused): its card opens after a moment. */
export function enterTerm(term: number, el: Element, now = false): void {
  times.enter(el, () => void show(term, el), () => enterTerm(term, el), { now, open: termCard.term === term });
}

/** The term (or the card) is left; not by the keyboard while the pointer is in the card (a click in it). */
export function leaveTerm(e?: Event): void {
  if ((e?.type === "blur" || e?.type === "focusout") && document.querySelector(".tcard:hover") !== null) return;
  times.leave(e);
}
/** The pointer, or the keyboard, is in the card: it stays. */
export const stayTerm = times.stay;

export function closeTermCard(): void {
  shown++;
  times.stop();
  Object.assign(termCard, { term: null, name: "", definitions: null, chosen: null, failed: false });
}

/** For the tests: every definition read again. */
export function forgetTermCards(): void {
  known.clear();
  closeTermCard();
}
