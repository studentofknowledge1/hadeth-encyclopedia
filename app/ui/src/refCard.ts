// The reference's card: a pointer resting on a reference (a book, part and page: where a saying or a judgment is said),
// or the keyboard on it, shows the passage in its book, marked, without leaving the tab; a click opens the book there in
// a new tab. One card for the whole app (screens/ReferenceCard.vue, in App.vue), as the narrator's card
// (narratorCard.ts); a reference (screens/ReferenceLink.vue) only says when it is entered and left. Each node is read
// once a session.
import { reactive } from "vue";
import { get } from "./api";
import { ar } from "./prefs";
import { type Mark, readMarks, type Searched } from "./marks";
import { CLOSE_AFTER, OPEN_AFTER } from "./narratorCard";
import { onceItMoves, onceMoved } from "./still";

/** A reference: the text node, the `ربط` of the passages to mark in it, the book, its part and page, and the hadith's
 *  printed number when the node is a hadith. */
export interface Place {
  node: number;
  links: readonly number[];
  book: string | null;
  part: number | null;
  page: number | null;
  number: string | null;
  /** a whole text read in place (a search's hit): the card wide and tall, its words easy to read */
  large?: boolean;
  /** what found the text, its words marked in it as the reader marks them (a search's hit) */
  searched?: Searched | null;
}

/** A reference as a reader cites it: «تهذيب التهذيب ١/١٠١», «مسند البزار ١٤/٦١ برقم ٧٥١٢». */
export function placeText(p: Omit<Place, "node" | "links">): string {
  const at = [p.part, p.page].filter((x): x is number => x !== null && x !== undefined).map((x) => ar(String(x))).join("/");
  return [p.book ?? "", at, p.number ? `برقم ${ar(p.number)}` : ""].filter(Boolean).join(" ");
}

/** The place a reference opens: its node, with the passages to mark. */
export const placePath = (p: Pick<Place, "node" | "links">): string =>
  `/node/${p.node}${p.links.length > 0 ? "/" + p.links.join(",") : ""}`;

export const refCard = reactive({
  place: null as Place | null,
  /** the node's text, once read, and the book it is of */
  content: null as string | null,
  textOf: null as number | null,
  /** the words to mark in it */
  marks: [] as Mark[],
  busy: false,
  failed: false,
  /** where the reference is, in the window's coordinates */
  at: { top: 0, bottom: 0, left: 0, right: 0 },
});

const known = new Map<number, Promise<{ content: string | null; book: number | null }>>();
let opening: ReturnType<typeof setTimeout> | undefined;
let closing: ReturnType<typeof setTimeout> | undefined;

function read(node: number): Promise<{ content: string | null; book: number | null }> {
  let p = known.get(node);
  if (p === undefined) {
    p = get("/v1/nodes/{id}", { id: node }).then((n) => ({ content: n.content ?? null, book: n.book_id ?? null }));
    known.set(node, p);
    p.catch(() => known.delete(node));
  }
  return p;
}

const same = (a: Place | null, b: Place): boolean => a !== null && placePath(a) === placePath(b);

/** Which opening of the card is the current one: a node read for an earlier one is dropped. */
let shown = 0;

async function show(place: Place, el: Element): Promise<void> {
  const r = el.getBoundingClientRect();
  refCard.at = { top: r.top, bottom: r.bottom, left: r.left, right: r.right };
  if (same(refCard.place, place)) return;
  const ticket = ++shown;
  refCard.place = place;
  refCard.content = null;
  refCard.marks = [];
  refCard.failed = false;
  refCard.busy = true;
  try {
    const [{ content, book }, marksOf] = await Promise.all([read(place.node), readMarks(place.searched ?? null, [place.node])]);
    if (ticket === shown) {
      refCard.marks = marksOf(place.node, content);
      refCard.textOf = book;
      refCard.content = content;
    }
  } catch {
    if (ticket === shown) refCard.failed = true;
  }
  if (ticket === shown) refCard.busy = false;
}

/** A reference is entered (or focused): its card opens after a moment. A reference inside the card itself (in a
 *  word's explanation opened from its passage), or in the card of a narrator named in it, opens none: the card would
 *  replace the text it is read from. One that came under a pointer at rest, by the scroll or by a list that changed, has
 *  its card once the pointer moves on it. */
export function enterRef(place: Place, el: Element, now = false): void {
  if (el.closest(".rcard") !== null) return;
  if (el.closest(".ncard") !== null && refCard.place !== null && !same(refCard.place, place)) return;
  const later = (): boolean => onceItMoves(() => el.matches(":hover") && enterRef(place, el), el);
  if (!now && later()) return;
  clearTimeout(closing);
  clearTimeout(opening);
  if (now || same(refCard.place, place)) void show(place, el);
  else opening = setTimeout(() => later() || void show(place, el), OPEN_AFTER);
}

/** The reference (or the card) is left: the card closes unless the pointer comes over it (or back) in time; when
 *  a panel's folding took it from under the pointer, once the pointer moves. */
export function leaveRef(e?: Event): void {
  if (e?.type !== "blur" && onceMoved(leaveRef)) return;
  clearTimeout(opening);
  clearTimeout(closing);
  closing = setTimeout(closeRefCard, CLOSE_AFTER);
}

/** The handlers a link to a text carries to have its card (for `v-bind`). */
export function refHandlers(place: Place): Record<string, (e: Event) => void> {
  return {
    onMouseenter: (e) => enterRef(place, e.currentTarget as Element),
    onMouseleave: leaveRef,
    onFocus: (e) => enterRef(place, e.currentTarget as Element, true),
    onBlur: leaveRef,
  };
}

/** The pointer is over the card: it stays. */
export function stayRef(): void {
  clearTimeout(closing);
}

export function closeRefCard(): void {
  shown++;
  clearTimeout(opening);
  clearTimeout(closing);
  refCard.place = null;
  refCard.textOf = null;
  refCard.content = null;
  refCard.marks = [];
  refCard.busy = false;
  refCard.failed = false;
}

/** For the tests: every node read again. */
export function forgetRefCards(): void {
  known.clear();
  closeRefCard();
}
