<script setup lang="ts">
import { vEscapeClears } from "../escapeClears";
import { tabState } from "../tabs";
import { keptFilter, toTop, useOpened } from "../listState";
import BookPicker from "./BookPicker.vue";
import OptionPicker from "./OptionPicker.vue";
import { computed, onMounted, ref, shallowRef, watch } from "vue";
import { get, type Schemas } from "../api";
import { filterable, filterBy } from "../arabic";
import { latest } from "../latest";
import { narratorNames } from "../names";
import { open } from "../router";
import { num } from "../prefs";
import { guarded } from "../store";
import ChoiceBar from "./ChoiceBar.vue";
import CounterpartList from "./CounterpartList.vue";
import NodeList from "./NodeList.vue";
import NarratorName from "./NarratorName.vue";
import NoMatch from "./NoMatch.vue";
import PillBar from "./PillBar.vue";
import ListPager from "./ListPager.vue";
import { pageOf, usePager } from "../pager";

/** Comparing books: what a book has in common with others (متفق) or alone (زوائد), and the narrators of books. */
const TABS = [
  { value: "agreed", label: "متفق وزوائد المصنفات", id: "compare-tab-agreed" },
  { value: "narrators", label: "رواة الكتب", id: "compare-tab-narrators" },
  { value: "extra", label: "زوائد الرواة عن المصنفين", id: "compare-tab-extra" },
];
const MODES = [
  { value: "agreed", label: "متفق: ما اشترك فيه" },
  { value: "additions", label: "زوائد: ما انفرد به" },
] as const;

const tab = tabState("compare.tab", "agreed");
const books = ref<Schemas["BookListing"][]>([]);
const book = tabState<number | null>("compare.book", null);
const others = tabState<number[]>("compare.others", []);
const mode = tabState<"agreed" | "additions">("compare.mode", "agreed");
/** The page of the hadiths read. */
const page = tabState("compare.page", 1);
/** What was compared, and the hadiths found: null before the books are chosen. */
const found = shallowRef<{ ids: number[]; mode: typeof mode.value; book: Titled; others: Titled[] } | null>(null);
const comparing = ref(false);

interface Titled {
  book_id: number;
  title: string;
}
const others_ok = computed(() => others.value.filter((b) => b !== book.value));
const otherBooks = computed(() => books.value.filter((b) => b.book_id !== book.value));

function all(): void {
  others.value = books.value.map((b) => b.book_id).filter((b) => b !== book.value);
}

const comparisons = latest();

/** The books chosen are compared at once, without a button (25 ms for the two Sahihs, 80 for
 *  the largest book against six). */
async function compare(): Promise<void> {
  const ticket = comparisons();
  const own = books.value.find((b) => b.book_id === book.value);
  const beside = otherBooks.value.filter((b) => others.value.includes(b.book_id));
  if (own === undefined || beside.length === 0) {
    found.value = null;
    comparing.value = false;
    return;
  }
  const show = mode.value;
  comparing.value = true;
  const ids = await guarded(() => get("/v1/books/{book}/compare", { book: own.book_id, with: beside.map((b) => b.book_id).join(","), show, texts_only: true }));
  if (!ticket()) return;
  comparing.value = false;
  found.value = ids === undefined ? null : { ids, mode: show, book: own, others: beside };
}
/** Another question starts from its first page; the one the person comes back to is at theirs. */
watch([book, others, mode], () => {
  page.value = 1;
  void compare();
});

/** The comparison asked most, one click away: صحيح البخاري with صحيح مسلم. */
const sahihs = computed(() => ["صحيح البخاري", "صحيح مسلم"].flatMap((t) => books.value.find((b) => b.title === t)?.book_id ?? []));
function compareSahihs(): void {
  book.value = sahihs.value[0] ?? null;
  others.value = sahihs.value.slice(1);
}
/** «صحيح مسلم», «صحيح مسلم وسنن أبي داود», «الكتب المختارة (٧)». */
const besideText = computed(() => {
  const titles = found.value?.others.map((b) => b.title) ?? [];
  return titles.length > 3 ? `الكتب المختارة (${num(titles.length)})` : titles.join(" و");
});

// narrators of the chosen books
// the books chosen, the narrators asked and their filter stay when the person comes back from a narrator opened in
// another tab (listState.ts); the narrators are read again
const chosen = tabState<number[]>("compare.chosen", []);
const people = ref<{ id: number; name: string }[]>([]);
const peopleAsked = tabState("compare.peopleAsked", false);
const peopleBusy = ref(false);
const peopleBox = ref<HTMLElement | null>(null);
const filter = keptFilter("compare.peopleFilter", { restart: () => toTop(peopleBox.value) });
/** The narrator opened last from a list of the screen, marked when the person comes back. */
const opened = useOpened<number>("compare.opened");
function openNarrator(id: number): void {
  opened.note(id);
  open("/narrator/" + id);
}
const peopleList = computed(() => filterable(people.value, (p) => p.name));
const shownPeople = computed(() => filterBy(peopleList.value, filter.value));
/** The narrators are read a page at a time (pager.ts): another filter or another list starts again from the first. */
const peoplePager = usePager(undefined, [filter, people]);
const byName = new Intl.Collator("ar");
const peopleLoads = latest();

async function narrators(): Promise<void> {
  const ticket = peopleLoads();
  if (chosen.value.length === 0) {
    peopleAsked.value = peopleBusy.value = false;
    people.value = [];
    return;
  }
  peopleBusy.value = true;
  const rows = await guarded(async () => {
    const found = await get("/v1/narrators/in-books", { books: chosen.value.join(",") });
    const names = await narratorNames(found);
    return found.map((id) => ({ id, name: names.get(id) ?? "" })).sort((a, b) => byName.compare(a.name, b.name));
  });
  if (!ticket()) return;
  people.value = rows ?? [];
  peopleAsked.value = true;
  peopleBusy.value = false;
}

/** As the hadiths are compared: at once when a book is chosen. */
watch(chosen, () => void narrators());

// narrators who added to a book's text (the compiler's students who passed it on)
const extra = ref<{ book: number; title: string; narrator: number; name: string; count: number }[]>([]);
const extraLoading = ref(false);

async function loadExtra(): Promise<void> {
  extraLoading.value = true;
  const rows = (await guarded(() => get("/v1/views/{name}", { name: "HadithBooksExtraRwah", limit: 500 })))?.rows ?? [];
  // the view's columns: the book, its title, the narrator, his name, how many he added
  extra.value = rows.map((r) => {
    const [book, title, narrator, name, count] = r as [number, string, number, string, number];
    return { book, title, narrator, name, count };
  });
  extraLoading.value = false;
}

watch(tab, (t) => {
  if (t === "extra" && extra.value.length === 0) void loadExtra();
});

onMounted(async () => {
  if (peopleAsked.value) void narrators();
  books.value = (await guarded(() => get("/v1/book-categories/{root}/books", { root: 2 }))) ?? [];
  if (found.value === null) void compare();
});
</script>

<template>
  <section
    class="page"
    data-robotframework-id="compare-screen"
  >
    <div class="page-head">
      <h2>مقارنة المصنفات</h2>
    </div>
    <PillBar
      v-model="tab"
      :items="TABS"
    />

    <div v-if="tab === 'agreed'">
      <div class="box card">
        <ChoiceBar
          v-model="mode"
          :options="MODES"
          ids="compare-mode"
          aria-label="نوع المقارنة"
          data-robotframework-id="compare-mode"
        />
        <label>
          <span class="muted">أحاديث الكتاب</span>
          <OptionPicker
            v-model="book"
            :options="books.map((b) => ({ value: b.book_id, label: b.title }))"
            label="أحاديث الكتاب"
            placeholder="اختر الكتاب"
            ids="compare-book"
          />
        </label>
        <label>
          <span class="muted">على الكتب</span>
          <span class="line">
            <BookPicker
              v-model="others"
              :options="otherBooks"
              placeholder="اختر الكتب"
              class="grow"
              data-robotframework-id="compare-others"
            />
            <button
              type="button"
              class="btn btn-secondary btn-outlined"
              data-robotframework-id="compare-all"
              @click="all"
            >
              الكل
            </button>
          </span>
        </label>
      </div>
      <p
        v-if="book === null || others_ok.length === 0"
        class="muted hint"
      >
        اختر كتابًا وكتابًا واحدًا على الأقل، فيُعرض كل حديث وبجانبه نظيره.
        <button
          v-if="sahihs.length === 2"
          type="button"
          class="btn btn-small btn-outlined"
          data-robotframework-id="compare-sahihs"
          @click="compareSahihs"
        >
          <i class="pi pi-clone" /> صحيح البخاري مع صحيح مسلم
        </button>
      </p>
      <p
        v-else-if="comparing && found === null"
        class="muted hint"
      >
        <i class="pi pi-spin pi-spinner" /> جارٍ المقارنة…
      </p>
      <div
        v-if="found"
        class="result"
        :aria-busy="comparing"
      >
        <p class="summary">
          <b
            class="num"
            data-robotframework-id="compare-total"
            :data-value="found.ids.length"
          >{{ found.mode === "agreed" && found.ids.length === 0 ? "لا حديث" : num(found.ids.length) }}</b>
          <span
            v-if="found.mode === 'agreed' && found.ids.length === 0"
            class="muted"
            data-robotframework-id="compare-summary"
          > من أحاديث {{ found.book.title }} في {{ besideText }} جميعًا: المتفق ما اشترك فيه كل كتاب منها، فاختر كتبًا أقل.</span>
          <span
            v-else-if="found.mode === 'agreed'"
            class="muted"
            data-robotframework-id="compare-summary"
          > حديثًا من {{ found.book.title }} في {{ besideText }} أيضًا، وبجانب كل حديث أقرب متونه إليه. ما تحته <span class="differs">نقط</span> ليس في المتن الآخر.</span>
          <span
            v-else
            class="muted"
            data-robotframework-id="compare-summary"
          > نصًّا من {{ found.book.title }} ليس لها نظير في {{ besideText }}، فلا شيء بجانبها.</span>
        </p>
        <CounterpartList
          v-if="found.mode === 'agreed' && found.ids.length > 0"
          v-model:page="page"
          :ids="found.ids"
          :book="found.book"
          :others="found.others"
        />
        <NodeList
          v-else-if="found.mode === 'additions'"
          v-model:page="page"
          :ids="found.ids"
          one-book
          empty="لا أحاديث."
        />
      </div>
    </div>

    <div v-else-if="tab === 'extra'">
      <p class="muted">
        رواة عن المصنف لهم زوائد في الكتاب، مع عدد أحاديثها.
      </p>
      <p
        v-if="extraLoading"
        class="muted"
      >
        <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
      </p>
      <ul
        v-else
        class="people card extra"
      >
        <li
          v-for="e in extra"
          :key="e.book + '-' + e.narrator"
        >
          <NarratorName
            :id="e.narrator"
            :name="e.name"
            :class="{ opened: opened.is(e.narrator) }"
            data-robotframework-id="compare-extra"
            @open="openNarrator"
          />
          <span class="muted"> · {{ e.title }} · {{ num(e.count) }}</span>
        </li>
      </ul>
    </div>

    <div v-else>
      <div class="box card">
        <label>
          <span class="muted">كتب</span>
          <BookPicker
            v-model="chosen"
            :options="books"
            placeholder="اختر كتابًا أو أكثر"
            data-robotframework-id="compare-narrator-books"
          />
        </label>
        <i
          v-if="peopleBusy"
          class="pi pi-spin pi-spinner busy"
          role="img"
          aria-label="جارٍ التحميل"
        />
      </div>
      <div
        v-if="peopleAsked"
        class="result"
      >
        <div class="bar">
          <p class="summary">
            <b
              class="num"
              data-robotframework-id="compare-narrators-total"
              :data-value="people.length"
            >{{ num(people.length) }}</b>
            <span class="muted"> راويًا</span>
          </p>
          <input
            v-model="filter"
            v-escape-clears
            class="field"
            placeholder="ابحث في الرواة…"
            aria-label="ابحث في الرواة"
          >
        </div>
        <ul
          ref="peopleBox"
          class="people card"
        >
          <li
            v-for="p in pageOf(shownPeople, peoplePager)"
            :key="p.id"
          >
            <NarratorName
              :id="p.id"
              :name="p.name"
              :class="{ opened: opened.is(p.id) }"
              data-robotframework-id="compare-narrator"
              @open="openNarrator"
            />
          </li>
          <NoMatch
            v-if="filter.trim() !== '' && people.length > 0 && shownPeople.length === 0"
            tag="li"
            :query="filter"
          />
        </ul>
        <ListPager
          v-model:page="peoplePager.page.value"
          :total="shownPeople.length"
          label="صفحات الرواة"
          data-robotframework-id="compare-narrators-pager"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
/* as the words that differ are marked in the list (CounterpartList.vue) */
.differs {
  text-decoration: underline dotted var(--warn);
  text-decoration-thickness: 1.5px;
  text-underline-offset: 0.4em;
}
.box {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem 1.5rem;
  align-items: end;
  padding: 1rem 1.25rem;
}
.box label {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 18rem;
}
.busy {
  margin-bottom: 0.8rem;
}
.line {
  display: flex;
  gap: 0.5rem;
}
.grow {
  flex: 1;
}
.hint {
  margin: 0.8rem 0.3rem;
}
.result {
  margin-top: 1rem;
}
.summary {
  margin: 0 0 0.5rem;
  font-size: 1.05rem;
}
.bar {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 0.5rem;
}
.people {
  list-style: none;
  margin: 0;
  padding: 0.5rem 1rem;
  columns: 3 16rem;
}
.people li {
  padding: 0.25rem 0;
  break-inside: avoid;
}
/* a phone */
@media (max-width: 36rem) {
  .box label {
    width: 100%;
    min-width: 0;
  }
  .line {
    flex-wrap: wrap;
  }
}
</style>
