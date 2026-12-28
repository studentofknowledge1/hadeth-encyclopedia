// The narrator's card (بطاقة الراوي): a pointer resting on a narrator's name, or the keyboard on it, shows who he is and
// Ibn Hajar's grade, without leaving the text. One card for the whole app (screens/NarratorCard.vue, in App.vue), and one
// ear for all its names (`watchNames`): every link to a narrator (`#/narrator/12`) has the card by being that link, so a
// new list needs nothing for it; a name that is no such link (a scholar picked in a list, a choice under a field) says
// whose it is by `data-card-of`. `data-no-card` on or around a name: none (where, and why: e2e names-cards-ui). In a
// list whose rows open beside it (`data-card-beside`) the card stands beside the row, not over the next ones. Each
// narrator is read once a session.
import { reactive } from "vue";
import { get, orNull, type Schemas } from "./api";
import { onceMoved } from "./still";

type Narrator = Schemas["Narrator"];

/** How long the pointer rests on a name before its card opens, and how long the card waits for the pointer to come
 * over it before it closes (ms). */
export const OPEN_AFTER = 350;
export const CLOSE_AFTER = 200;

export const card = reactive({
  id: null as number | null,
  narrator: null as Narrator | null,
  failed: false,
  /** where the name is, in the window's coordinates */
  at: { top: 0, bottom: 0, left: 0, right: 0 },
  /** beside the name, not under it */
  beside: false,
  /** the book whose text he is named in (`data-text-of`): in صحيح البخاري and صحيح مسلم a weak one has more said of him */
  textOf: null as number | null,
});

const known = new Map<number, Promise<Narrator | null>>();
let opening: ReturnType<typeof setTimeout> | undefined;
let closing: ReturnType<typeof setTimeout> | undefined;

function read(id: number): Promise<Narrator | null> {
  let p = known.get(id);
  if (p === undefined) {
    p = orNull(get("/v1/narrators/{id}", { id }));
    known.set(id, p);
    p.catch(() => known.delete(id));
  }
  return p;
}

async function open(id: number, el: Element): Promise<void> {
  const r = el.getBoundingClientRect();
  card.at = { top: r.top, bottom: r.bottom, left: r.left, right: r.right };
  card.beside = el.closest("[data-card-beside]") !== null;
  card.textOf = Number(el.closest("[data-text-of]")?.getAttribute("data-text-of")) || null;
  if (card.id !== id) {
    card.id = id;
    card.narrator = null;
    card.failed = false;
  }
  try {
    const n = await read(id);
    if (card.id !== id) return;
    // a few scholars the data names have no record of their own (ثعلب النحوي): nothing to show
    if (n === null) closeCard();
    else card.narrator = n;
  } catch {
    if (card.id === id) card.failed = true;
  }
}

/** A narrator's name is entered (or focused): his card opens after a moment. */
export function enterName(id: number, el: Element, now = false): void {
  if (!now && onceMoved(() => el.matches(":hover") && enterName(id, el))) return;
  clearTimeout(closing);
  clearTimeout(opening);
  if (now || card.id === id) void open(id, el);
  else opening = setTimeout(() => void open(id, el), OPEN_AFTER);
}

/** The name (or the card) is left: the card closes unless the pointer comes over it (or back) in time. A name that a
 *  panel's folding took from under the pointer is left once the pointer moves; one left by the keyboard is left now. */
export function leave(e?: Event): void {
  if (e?.type !== "blur" && e?.type !== "focusout" && onceMoved(leave)) return;
  clearTimeout(opening);
  clearTimeout(closing);
  closing = setTimeout(closeCard, CLOSE_AFTER);
}

/** The pointer is over the card: it stays. */
export function stay(): void {
  clearTimeout(closing);
}

export function closeCard(): void {
  clearTimeout(opening);
  clearTimeout(closing);
  card.id = null;
  card.narrator = null;
  card.failed = false;
}

/** What has the card: a link to a narrator, or a name that says whose it is. */
export const NAMES = 'a[href^="#/narrator/"], [data-card-of]';

/** The name an element is in, and whose it is: none in the card itself, nor where a card is not wanted. */
export function nameAt(target: EventTarget | null): { el: Element; id: number } | null {
  const el = target instanceof Element ? target.closest(NAMES) : null;
  if (el === null || el.closest("[data-no-card], .ncard") !== null) return null;
  const id = Number(el.getAttribute("data-card-of") ?? /^#\/narrator\/(\d+)$/.exec(el.getAttribute("href") ?? "")?.[1]);
  return Number.isInteger(id) && id > 0 ? { el, id } : null;
}

/** Follows the pointer and the keyboard over the names of the whole window; the answer stops it. */
export function watchNames(root: Document = document): () => void {
  /** The name under the pointer. */
  let over: Element | null = null;
  /** The name clicked: what it opens is looked at now, and the pointer still on it asks for no card. */
  let clicked: Element | null = null;
  /** The last thing used was the mouse: a name it gives the keyboard to is clicked, not visited. */
  let byMouse = false;
  /** Where the pointer is, and where it was as a key was struck: a list that changes under a pointer at rest, as its
   *  filter is typed or as the narrator opened is added over it, opens no card until the pointer itself moves. */
  let pointer: [number, number] | null = null;
  let typedAt: [number, number] | null = null;
  const isAt = (e: MouseEvent, at: [number, number] | null): boolean => at !== null && e.clientX === at[0] && e.clientY === at[1];
  /** A name came under the pointer at rest: it is entered by the pointer's next move. */
  let came = false;

  const seenAt = (e: MouseEvent): void => {
    pointer = [e.clientX, e.clientY];
  };
  const entered = (e: MouseEvent): void => {
    if (isAt(e, typedAt)) return;
    typedAt = null;
    const name = nameAt(e.target);
    if ((name?.el ?? null) === over) return;
    if (over !== null) leave();
    came = name !== null && isAt(e, pointer);
    if (came) {
      over = null;
      return;
    }
    over = name?.el ?? null;
    if (over !== clicked) clicked = null;
    if (name !== null && clicked === null) enterName(name.id, name.el);
    // onto the card: it stays (its own mouseenter came for the first part of it entered, or comes now)
    else if (e.target instanceof Element && e.target.closest(".ncard") !== null) stay();
  };
  const out = (e: MouseEvent): void => {
    if (e.relatedTarget !== null || over === null) return;
    over = clicked = null;
    leave();
  };
  const pressed = (e: MouseEvent): void => {
    seenAt(e);
    byMouse = true;
    const name = nameAt(e.target);
    if (name === null) return;
    clicked = name.el;
    closeCard();
  };
  const moved = (e: MouseEvent): void => {
    if (typedAt !== null || came) entered(e);
    seenAt(e);
  };
  const typed = (e: Event): void => {
    byMouse = false;
    typedAt = pointer;
    if (!(e.target instanceof HTMLInputElement) || over === null) return;
    over = null;
    closeCard();
  };
  const focused = (e: Event): void => {
    const name = nameAt(e.target);
    if (name !== null && name.el === e.target && !byMouse) enterName(name.id, name.el, true);
  };
  const blurred = (e: Event): void => {
    if (nameAt(e.target)?.el === e.target && !byMouse) leave(e);
  };
  const heard: [string, EventListener][] = [
    ["mouseover", ((e: MouseEvent) => (entered(e), seenAt(e))) as EventListener],
    ["mousemove", moved as EventListener],
    ["mouseout", out as EventListener],
    ["mousedown", pressed as EventListener],
    ["keydown", typed],
    ["focusin", focused],
    ["focusout", blurred],
  ];
  for (const [type, f] of heard) root.addEventListener(type, f, { capture: true, passive: true });
  return () => {
    for (const [type, f] of heard) root.removeEventListener(type, f, true);
  };
}

/** For the tests: every narrator read again. */
export function forgetCards(): void {
  known.clear();
  closeCard();
}
