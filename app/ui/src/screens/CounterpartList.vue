<script setup lang="ts">
// «متفق» of مقارنة المصنفات: each hadith of a book with the same hadith beside it in the other books, twenty a page. The
// hadiths and their counterparts are the data's (the takhreej groups, talib_core::counterparts), the nearest text first:
// it is shown, and the others are one click away. A column for each of the other books, as many as the width has room
// for (one under the other where there is room for one); with more books, a row of them over the list says which are
// shown. The words one matn has and the other has not are underlined.
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { get, type Schemas } from "../api";
import { matnOf } from "../copy";
import { latest } from "../latest";
import { ALIKE, compare, noteText, partOf, runsOf, wordsOf, type Part, type Run, type Word } from "../matnDiff";
import { plainText } from "../markup";
import { TEXT_PAGE_SIZE } from "../pager";
import { ar } from "../prefs";
import { closeRefCard, enterRef, leaveRef, placeText, type Place } from "../refCard";
import { followResults } from "../results";
import { open } from "../router";
import { guarded } from "../store";
import { pathOf, setStateOf, tabs, tabState } from "../tabs";
import ListPager from "./ListPager.vue";

type Counterpart = Schemas["Counterpart"];
interface Book {
  book_id: number;
  title: string;
}

const props = defineProps<{ ids: number[]; book: Book; others: Book[] }>();
/** The page shown, from 1. */
const page = defineModel<number>("page", { required: true });

const PAGE = TEXT_PAGE_SIZE;
const rows = shallowRef<Schemas["Counterparts"][]>([]);
/** The words of the matns read (the whole text where no matn is tagged: «بنحوه»). */
const texts = shallowRef(new Map<number, Word[]>());
const busy = ref(false);
const failed = ref(false);
const pages = latest();

// ---- the columns
/** The narrowest column a matn is read in, and the most of them (rem). */
const COLUMN = 21;
const MOST_BESIDE = 3;
const box = ref<HTMLElement | null>(null);
const list = ref<HTMLElement | null>(null);
const columns = ref(2);
function measure(): void {
  const width = box.value?.clientWidth ?? 0;
  const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
  if (width > 0) columns.value = Math.floor(width / (COLUMN * rem));
}
let resized: ResizeObserver | null = null;
onMounted(() => {
  measure();
  if (typeof ResizeObserver !== "undefined" && box.value !== null) {
    resized = new ResizeObserver(measure);
    resized.observe(box.value);
  }
});
onBeforeUnmount(() => resized?.disconnect());

const room = computed(() => Math.min(Math.max(columns.value - 1, 1), MOST_BESIDE));
/** The books asked for beside the hadith, the last one asked last. */
const asked = tabState<number[]>("compare.beside", []);
const beside = computed(() => {
  const ids = props.others.map((b) => b.book_id);
  const wanted = asked.value.filter((b) => ids.includes(b)).slice(-room.value);
  for (const b of ids) if (wanted.length < room.value && !wanted.includes(b)) wanted.push(b);
  return props.others.filter((b) => wanted.includes(b.book_id));
});
/** Shows a book beside the hadiths, in place of the one asked for the longest time ago. */
function showBeside(book: number): void {
  const shown = beside.value.map((b) => b.book_id);
  if (shown.includes(book)) return;
  asked.value = [...shown.filter((b) => !asked.value.includes(b)), ...asked.value.filter((b) => shown.includes(b)), book];
}

// ---- the counterparts chosen, and the rows unfolded
/** By «hadith book»: the counterpart shown when it is not the nearest. */
const chosen = tabState<Record<string, number>>("compare.chosen-texts", {});
const unfolded = tabState<number[]>("compare.unfolded", []);
const inBook = (row: Schemas["Counterparts"], book: number): Counterpart[] => row.counterparts.filter((c) => c.book_id === book);
function shownIn(row: Schemas["Counterparts"], book: number): Counterpart | undefined {
  const all = inBook(row, book);
  return all.find((c) => c.id === chosen.value[`${row.id} ${book}`]) ?? all[0];
}

/** Reads the texts shown and not yet read; false when they could not be. */
async function readTexts(of: readonly Schemas["Counterparts"][], ticket: () => boolean): Promise<boolean> {
  const wanted = of.flatMap((r) => [r.id, ...beside.value.flatMap((b) => shownIn(r, b.book_id)?.id ?? [])]);
  const missing = [...new Set(wanted)].filter((id) => !texts.value.has(id));
  if (missing.length === 0) return true;
  const found = await guarded(() => get("/v1/nodes/texts", { ids: missing.join(",") }));
  if (!ticket() || found === undefined) return false;
  const now = new Map(texts.value);
  for (const n of found) now.set(n.id, wordsOf(matnOf(n.content ?? null) ?? plainText(n.content ?? "")));
  texts.value = now;
  return true;
}

/** A page of the list: its hadiths with their counterparts, then the texts shown. */
async function turn(to: number): Promise<void> {
  const ticket = pages();
  const ids = props.ids.slice((to - 1) * PAGE, to * PAGE);
  failed.value = false;
  if (ids.length === 0) {
    rows.value = [];
    busy.value = false;
    return;
  }
  busy.value = true;
  const found = await guarded(() => get("/v1/hadith/counterparts", { ids: ids.join(","), books: props.others.map((b) => b.book_id).join(",") }));
  if (!ticket()) return;
  if (found !== undefined) texts.value = new Map();
  const read = found !== undefined && (await readTexts(found, ticket));
  if (!ticket()) return;
  busy.value = false;
  failed.value = !read;
  rows.value = read ? found : [];
}
watch([() => props.ids, page], ([, to]) => void turn(to), { immediate: true });
// another counterpart, another book beside
watch([beside, chosen], () => void readTexts(rows.value, pages.peek()), { deep: true });

// ---- what is drawn
interface Cell {
  /** the row's own hadith, or one beside it */
  book: Book;
  hadith: Schemas["HadithPlace"] | undefined;
  place: Place | null;
  note: string;
  /** the hadith in this book more than once: each place */
  all: Counterpart[];
  runs: Run[] | null;
  cut: boolean;
}

const placeOf = (h: Schemas["HadithPlace"], book: Book): Place => ({
  node: h.id,
  links: [],
  book: book.title,
  part: h.part,
  page: h.page,
  number: h.number?.trim() || null,
  large: true,
});

const shown = computed(() =>
  rows.value.map((row) => {
    const whole = unfolded.value.includes(row.id);
    const own = texts.value.get(row.id);
    const others = beside.value.map((book) => {
      const hadith = shownIn(row, book.book_id);
      const words = hadith === undefined ? undefined : texts.value.get(hadith.id);
      const compared = own !== undefined && words !== undefined ? compare(own, words) : null;
      return { book, hadith, words, compared, alike: compared !== null && compared.share >= ALIKE };
    });
    // the part of a long matn drawn is where the first beside it has the same words, and theirs is the same part
    const first = others[0]?.compared?.a;
    const ownPart = own === undefined ? null : partOf(own, (i) => (first?.[i] ?? -1) >= 0);
    const inPart = (i: number): boolean => ownPart !== null && i >= ownPart.from && i < ownPart.to;
    const drawn = (words: Word[] | undefined, other: number[] | null, part: Part | null): Pick<Cell, "runs" | "cut"> =>
      words === undefined || part === null
        ? { runs: null, cut: false }
        : { runs: runsOf(words, other, whole ? undefined : part), cut: part.to - part.from < words.length };
    const cells: Cell[] = [
      {
        book: props.book,
        hadith: row,
        place: placeOf(row, props.book),
        note: "",
        all: [],
        // beside one text alone the hadith's own words are marked: against two it would be unclear which has them not
        ...drawn(own, others.length === 1 && others[0]?.alike ? (first ?? null) : null, ownPart),
      },
      ...others.map(({ book, hadith, words, compared, alike }): Cell => ({
        book,
        hadith,
        place: hadith === undefined ? null : placeOf(hadith, book),
        note: noteText(hadith?.note ?? null),
        all: inBook(row, book.book_id),
        ...drawn(words, alike ? (compared?.b ?? null) : null, words === undefined ? null : partOf(words, (i) => inPart(compared?.b[i] ?? -1))),
      })),
    ];
    return { id: row.id, cells, whole, long: cells.some((c) => c.cut) };
  }),
);

/** The places drawn before «أخرى»: what one line holds. */
const PLACES = 8;
/** The cells whose places are all drawn. */
const spread = ref(new Set<string>());
const placesOf = (row: number, c: Cell): Counterpart[] => {
  const at = c.all.findIndex((x) => x.id === c.hadith?.id);
  return spread.value.has(`${row} ${c.book.book_id}`) || c.all.length <= PLACES + 1 || at >= PLACES ? c.all : c.all.slice(0, PLACES);
};
/** «موضعان», «٧ مواضع», «٣٩ موضعًا». */
const placesCount = (n: number): string => (n === 2 ? "موضعان" : `${ar(n)} ${n <= 10 ? "مواضع" : "موضعًا"}`);
const placeTitle = (c: Counterpart, book: Book): string => [placeText(placeOf(c, book)), noteText(c.note)].filter(Boolean).join("، ");

function choose(row: number, book: number, id: number): void {
  chosen.value = { ...chosen.value, [`${row} ${book}`]: id };
}
function unfold(row: number): void {
  unfolded.value = unfolded.value.includes(row) ? unfolded.value.filter((r) => r !== row) : [...unfolded.value, row];
}

/** The text opened last, by its row and its own number: marked when the person comes back (listState.ts). */
const opened = tabState("compare.text", "");
function openText(row: number, id: number): void {
  closeRefCard();
  opened.value = `${row} ${id}`;
  const from = tabs.list.find((t) => t.id === tabs.active);
  const ids = props.ids;
  open("/node/" + id);
  // the book's own hadith follows the list: the next and previous from inside it (results.ts)
  if (from === undefined || row !== id) return;
  followResults({
    ids: Object.fromEntries(ids.map((x, i) => [i, x])),
    total: ids.length,
    size: ids.length,
    from: from.id,
    place: pathOf(from),
    seen: (at, n) => {
      setStateOf(from.id, "compare.text", `${n} ${n}`);
      setStateOf(from.id, "compare.page", Math.floor(at / PAGE) + 1);
    },
  });
}
</script>

<template>
  <div
    ref="box"
    class="pairs"
  >
    <div
      v-if="others.length > beside.length"
      class="books"
      role="group"
      aria-label="الكتب المعروضة بجانبه"
      data-robotframework-id="compare-beside"
    >
      <span class="muted">يُعرض بجانبه:</span>
      <button
        v-for="b in others"
        :key="b.book_id"
        type="button"
        class="book"
        :class="{ on: beside.includes(b) }"
        :aria-pressed="beside.includes(b)"
        :data-robotframework-id="`compare-beside-${b.book_id}`"
        @click="showBeside(b.book_id)"
      >
        {{ b.title }}
      </button>
    </div>
    <p
      v-if="busy && rows.length === 0"
      class="muted"
    >
      <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
    </p>
    <p
      v-if="failed"
      class="muted"
    >
      تعذّرت قراءة هذه النصوص.
    </p>
    <ol
      ref="list"
      :class="{ stacked: columns < 2 }"
      :style="{ '--columns': beside.length + 1 }"
      data-robotframework-id="compare-pairs"
    >
      <li
        v-for="r in shown"
        :key="r.id"
        class="pair card"
        data-robotframework-id="compare-pair"
        :data-node="r.id"
      >
        <article
          v-for="(c, i) in r.cells"
          :key="c.book.book_id"
          class="cell"
          :class="{ opened: c.hadith !== undefined && opened === `${r.id} ${c.hadith.id}` }"
          :data-robotframework-id="i === 0 ? 'compare-own' : 'compare-counterpart'"
          :data-node="c.hadith?.id"
          :data-book="c.book.book_id"
        >
          <p class="head">
            <a
              v-if="c.hadith && c.place"
              class="where"
              :href="'#/node/' + c.hadith.id"
              data-robotframework-id="compare-ref"
              @mouseenter="enterRef(c.place, $event.currentTarget as Element)"
              @mouseleave="leaveRef"
              @focus="enterRef(c.place, $event.currentTarget as Element, true)"
              @blur="leaveRef"
              @click.prevent="openText(r.id, c.hadith.id)"
            ><i class="pi pi-book" /> {{ placeText(c.place) }}</a>
            <b v-else>{{ c.book.title }}</b>
            <span
              v-if="c.note"
              class="cmp-note"
              title="وصف هذا المتن بالنسبة إلى متن الحديث الذي بجانبه"
              data-robotframework-id="compare-note"
            >{{ c.note }}</span>
          </p>
          <p
            v-if="c.all.length > 1"
            class="places"
            role="group"
            :aria-label="`مواضعه في ${c.book.title}`"
            data-robotframework-id="compare-places"
            :data-value="c.all.length"
          >
            <span class="muted">{{ placesCount(c.all.length) }}:</span>
            <button
              v-for="(x, k) in placesOf(r.id, c)"
              :key="x.id"
              type="button"
              class="place num"
              :class="{ on: x.id === c.hadith?.id }"
              :aria-pressed="x.id === c.hadith?.id"
              :title="placeTitle(x, c.book)"
              data-robotframework-id="compare-place"
              @click="choose(r.id, c.book.book_id, x.id)"
            >
              {{ ar(k + 1) }}
            </button>
            <button
              v-if="placesOf(r.id, c).length < c.all.length"
              type="button"
              class="place more"
              data-robotframework-id="compare-places-more"
              @click="spread = new Set([...spread, `${r.id} ${c.book.book_id}`])"
            >
              و{{ ar(c.all.length - PLACES) }} أخرى
            </button>
          </p>
          <p
            v-if="c.hadith === undefined"
            class="muted"
          >
            لا تذكر البيانات موضعه في هذا الكتاب.
          </p>
          <p
            v-else-if="c.runs"
            class="matn"
            data-digits="book"
          >
            <span data-robotframework-id="compare-matn"><template
              v-for="(p, k) in c.runs"
              :key="k"
            ><span
              v-if="p.differs"
              class="differs"
              data-robotframework-id="compare-differs"
            >{{ p.text }}</span><template v-else>{{ p.text }}</template></template></span>
          </p>
        </article>
        <button
          v-if="r.long"
          type="button"
          class="btn btn-text btn-small unfold"
          :aria-expanded="r.whole"
          data-robotframework-id="compare-whole"
          @click="unfold(r.id)"
        >
          {{ r.whole ? "اختصر المتن" : "اقرأ المتن كاملًا" }}
        </button>
      </li>
    </ol>
    <ListPager
      v-model:page="page"
      :total="ids.length"
      :size="PAGE"
      :busy="busy"
      :top="list"
      label="صفحات الأحاديث"
      data-robotframework-id="compare-pager"
    />
  </div>
</template>

<style scoped>
.pairs ol {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.7rem;
}
.books {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  margin-bottom: 0.7rem;
}
.book,
.place {
  font: inherit;
  font-size: 0.88rem;
  padding: 0.1rem 0.7rem;
  border: 1px solid var(--border);
  border-radius: 1rem;
  background: var(--surface);
  color: var(--text);
  cursor: pointer;
}
.place {
  padding: 0 0.55rem;
}
.book:hover,
.place:hover {
  border-color: var(--accent);
}
.book.on,
.place.on {
  background: var(--accent-soft);
  border-color: var(--accent);
  color: var(--accent);
}
/* the rows of the cells of a pair are common to them (the reference, the other places, the matn): the matns begin at one
   height */
.pair {
  display: grid;
  grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
  grid-template-rows: auto auto auto;
}
.cell {
  display: grid;
  grid-row: span 3;
  grid-template-rows: subgrid;
  min-width: 0;
  padding: 0.6rem 1rem 0.7rem;
}
.cell + .cell {
  border-inline-start: 1px solid var(--border);
}
.cell > p {
  margin: 0;
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.2rem 0.6rem;
  font-size: 0.95rem;
}
.head .pi {
  font-size: 0.75rem;
}
.places {
  grid-row: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
  padding-top: 0.25rem;
  font-size: 0.88rem;
}
.head ~ :not(.places) {
  grid-row: 3;
}
.cmp-note {
  font-size: 0.85rem;
  padding: 0.05rem 0.6rem;
  border-radius: 999px;
  color: var(--good);
  border: 1px solid currentColor;
}
.matn {
  font-family: var(--text-font);
  font-size: 1.2rem;
  line-height: 1.95;
}
.differs {
  text-decoration: underline dotted var(--warn);
  text-decoration-thickness: 1.5px;
  text-underline-offset: 0.4em;
}
.unfold {
  grid-column: 1 / -1;
  justify-self: center;
  margin-bottom: 0.35rem;
}
.stacked .pair {
  display: flex;
  flex-direction: column;
}
.stacked .cell {
  display: block;
}
.stacked .cell + .cell {
  border-inline-start: 0;
  border-top: 1px solid var(--border);
}
</style>
