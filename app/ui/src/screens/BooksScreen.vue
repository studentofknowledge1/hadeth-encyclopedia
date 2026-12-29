<script setup lang="ts">
import { vEscapeClears } from "../escapeClears";
import { tabState } from "../tabs";
import { useOpened } from "../listState";
import { computed, onMounted, ref } from "vue";
import { open } from "../router";
import { filterable, filterBy } from "../arabic";
import { latest } from "../latest";
import { ar, num } from "../prefs";
import { learnPages, openBook, placeIn, placeName, recent, takeUp, textName, type Place, type Recent } from "../readingPlace";
import { guarded } from "../store";
import ChoiceBar from "./ChoiceBar.vue";
import { get, type Schemas } from "../api";

const KINDS = [
  { value: "hadith", label: "كتب الحديث", root: 2 },
  { value: "services", label: "الكتب الخدمية", root: 13 },
] as const;
/** The usual order of the kinds of hadith books; others follow in the order they come. */
const ORDER = ["الصحاح", "السنن", "المسانيد", "المصنفات", "المعاجم", "المراسيل", "الشمائل"];

const kind = tabState<(typeof KINDS)[number]["value"]>("books.kind", "hadith");
const books = ref<Schemas["BookListing"][]>([]);
const filter = tabState("books.filter", "");
const loading = ref(true);

const loads = latest();

async function load(): Promise<void> {
  const ticket = loads();
  loading.value = true;
  const rows = await guarded(() => get("/v1/book-categories/{root}/books", { root: KINDS.find((k) => k.value === kind.value)?.root ?? 2 }));
  if (!ticket()) return;
  books.value = rows ?? [];
  loading.value = false;
}

const bookList = computed(() => filterable(books.value, (b) => [b.title, b.author_short_name]));
const shown = computed(() => filterBy(bookList.value, filter.value));

const groups = computed(() => {
  const by = new Map<string, Schemas["BookListing"][]>();
  for (const b of shown.value) {
    const list = by.get(b.category_name) ?? [];
    list.push(b);
    by.set(b.category_name, list);
  }
  const rank = (c: string): number => {
    const i = ORDER.indexOf(c);
    return i < 0 ? ORDER.length : i;
  };
  return [...by.entries()].sort((a, b) => rank(a[0]) - rank(b[0])).map(([name, rows]) => ({ name, rows }));
});

function pick(value: typeof kind.value): void {
  kind.value = value;
  void load();
}

onMounted(() => {
  void load();
  void learnPages();
});

/** The book or text opened last, marked when the person comes back (listState.ts). */
const opened = useOpened<string>("books.opened");
type Listed = Pick<Schemas["BookListing"], "book_id" | "title">;
/** A book opened to be read: in its tab when it is open, at its place, or at its first text. */
function read(b: Listed): void {
  opened.note(`/book/${b.book_id}`);
  openBook({ id: b.book_id, title: b.title });
}
/** The first text of a book that has a place, looked at: the place stays. */
function fromStart(b: Listed): void {
  opened.note(`/book/${b.book_id}`);
  open(`/book/${b.book_id}`);
}
/** An item of «تابع القراءة»: its place, or its second one, which becomes its place. An item of an older version names
 *  its book by the title alone: the list of the books has its id. */
function goOn(r: Recent, second = false): void {
  const id = r.bookId ?? books.value.find((b) => b.title === r.book)?.book_id;
  opened.note(`/node/${r.id}`);
  if (id === undefined) return open(`/node/${r.id}`);
  const book = { id, title: r.book };
  if (second) takeUp(book);
  openBook(book);
}
const placed = (b: Listed): Recent | undefined => placeIn({ id: b.book_id, title: b.title });
/** «تابع القراءة: جزء ٥، صفحة ١٠٦»; a text with neither a page nor a number is told by the pointer alone. */
const goingOn = (p: Place): string => ["تابع القراءة", placeName(p)].filter(Boolean).join(": ");
</script>

<template>
  <section
    class="page"
    data-robotframework-id="books-screen"
  >
    <div class="page-head">
      <h2>كتب المتون</h2>
      <ChoiceBar
        :model-value="kind"
        :options="KINDS"
        ids="books-tab"
        aria-label="نوع الكتب"
        @update:model-value="pick"
      />
      <span class="spacer" />
      <span class="count muted">
        <b
          class="num"
          data-robotframework-id="books-count"
          :data-value="shown.length"
        >{{ num(shown.length) }}</b> كتابًا
      </span>
      <input
        v-model="filter"
        v-escape-clears
        class="field find"
        data-robotframework-id="books-filter"
        placeholder="ابحث باسم الكتاب أو المؤلف"
        aria-label="ابحث باسم الكتاب أو المؤلف"
      >
    </div>
    <section
      v-if="recent.items.length && filter.trim() === ''"
      class="continue"
      data-robotframework-id="books-recent"
    >
      <h3>تابع القراءة</h3>
      <div class="row">
        <div
          v-for="r in recent.items.slice(0, 4)"
          :key="r.bookId ?? r.book"
          class="card item"
          :class="{ opened: opened.is('/node/' + r.id) }"
        >
          <a
            :href="'#/node/' + r.id"
            class="main"
            :title="textName(r)"
            data-robotframework-id="books-recent-item"
            @click.prevent="goOn(r)"
          >
            <span class="t">{{ r.book }}</span>
            <span
              class="at cut-end"
              data-robotframework-id="books-recent-place"
            >{{ placeName(r) || r.title }}</span>
          </a>
          <a
            v-if="r.also"
            :href="'#/node/' + r.also.id"
            class="also cut-end"
            :title="`${textName(r.also)}\nقرأت من هنا بعد أن فتحته من بحث أو مرجع: تابع منه`"
            data-robotframework-id="books-recent-also"
            @click.prevent="goOn(r, true)"
          >وقرأت أيضًا: {{ placeName(r.also) || r.also.title }}</a>
        </div>
      </div>
    </section>
    <div
      v-if="!loading && shown.length === 0"
      class="empty"
    >
      <i class="pi pi-inbox" />
      لا كتب مطابقة.
    </div>
    <div
      class="list"
      data-robotframework-id="books-table"
    >
      <section
        v-for="g in groups"
        :key="g.name"
      >
        <h3>
          {{ g.name }}
          <span class="chip num">{{ num(g.rows.length) }}</span>
        </h3>
        <div class="grid">
          <div
            v-for="b in g.rows"
            :key="b.book_id"
            class="slot"
          >
            <a
              :href="'#/book/' + b.book_id"
              class="book card"
              :class="{ opened: opened.is('/book/' + b.book_id) }"
              :data-robotframework-id="'book-' + b.book_id"
              @click.prevent="read(b)"
            >
              <span class="title">{{ b.title }}</span>
              <span class="by muted">
                <span :data-card-of="b.compiler_id ?? undefined">{{ b.author_short_name }}</span>
                <template v-if="b.author_death_year"> · ت {{ ar(b.author_death_year) }} هـ</template>
              </span>
              <span
                v-if="placed(b)"
                class="by place"
                :title="textName(placed(b)!)"
                :data-robotframework-id="`book-${b.book_id}-place`"
              >{{ goingOn(placed(b)!) }}</span>
            </a>
            <a
              v-if="placed(b)"
              :href="'#/book/' + b.book_id"
              class="start"
              title="افتح الكتاب من أوله، وموضع قراءتك باقٍ"
              :data-robotframework-id="`book-${b.book_id}-start`"
              @click.prevent="fromStart(b)"
            >من أوله</a>
          </div>
        </div>
      </section>
    </div>
  </section>
</template>

<style scoped>
.find {
  min-width: 18rem;
}
.continue h3 {
  font-size: 1.1rem;
  margin: 0.4rem 0 0.7rem;
}
.continue .row {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr));
  gap: 0.75rem;
}
.item {
  display: flex;
  flex-direction: column;
  padding: 0.7rem 1rem;
  color: var(--text);
  border-inline-start: 4px solid var(--accent);
}
.item:hover {
  border-color: var(--accent);
}
.item .main {
  display: flex;
  flex-direction: column;
  min-width: 0;
  color: inherit;
}
.item .main:hover {
  text-decoration: none;
}
.item .also,
.start {
  color: var(--muted);
  font-size: 0.88rem;
}
.item .also {
  align-self: start;
  max-width: 100%;
}
.item .also:hover,
.start:hover {
  color: var(--accent);
}
.slot {
  position: relative;
  display: grid;
  /* the card is as wide as its place in the grid, never as its longest line */
  grid-template-columns: minmax(0, 1fr);
}
.start {
  position: absolute;
  inset-block-end: 0.85rem;
  inset-inline-end: 1rem;
}
.place {
  /* the room of «من أوله» beside it: a place too long for the rest goes on to a second line */
  padding-inline-end: 4rem;
  color: var(--accent);
}
.item .t {
  font-family: var(--text-font);
  font-size: 1.15rem;
}
.item .at {
  color: var(--accent);
}
.list h3 {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  font-size: 1.1rem;
  margin: 1.4rem 0 0.7rem;
}
.grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr));
  gap: 0.75rem;
}
.book {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  padding: 0.85rem 1rem;
  color: var(--text);
  transition: border-color 0.12s, transform 0.12s;
}
.book:hover {
  border-color: var(--accent);
  text-decoration: none;
  transform: translateY(-1px);
}
.title {
  font-family: var(--text-font);
  font-size: 1.3rem;
  font-weight: 700;
  line-height: 1.5;
}
.by {
  font-size: 0.92rem;
}
/* a phone */
@media (max-width: 36rem) {
  .find {
    width: 100%;
    min-width: 0;
  }
}
</style>
