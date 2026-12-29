<script setup lang="ts">
// التخريج: the tree of the texts of a hadith: the narrators only as coloured balls, closely joined, to leave the room
// to the texts, and at the end of each chain the book and its text. From the Companion on the right
// to the books, as شجرة الأسانيد, but the width is the texts': each narration once, whole, beneath the balls of its
// chain, the words the hadith has not underlined, so that who added which words is read down the page (../matntree.ts;
// MatnStem.vue, MatnRow.vue). A phone held upright has no width for a tree: the narrations come one under another in the
// same order, each with its whole chain over it (MatnChain.vue). The list of the same narrations is the reader's
// («التخريج» under the hadith); here are also, a pill away, the additions (زوائد) and where the takhreej and ilal books
// speak of the hadith.
import { computed, nextTick, onBeforeUnmount, onMounted, provide, reactive, ref, shallowRef, watch } from "vue";
import { get, orNull, type Schemas } from "../api";
import { type ChainTree, madars } from "../chaintree";
import { matnOf, type Cited } from "../copy";
import { counted } from "../counted";
import { latest } from "../latest";
import { useOpened } from "../listState";
import { LONG, noteText, partOf, wordsOf } from "../matnDiff";
import { groupsOf, matnTree } from "../matntree";
import { plainText } from "../markup";
import { PAGE_SIZE } from "../pager";
import { low, narrow } from "../phoneSize";
import { ar, latin, num } from "../prefs";
import { closeRefCard, placeText, refHandlers, type Place } from "../refCard";
import { go, open, route } from "../router";
import { hadithName } from "../sections";
import { guarded } from "../store";
import { heldNow } from "../still";
import { nameTab, tabState } from "../tabs";
import OptionPicker from "./OptionPicker.vue";
import { takhreejOf, type Narration } from "../takhreej";
import CopyMenu from "./CopyMenu.vue";
import ListPager from "./ListPager.vue";
import MatnChain from "./MatnChain.vue";
import MatnRow from "./MatnRow.vue";
import MatnStem from "./MatnStem.vue";
import { MATNS } from "./matnContext";
import PillBar from "./PillBar.vue";
import ReferenceLink from "./ReferenceLink.vue";
import TakhreejBooks from "./TakhreejBooks.vue";
import TreeLegend from "./TreeLegend.vue";

type NodeCard = Schemas["NodeCard"];
type NodeRecord = Schemas["Node"];

// ---- a hadith chosen by its book and its number
const books = ref<Schemas["BookListing"][]>([]);
const book = ref<number | null>(null);
const entered = ref("");
const missing = ref(false);

async function find(): Promise<void> {
  missing.value = false;
  const token = latin(entered.value);
  if (book.value === null || !/^\d+$/.test(token)) return;
  const ids = (await guarded(() => get("/v1/hadith/numbered", { kind: 2, token, book: book.value ?? 0 }))) ?? [];
  if (ids[0] === undefined) missing.value = true;
  else go(`/takhreej/${ids[0]}`);
}

// ---- the takhreej of the hadith
const hadith = shallowRef<NodeRecord | null>(null);
const narrations = shallowRef<Narration[]>([]);
/** The answer is replaced whole, never changed in place: not made deeply reactive (2,135 nodes for hadith 148001). */
const chains = shallowRef<ChainTree | null>(null);
const failed = ref(false);
/** How many comparisons of its matn the data has («مقارنة متون»). */
const comparisons = ref(0);
/** Where the takhreej and ilal books speak of the hadith. */
const cited = shallowRef<Schemas["SayRef"][]>([]);
const texts = shallowRef(new Map<number, string | null>());
const busy = ref(false);

// what the person does in it, kept in the step of the tab
const view = tabState<"texts" | "additions" | "books">("takhreej.view", "texts");
const group = tabState<number | null>("takhreej.group", null);
const picked = tabState<number | null>("takhreej.base", null);
const whole = tabState("takhreej.whole", false);
const unfolded = tabState<number[]>("takhreej.unfolded", []);
/** The hadith opened last, marked when the person comes back (listState.ts). */
const opened = useOpened<number>("takhreej.opened");

const groups = computed(() => groupsOf(narrations.value));
/** The narrations drawn: all, or those of the group picked. */
const drawn = computed(() => narrations.value.filter((n) => group.value === null || n.groups.includes(group.value)));
const tree = computed(() => matnTree(chains.value, drawn.value));
const byId = computed(() => new Map(narrations.value.map((n) => [n.id, n])));
const own = computed(() => hadith.value?.id ?? 0);
/** The narration the others are compared with: the hadith itself, unless another was picked. */
const base = computed(() => (picked.value !== null && byId.value.has(picked.value) ? picked.value : own.value));
const baseWords = computed(() => {
  const content = texts.value.get(base.value);
  const matn = content === undefined ? null : matnOf(content);
  return matn === null ? null : wordsOf(matn);
});
const basePart = computed(() => (baseWords.value === null ? null : partOf(baseWords.value, () => false)));
const notes = shallowRef(new Map<number, string>());
const people = computed(() => new Map((chains.value?.narrators ?? []).map((n) => [n.id, n])));
/** The madār as شجرة الأسانيد marks it, of the whole takhreej. */
const madar = computed(() => (chains.value === null ? new Set<number>() : madars(chains.value)));

const loads = latest();
/** The hadith and all that the screen shows of it, asked side by side; written only for the hadith asked last. */
async function load(id: number): Promise<void> {
  const ticket = loads();
  busy.value = true;
  failed.value = false;
  hadith.value = null;
  near.clear();
  noted = null;
  const [n, all, tr, added, inBooks] = await Promise.all([
    guarded(() => orNull(get("/v1/nodes/{id}", { id }))),
    guarded(() => takhreejOf(id)),
    guarded(() => get("/v1/hadith/{id}/chain-tree", { id, scope: "takhreej" })),
    guarded(() => get("/v1/hadith/{id}/additions", { id })),
    guarded(() => get("/v1/hadith/{id}/takhreej-books", { id })),
  ]);
  if (!ticket()) return;
  busy.value = false;
  if (n === undefined || n === null) return;
  nameTab(`/takhreej/${n.id}`, `التخريج: ${hadithName(n)}`);
  texts.value = new Map();
  chains.value = tr ?? null;
  narrations.value = all ?? [];
  failed.value = all === undefined || tr === undefined;
  cited.value = inBooks ?? [];
  additions.value = { ids: [...new Set(added ?? [])], page: 1, cards: [], busy: false };
  hadith.value = n;
  void turn(1);
  await readTexts(ticket);
}

/** The texts, in the order they are drawn: the first are there at once, the others follow together, many in a request. */
const TEXTS = 100;
async function readTexts(ticket: () => boolean): Promise<void> {
  const ids = [...new Set([base.value, ...tree.value.rows.map((r) => r.hadith), ...narrations.value.map((n) => n.id)])];
  if (narrations.value.length === 0) return;
  const some = async (batch: number[]): Promise<[number, string | null][]> => {
    const found = await guarded(() => get("/v1/nodes/texts", { ids: batch.join(",") }));
    const read = new Map((found ?? []).map((t) => [t.id, t.content ?? null]));
    return batch.map((id) => [id, read.get(id) ?? null]);
  };
  const batches = Array.from({ length: Math.ceil(ids.length / TEXTS) }, (_, i) => ids.slice(i * TEXTS, (i + 1) * TEXTS));
  for (const part of [batches.slice(0, 1), batches.slice(1)]) {
    const found = (await Promise.all(part.map(some))).flat();
    if (!ticket() || found.length === 0) return;
    texts.value = new Map([...texts.value, ...found]);
    await nextTick();
    hold();
  }
}

const compares = latest();
/** How the data says the texts stand to the one they are compared with; each note of a pair once. */
watch([base, own], async ([id]) => {
  const ticket = compares();
  notes.value = new Map();
  if (id === 0) return;
  const of = (master: number) => guarded(() => get("/v1/matn-comparisons/{master}", { master }));
  const [pairs = [], owns = pairs] = await Promise.all([of(id), id === own.value ? undefined : of(own.value)]);
  if (!ticket()) return;
  comparisons.value = owns.length;
  const said = new Map<number, string[]>();
  for (const p of pairs) {
    const note = noteText(p.note).replace(/\.$/, "");
    if (p.slave === null || p.slave === id || note === "") continue;
    const list = said.get(p.slave) ?? [];
    if (!list.includes(note)) said.set(p.slave, [...list, note]);
  }
  notes.value = new Map([...said].map(([k, v]) => [k, v.join("، ")]));
});

// ---- the additions (زوائد): a list, its cards read a page at a time
const additions = ref<{ ids: number[]; page: number; cards: NodeCard[]; busy: boolean }>({ ids: [], page: 1, cards: [], busy: false });
async function turn(page: number): Promise<void> {
  const list = additions.value;
  const ids = list.ids.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE);
  if (ids.length === 0 || list.busy) return;
  list.busy = true;
  list.page = page;
  const found = await guarded(() => get("/v1/nodes/cards", { ids: ids.join(",") }));
  list.busy = false;
  if (found !== undefined) list.cards = found;
}
const placeOf = (h: NodeCard): Place => ({ node: h.id, links: [], book: h.book_title, part: null, page: null, number: h.number?.trim() || null, large: true });

const pills = computed(() => [
  { value: "texts", label: "المتون", count: num(narrations.value.length), id: "takhreej-view-texts" },
  ...(additions.value.ids.length > 0 ? [{ value: "additions", label: "الزوائد", count: num(additions.value.ids.length), id: "takhreej-view-additions" }] : []),
  ...(cited.value.length > 0 ? [{ value: "books", label: "في كتب التخريج والعلل", count: num(cited.value.length), id: "takhreej-view-books" }] : []),
]);
const shown = computed(() => (pills.value.some((p) => p.value === view.value) ? view.value : "texts"));

// ---- the rows near the view, and the row at its top kept there
const screen = ref<HTMLElement | null>(null);
const bar = ref<HTMLElement | null>(null);
const list = ref<HTMLElement | null>(null);
const near = reactive(new Set<string>());
/** Rows this far over and under the view are drawn (px). */
const AHEAD = 1200;
let seer: IntersectionObserver | null = null;
function watchRow(el: HTMLElement): () => void {
  if (typeof IntersectionObserver === "undefined") {
    near.add(el.dataset.key ?? "");
    return () => undefined;
  }
  seer ??= new IntersectionObserver((seen) => {
    for (const s of seen) {
      if (!s.isIntersecting) continue;
      near.add((s.target as HTMLElement).dataset.key ?? "");
      seer?.unobserve(s.target);
    }
  }, { root: screen.value, rootMargin: `${AHEAD}px 0px` });
  seer.observe(el);
  return () => seer?.unobserve(el);
}

/** The row at the top of the view and where its top is under the bar: kept by the tab, and held there while the rows
 *  over it take their own height, as they are drawn or the width changes. */
const at = tabState<{ key: string; top: number } | null>("takhreej.at", null);
const rowsDrawn = (): HTMLElement[] => [...(list.value?.querySelectorAll<HTMLElement>(".mrow") ?? [])];
/** The top of what is read: the bar over the texts stays there, but on a phone, where it goes up with them. */
const ceiling = (): number => Math.max(screen.value?.getBoundingClientRect().top ?? 0, bar.value?.getBoundingClientRect().bottom ?? 0);
/** How far the screen was scrolled, and how high the tree was, as that was noted: a row drawn since has moved those
 *  under it, and what the person scrolled meanwhile is his. */
let noted: { scroll: number; height: number } | null = null;
function note(): void {
  const box = screen.value;
  if (box === null || list.value === null || shown.value !== "texts" || busy.value || hadith.value === null) return;
  noted = { scroll: box.scrollTop, height: list.value.offsetHeight };
  if (box.scrollTop === 0) {
    at.value = null;
    return;
  }
  const all = rowsDrawn();
  const under = ceiling();
  let [from, to] = [0, all.length];
  while (from < to) {
    const mid = (from + to) >> 1;
    if ((all[mid] as HTMLElement).getBoundingClientRect().bottom > under + 1) to = mid;
    else from = mid + 1;
  }
  const row = all[from];
  at.value = row === undefined ? null : { key: row.dataset.key ?? "", top: Math.round(row.getBoundingClientRect().top - under) };
}
function hold(): void {
  const box = screen.value;
  if (box === null || at.value === null || shown.value !== "texts") return;
  const row = rowsDrawn().find((r) => r.dataset.key === at.value?.key);
  if (row === undefined) return;
  const top = at.value.top - (noted === null ? 0 : box.scrollTop - noted.scroll);
  const off = row.getBoundingClientRect().top - ceiling() - top;
  if (Math.abs(off) >= 1) box.scrollTop += off;
  at.value = { key: at.value.key, top };
  noted = { scroll: box.scrollTop, height: list.value?.offsetHeight ?? 0 };
  // its text drawn, it is all over the view: it is the next that is looked at
  const id = Number(row.dataset.hadith);
  if (near.has(at.value.key) && texts.value.has(id) && row.getBoundingClientRect().bottom <= ceiling() + 1) note();
}
let noting = 0;
function scrolled(): void {
  if (noting !== 0) return;
  noting = requestAnimationFrame(() => {
    noting = 0;
    if (at.value === null) return note();
    // not yet put back in its place, or put there by hold itself: the person has scrolled nothing
    if (noted === null || Math.abs((screen.value?.scrollTop ?? 0) - noted.scroll) < 1) return;
    if (list.value?.offsetHeight === noted.height) note();
    else hold();
  });
}
// the phone turned: the same rows drawn the other way, and what the scroll was says nothing of them
watch(narrow, () => (noted = null), { flush: "sync" });
const barHeight = ref(0);
let sizes: ResizeObserver | null = null;
onMounted(() => {
  if (typeof ResizeObserver === "undefined") return;
  sizes = new ResizeObserver(() => {
    barHeight.value = bar.value?.offsetHeight ?? 0;
    // a panel beside the page folded, its line kept where the person looks (still.ts): the row now at the top is held
    if (heldNow()) note();
    else hold();
  });
});
watch([list, bar], (els, was) => {
  for (const el of was) if (el) sizes?.unobserve(el);
  for (const el of els) if (el) sizes?.observe(el);
}, { flush: "post" });
onBeforeUnmount(() => {
  cancelAnimationFrame(noting);
  sizes?.disconnect();
  seer?.disconnect();
});

// ---- the keyboard: one stop of Tab in the tree; ↑ and ↓ go from text to text, → along the chain to the Companion, ←
// back to the text; Enter opens
const spot = { row: 0, step: -1 };
function cellOf(row: number, step: number): HTMLElement | null {
  const r = tree.value.rows[row];
  if (r === undefined) return null;
  const within = narrow.value ? `[data-chain="${r.key}"] ` : "";
  if (step >= 0 && step < r.path.length) return list.value?.querySelector<HTMLElement>(`${within}[data-i="${r.path[r.path.length - 1 - step]}"]`) ?? null;
  return list.value?.querySelector<HTMLElement>(`.mrow[data-key="${r.key}"] [data-cell]`) ?? null;
}
/** The rows drawn as chains of their own (MatnChain.vue) hold a ball of each narrator, the tree one for all. */
const chainOf = (el: Element): HTMLElement | null => el.closest<HTMLElement>("[data-chain]");
/** The place of an element in the tree: its row, and how many narrators it is before the text (-1: the text). */
function spotOf(el: HTMLElement): void {
  const i = el.dataset.i;
  const key = el.closest<HTMLElement>(".mrow")?.dataset.key;
  if (i !== undefined) {
    const n = Number(i);
    const chain = chainOf(el)?.dataset.chain;
    if (chain !== undefined) spot.row = tree.value.rows.findIndex((r) => r.key === chain);
    if (!tree.value.rows[spot.row]?.path.includes(n)) spot.row = Math.max(0, tree.value.rows.findIndex((r) => r.path.includes(n)));
    const path = tree.value.rows[spot.row]?.path ?? [];
    spot.step = path.length - 1 - path.indexOf(n);
  } else if (key !== undefined) {
    spot.row = Math.max(0, tree.value.rows.findIndex((r) => r.key === key));
    spot.step = -1;
  }
}
let stop: HTMLElement | null = null;
function setStop(el: HTMLElement | null): void {
  if (stop === el) return;
  stop?.setAttribute("tabindex", "-1");
  stop = el;
  stop?.setAttribute("tabindex", "0");
}
watch([list, tree, narrow], () => setStop(cellOf(0, -1)), { flush: "post" });
function focused(e: FocusEvent): void {
  const el = e.target as HTMLElement;
  if (!("cell" in el.dataset)) return;
  spotOf(el);
  setStop(el);
}
function toCell(el: HTMLElement | null): void {
  if (el === null) return;
  el.focus({ preventScroll: true });
  const under = ceiling();
  const box = screen.value;
  const r = (chainOf(el) ?? el.closest(".mrow") ?? el).getBoundingClientRect();
  if (box === null) return;
  const floor = box.getBoundingClientRect().bottom;
  if (r.top < under) box.scrollTop += r.top - under - 8;
  else if (r.bottom > floor) box.scrollTop += Math.min(r.bottom - floor + 8, r.top - under - 8);
}
function key(e: KeyboardEvent): void {
  const el = e.target as HTMLElement;
  if (!("cell" in el.dataset) || e.altKey || e.ctrlKey || e.metaKey) return;
  const all = tree.value.rows;
  let [row, step] = [spot.row, spot.step];
  if (e.key === "ArrowLeft") step = Math.max(-1, step - 1);
  else if (e.key === "ArrowRight") step = Math.min((all[row]?.path.length ?? 0) - 1, step + 1);
  else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    const by = e.key === "ArrowDown" ? 1 : -1;
    const now = cellOf(row, step);
    // from a narrator of several texts to the next text that is not his
    do row += by; while (all[row] !== undefined && cellOf(row, Math.min(step, all[row].path.length - 1)) === now);
    if (all[row] === undefined) row = spot.row;
    step = Math.min(step, (all[row]?.path.length ?? 0) - 1);
  } else if (e.key === "Home") [row, step] = [0, -1];
  else if (e.key === "End") [row, step] = [all.length - 1, -1];
  else return;
  e.preventDefault();
  [spot.row, spot.step] = [row, step];
  toCell(cellOf(row, step));
}
/** The keys that scroll are the screen's also when nothing in it has the keyboard. */
const SCROLLS = ["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End"];
function toScreen(e: KeyboardEvent): void {
  const t = e.target as Element | null;
  if (!e.defaultPrevented && SCROLLS.includes(e.key) && (t === document.body || t?.id === "tab-panel")) screen.value?.focus({ preventScroll: true });
}
onMounted(() => window.addEventListener("keydown", toScreen));
onBeforeUnmount(() => window.removeEventListener("keydown", toScreen));

// ---- the chain of the text pointed at, lit on its balls
let lit: Element[] = [];
function over(e: PointerEvent): void {
  if (narrow.value) return;
  const el = e.target as Element;
  const row = el.closest<HTMLElement>(".mrow")?.dataset.key;
  const path = row === undefined ? [] : (tree.value.rows.find((r) => r.key === row)?.path ?? []);
  for (const b of lit) b.classList.remove("lit");
  lit = path.flatMap((i) => list.value?.querySelector(`[data-i="${i}"]`) ?? []);
  for (const b of lit) b.classList.add("lit");
}

// ---- what a row asks
function openHadith(id: number): void {
  closeRefCard();
  opened.note(id);
  open(`/node/${id}`);
}
function compareWith(id: number | null): void {
  picked.value = id === own.value ? null : id;
}
function unfold(id: number): void {
  unfolded.value = unfolded.value.includes(id) ? unfolded.value.filter((x) => x !== id) : [...unfolded.value, id];
}
function toText(id: number): void {
  const row = tree.value.rows.findIndex((r) => r.hadith === id && !r.again);
  if (row >= 0) toCell(cellOf(row, -1));
}
provide(MATNS, {
  tree: chains, people, madars: madar, levels: computed(() => tree.value.levels), narrations: byId, texts, own, base, baseWords, basePart, notes,
  whole, unfolded, near, watchRow, opened: opened.is, open: openHadith, compareWith, unfold, toText,
});

const baseRef = computed((): string => {
  const n = byId.value.get(base.value);
  return n === undefined ? "" : placeText({ book: n.title, part: n.part, page: n.page, number: n.number });
});
/** Whether a text is longer than what is drawn of one: the words between two tags are fewer than their letters. */
const anyLong = computed(() => [...texts.value.values()].some((t) => t !== null && t.length > LONG * 8 && (wordCount(t) > LONG)));
const wordCount = (t: string): number => (matnOf(t) ?? plainText(t)).split(/\s+/).length;
const headNumber = computed(() => hadith.value?.hadith?.numbering_print1?.trim() ?? "");
const citedText = computed((): Cited | null => {
  const n = hadith.value;
  return n === null ? null : { content: n.content, book: n.book_title, number: n.hadith?.numbering_print1, part: n.part_num, page: n.page_num };
});
const inBooks = computed(() => new Set(narrations.value.map((n) => n.book_id)).size);
const BOOKS = ["كتاب واحد", "كتابين", "كتب", "كتابًا", "كتاب"] as const;
const NARRATIONS = ["رواية واحدة", "روايتان", "روايات", "رواية"] as const;

function sync(): void {
  const r = route.value;
  if (r.name === "takhreej" && Number.isFinite(Number(r.params[0]))) void load(Number(r.params[0]));
  else {
    loads();
    hadith.value = null;
    busy.value = false;
  }
}
watch(() => `${route.value.name}/${route.value.params[0] ?? ""}`, sync);
onMounted(() => {
  sync();
  void guarded(() => get("/v1/book-categories/{root}/books", { root: 2 })).then((b) => (books.value = b ?? []));
});
</script>

<template>
  <section
    ref="screen"
    class="takhreej"
    tabindex="-1"
    data-robotframework-id="takhreej-screen"
    :style="{ '--bar': `${narrow || low ? 0 : barHeight}px` }"
    @scroll.passive="scrolled"
  >
    <form
      class="find"
      @submit.prevent="find"
    >
      <h2>التخريج</h2>
      <OptionPicker
        v-model="book"
        class="pick"
        :options="books.map((b) => ({ value: b.book_id, label: b.title }))"
        label="الكتاب"
        placeholder="اختر الكتاب"
        ids="takhreej-book"
      />
      <input
        v-model="entered"
        class="field no"
        inputmode="numeric"
        placeholder="رقم الحديث"
        aria-label="رقم الحديث"
        data-robotframework-id="takhreej-hadith"
      >
      <button
        type="submit"
        class="btn btn-small"
        title="اعرض التخريج"
        aria-label="اعرض التخريج"
        data-robotframework-id="takhreej-show"
        :disabled="book === null || !/^\d+$/.test(latin(entered))"
      >
        <i class="pi pi-sitemap" />
        <span class="word">اعرض التخريج</span>
      </button>
      <span
        v-if="missing"
        class="bad"
      >لا حديث بهذا الرقم في هذا الكتاب.</span>
    </form>
    <p
      v-if="busy"
      class="muted"
    >
      <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
    </p>
    <p
      v-else-if="!hadith"
      class="empty"
    >
      <i class="pi pi-sitemap" />
      اختر كتابًا وأدخل رقم حديث، أو افتح أي حديث من القارئ واضغط «التخريج».
    </p>
    <template v-if="hadith">
      <header class="head">
        <ReferenceLink
          class="source cut-end"
          :node="hadith.id"
          :book="hadith.book_title"
          :part="hadith.part_num"
          :page="hadith.page_num"
          :number="headNumber || null"
          data-robotframework-id="takhreej-current"
        >
          {{ hadith.book_title }} {{ ar(headNumber) }}
          <span
            v-if="hadith.tarf"
            class="muted"
            data-digits="book"
          >— {{ hadith.tarf }}</span>
        </ReferenceLink>
        <span class="spacer" />
        <button
          type="button"
          class="btn btn-secondary btn-text"
          title="شجرة الأسانيد: أسماء الرواة في طرق الحديث"
          aria-label="شجرة الأسانيد"
          data-robotframework-id="takhreej-chain-tree"
          @click="open(`/chains/${hadith.id}`)"
        >
          <i class="pi pi-share-alt" />
          <span class="word">شجرة الأسانيد</span>
        </button>
        <CopyMenu
          :cited="citedText"
          :hadith="hadith.id"
          :opening="hadith.tarf"
          first="takhreej"
          ids="takhreej-copy"
        />
      </header>
      <p
        v-if="narrations.length === 0 && !failed"
        class="empty"
      >
        هذا النص ليس حديثًا من كتب المتون، فلا تخريج له.
      </p>
      <p
        v-if="failed"
        class="bad"
        role="alert"
      >
        تعذّرت قراءة التخريج كله.
      </p>
      <template v-if="narrations.length > 0">
        <div
          ref="bar"
          class="tools"
        >
          <PillBar
            v-if="pills.length > 1"
            v-model="view"
            :items="pills"
            class="views"
          />
          <template v-if="shown === 'texts' && narrations.length > 1">
            <p
              v-if="texts.has(base) && baseWords === null"
              class="muted against"
              data-robotframework-id="takhreej-no-base"
            >
              لم يُميَّز متن هذا الحديث في نصه، فلا تُقارن به المتون: اختر متنًا آخر بزر «قارن به».
            </p>
            <p
              v-else
              class="muted against"
              data-robotframework-id="takhreej-base"
              :data-hadith="base"
            >
              <span class="differs">ما تحته خط</span> ليس في متن
              <button
                type="button"
                class="link"
                title="اذهب إليه"
                data-robotframework-id="takhreej-to-base"
                @click="toText(base)"
              >
                {{ baseRef }}
              </button>
              <button
                v-if="base !== own"
                type="button"
                class="link"
                data-robotframework-id="takhreej-base-own"
                @click="compareWith(null)"
              >
                (عُد إلى هذا الحديث)
              </button>
            </p>
            <label
              v-if="anyLong"
              class="whole"
            >
              <input
                v-model="whole"
                type="checkbox"
                class="toggle"
                data-robotframework-id="takhreej-whole-all"
              >
              المتون كاملة
            </label>
          </template>
        </div>
        <div v-if="shown === 'texts'">
          <div class="about muted">
            <span
              data-robotframework-id="takhreej-count"
              :data-value="narrations.length"
            >{{ narrations.length === 1 ? "لا رواية أخرى له في البيانات" : `${counted(narrations.length, NARRATIONS)} في ${counted(inBooks, BOOKS)}` }}</span>
            <span v-if="comparisons > 0">مقارنة المتون: <b
              class="num"
              data-robotframework-id="takhreej-comparisons"
              :data-value="comparisons"
            >{{ num(comparisons) }}</b></span>
            <TreeLegend v-if="tree.levels > 0" />
          </div>
          <div
            v-if="groups.length > 1"
            class="groups"
            role="group"
            aria-label="مجموعات الروايات"
          >
            <span class="muted">هذا الحديث في {{ counted(groups.length, ["مجموعة", "مجموعتين", "مجموعات", "مجموعة"]) }} من الروايات:</span>
            <button
              v-for="(g, i) in [null, ...groups]"
              :key="g?.id ?? 0"
              type="button"
              class="pick-group"
              :class="{ on: group === (g?.id ?? null) }"
              :aria-pressed="group === (g?.id ?? null)"
              data-robotframework-id="takhreej-group"
              :data-group="g?.id ?? 0"
              :data-value="g?.count ?? narrations.length"
              @click="group = g?.id ?? null"
            >
              {{ g === null ? "كلها" : `المجموعة ${ar(i)}` }} <span class="num">{{ num(g?.count ?? narrations.length) }}</span>
            </button>
          </div>
          <p
            v-if="narrow && tree.stems.length"
            class="muted meet"
            data-robotframework-id="takhreej-meet"
          >
            ملتقى الأسانيد يظهر في
            <button
              type="button"
              class="link"
              data-robotframework-id="takhreej-meet-tree"
              @click="open(`/chains/${hadith.id}`)"
            >
              «شجرة الأسانيد»
            </button>، أو على شاشة أكبر.
          </p>
          <!-- eslint-disable-next-line vuejs-accessibility/no-static-element-interactions -->
          <div
            ref="list"
            class="mtree card"
            data-robotframework-id="takhreej-tree"
            @keydown="key"
            @focusin="focused"
            @pointerover="over"
          >
            <ul
              v-if="narrow && tree.stems.length"
              class="roots"
            >
              <template
                v-for="r in tree.rows"
                :key="r.key"
              >
                <MatnChain
                  v-if="r.path.length"
                  :row="r"
                />
              </template>
            </ul>
            <ul
              v-else-if="tree.stems.length"
              class="roots"
            >
              <MatnStem
                v-for="s in tree.stems"
                :key="s.nodes[0]"
                :stem="s"
              />
            </ul>
            <template v-if="tree.without.length">
              <h3
                class="without"
                data-robotframework-id="takhreej-without"
                :data-value="tree.without.length"
              >
                بلا إسناد في البيانات <span class="chip num">{{ num(tree.without.length) }}</span>
              </h3>
              <MatnRow
                v-for="r in tree.without"
                :key="r.key"
                :row="r"
                class="alone"
              />
            </template>
          </div>
        </div>
        <section
          v-else-if="shown === 'additions'"
          class="list card"
        >
          <p class="muted">
            أحاديث يعدّها جامعو البيانات من بابه، وليست من مجموعته:
          </p>
          <ul data-robotframework-id="takhreej-additions">
            <li
              v-for="h in additions.cards"
              :key="h.id"
            >
              <a
                :href="'#/node/' + h.id"
                :class="{ opened: opened.is(h.id) }"
                data-robotframework-id="takhreej-addition"
                v-bind="refHandlers(placeOf(h))"
                @click.prevent="openHadith(h.id)"
              >
                <span class="chip">{{ h.book_title }}</span>
                <span class="muted num">{{ ar(h.number?.trim()) }}</span>
                <span
                  class="t"
                  data-digits="book"
                >{{ (h.tarf ?? "").trim() }}</span>
              </a>
            </li>
          </ul>
          <ListPager
            :page="additions.page"
            :total="additions.ids.length"
            :busy="additions.busy"
            label="صفحات الزوائد"
            data-robotframework-id="takhreej-additions-pager"
            @update:page="turn"
          />
        </section>
        <section
          v-else
          class="list card"
          data-robotframework-id="takhreej-books-section"
        >
          <TakhreejBooks :refs="cited" />
        </section>
      </template>
    </template>
  </section>
</template>

<style scoped>
.takhreej {
  /* a column of the tree, a ball in it, and the middle of a row's first line */
  --col: 1.3rem;
  --ball: 0.95rem;
  --head: 1.25rem;
  --tree-line: color-mix(in srgb, var(--tree-ray) 60%, transparent);
  height: 100%;
  overflow-y: auto;
  /* the place is held by the screen itself (hold): the engine's own way of it would move it twice */
  overflow-anchor: none;
  padding: 0 1.5rem 2rem;
}
.takhreej:focus {
  outline: none;
}
.find {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  align-items: center;
  margin-block: 0.75rem 0.6rem;
}
.find h2 {
  font-size: 1.4rem;
  margin-inline-end: 0.5rem;
}
.pick {
  width: 15rem;
}
.no {
  width: 8rem;
}
.bad {
  color: var(--bad);
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.2rem 0.5rem;
}
.spacer {
  flex: 1;
}
.source {
  color: var(--accent);
  unicode-bidi: normal;
  font-size: 1.15rem;
  max-width: min(60ch, 100%);
}
/* what the texts are compared with stays over them */
.tools {
  position: sticky;
  top: 0;
  z-index: 3;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.3rem 1.2rem;
  padding-block: 0.4rem;
  background: var(--bg);
}
.views {
  margin-bottom: 0;
}
.against {
  margin: 0;
  font-size: 0.92rem;
}
.differs {
  text-decoration: underline dotted var(--warn);
  text-decoration-thickness: 1.5px;
  text-underline-offset: 0.4em;
}
.link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent);
  font: inherit;
  cursor: pointer;
}
.link:hover {
  text-decoration: underline;
}
.whole {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  font-size: 0.92rem;
  cursor: pointer;
}
.about {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.2rem 1.2rem;
  margin-bottom: 0.4rem;
  font-size: 0.88rem;
}
.groups {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  margin-bottom: 0.5rem;
  font-size: 0.9rem;
}
.pick-group {
  font: inherit;
  padding: 0.1rem 0.7rem;
  border: 1px solid var(--border);
  border-radius: 1rem;
  background: var(--surface);
  color: var(--text);
  cursor: pointer;
}
.pick-group:hover {
  border-color: var(--accent);
}
.pick-group.on {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
}
.mtree {
  /* its balls lie over its lines, never over the bar */
  isolation: isolate;
  padding: 0.4rem 0.8rem 0.4rem 0.4rem;
  background: var(--reader-bg);
}
.roots {
  margin: 0;
  padding: 0;
  list-style: none;
}
.without {
  margin: 1rem 0 0.3rem;
  font-size: 1rem;
  color: var(--text-2);
}
.list {
  padding: 0.9rem 1.25rem;
}
.list p {
  margin: 0 0 0.4rem;
}
.list ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
.list li {
  content-visibility: auto;
  contain-intrinsic-size: auto 2.6rem;
}
.list li > a {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0.45rem 0.3rem;
  border-bottom: 1px solid var(--border);
  color: var(--text);
}
.list li > a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
.t {
  font-size: 1.1rem;
}
/* a phone: the height is the texts' too: what is over them goes up with them, in as few lines as it can */
.low .takhreej {
  padding-inline: 0.75rem;
}
.low .find {
  margin-block: 0.4rem 0.2rem;
}
.low .tools {
  position: static;
  padding-block: 0.2rem;
}
.low .views :deep(.pill) {
  padding: 0.2rem 0.7rem;
  font-size: 0.88rem;
}
@media (max-width: 36rem) {
  .takhreej {
    padding-inline: 0.5rem;
  }
  .find {
    gap: 0.4rem;
    margin-block: 0.5rem 0.3rem;
  }
  .find h2,
  .word {
    display: none;
  }
  .find .pick {
    flex: 1;
    width: auto;
    min-width: 0;
  }
  .no {
    width: min(6.5rem, 34%);
  }
  .head {
    flex-wrap: nowrap;
    gap: 0;
  }
  .head :deep(.btn) {
    padding-inline: 0.6rem;
  }
  .head .source {
    flex: 1;
  }
  .head .spacer {
    display: none;
  }
  .tools {
    position: static;
    gap: 0.2rem 1rem;
    padding-block: 0.2rem;
  }
  .views {
    gap: 0.25rem;
  }
  .views :deep(.pill) {
    padding: 0.2rem 0.6rem;
    font-size: 0.88rem;
  }
  .about {
    margin-bottom: 0.2rem;
  }
  .meet {
    margin: 0 0 0.4rem;
    font-size: 0.88rem;
  }
  .mtree {
    padding-inline: 0.2rem;
  }
}
</style>
