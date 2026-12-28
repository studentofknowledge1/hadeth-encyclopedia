<script setup lang="ts">
// The hits of the reader's search in its book (bookSearch.ts), in the reader's side panel in place of its contents:
// each with its place (part and page, its heading) and the words around the first hit, marked; a click shows it in the
// reader, in this tab, the words marked, and the result bar above the text (ResultBar.vue) goes to the next and the
// previous hit (Alt+↓, Alt+↑). The panel stays while the person moves in the book; Escape or × hides it, and the
// result bar's «النتائج» shows it again. «افتح في بحث نصي» opens the full search, with its options, in another tab.
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { post, type Schemas } from "../api";
import { contentsShown, showContents } from "../contents";
import { bookSearchOf, chooseMode, dropOption, markedBy, requestOf } from "../bookSearch";
import { somethingOpen } from "../escapeClears";
import { TEXT_PAGE_SIZE } from "../pager";
import { countedParts, NO_RESULTS, RESULTS } from "../counted";
import { ar } from "../prefs";
import { followResults } from "../results";
import { go, open } from "../router";
import { SEARCH_MODES, unusual } from "../searchOptions";
import { type Row, rowsOf } from "../hitRows";
import { shorterLine, unsignedLine } from "../marks";
import { guarded } from "../store";
import { mark, openAt } from "../searched";
import { activeTab, tabs } from "../tabs";
import { latest } from "../latest";
import ChoiceBar from "./ChoiceBar.vue";
import ListPager from "./ListPager.vue";
import OptionChips from "./OptionChips.vue";
import TierHeading from "./TierHeading.vue";
import { headingAt, severalWords, tierRuns, TIER_LABELS, type TierRun } from "../tiers";

const props = defineProps<{ book: number; current: number | null; typed: string }>();

const PAGE = TEXT_PAGE_SIZE;
const tab = activeTab().id;
const search = computed(() => bookSearchOf(tab));
const shown = computed(() => search.value?.open === true && search.value.book === props.book);
/** The panel may be folded, with the hits in it (contents.ts). */
const seen = computed(() => shown.value && contentsShown(tab));

const rows = shallowRef<Row[]>([]);
const total = ref<number | null>(null);
/** The tiers of the nearest search, none for another or for one word (tiers.ts). */
const runs = shallowRef<TierRun[]>([]);
const lead = computed(() => runs.value[0]);
/** How many, with its noun: the count, and what comes after it. */
const said = computed(() => (total.value === 0 ? [NO_RESULTS, ""] : countedParts(lead.value?.count ?? total.value ?? 0, RESULTS)));
/** The phrase, of more than one word, is nowhere in the book. */
const absent = computed(() => total.value !== null && severalWords(search.value?.text ?? "") && (total.value === 0 || (lead.value !== undefined && lead.value.tier !== "phrase")));
/** The page the rows shown are of (the one asked may still be read). */
const base = ref(0);
const heading = (i: number): TierRun | undefined => headingAt(runs.value, base.value + i, i === 0);
const busy = ref(false);
/** The hits read so far, by their place among all, for the result bar. */
let read: Record<number, number> = {};
const pages = latest();
const list = ref<HTMLElement | null>(null);

const mode = computed({
  get: () => search.value?.chosen ?? "exact",
  set: (m) => chooseMode(tab, m, props.typed),
});

/** What narrows or widens the hits besides the words: the options that are not the usual ones, kept from بحث نصي or not. */
const unusualOptions = computed(() => (search.value === undefined ? [] : unusual(search.value)));

/** Reads the page of hits the search shows; a new search starts the hits read again. */
async function load(fresh: boolean): Promise<void> {
  const s = search.value;
  if (s === undefined) return;
  const ticket = pages();
  busy.value = true;
  const offset = (s.page - 1) * PAGE;
  const found = await guarded(async () => {
    const r = await post("/v1/search", requestOf(s, offset, PAGE));
    s.unsigned = r.unsigned ?? [];
    s.searched = r.searched ?? s.searched;
    return { total: r.total, tiers: r.tiers, rows: await rowsOf(r.hits, markedBy(s)) };
  });
  if (!ticket()) return;
  busy.value = false;
  if (found === undefined) return;
  if (fresh) read = {};
  found.rows.forEach((r, i) => (read[offset + i] = r.hit.node_id));
  rows.value = found.rows;
  total.value = found.total;
  runs.value = tierRuns(found.tiers, s.searched ?? s.text);
  base.value = offset;
  mark(markedBy(s), tabs.list.find((t) => t.id === tab));
  follow(s);
}

/** This tab follows the hits: the result bar's next and previous read the pages not read yet. */
function follow(s: NonNullable<typeof search.value>): void {
  if (total.value === null) return;
  followResults(
    {
      ids: read,
      total: total.value,
      tiers: runs.value,
      size: PAGE,
      from: tab,
      place: `/book/${s.book}`,
      more: (offset) => guarded(async () => (await post("/v1/search", requestOf(s, offset, PAGE))).hits.map((h) => h.node_id)),
      seen: (at) => {
        if (search.value === s) s.page = Math.floor(at / PAGE) + 1;
      },
      back: () => {
        if (search.value !== s) return;
        s.open = true;
        showContents(tab);
      },
    },
    tab,
  );
}

// a new search reads its hits anew; another page of the same adds to the hits read
watch(
  () => [search.value?.asked, search.value?.page] as const,
  (now, before) => void load(now[0] !== before[0]),
);
onMounted(() => {
  if (search.value !== undefined) void load(true);
});

function pick(node: number): void {
  const s = search.value;
  go(`/node/${node}`);
  // the hit may be the text shown already: it goes to its words too
  if (s) openAt(markedBy(s), true);
}

function hide(): void {
  const s = search.value;
  if (s) s.open = false;
}

function onKey(e: KeyboardEvent): void {
  if (e.key !== "Escape" || !seen.value || tabs.active !== tab || e.defaultPrevented) return;
  if (somethingOpen() || document.querySelector("dialog[open]") !== null) return;
  hide();
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));

/** The hit shown in the reader brought into the list's view when the list is shown again. */
watch(seen, (now) => {
  if (now) requestAnimationFrame(() => list.value?.querySelector(".here")?.scrollIntoView({ block: "nearest" }));
});

const place = (h: Schemas["SearchHit"]): string =>
  h.page_num === null ? "" : `${h.part_num !== null ? `ج ${ar(h.part_num)} · ` : ""}ص ${ar(h.page_num)}`;
</script>

<template>
  <section
    v-if="shown && search"
    class="book-search"
    aria-label="نتائج البحث في الكتاب"
    data-robotframework-id="viewer-search-results"
  >
    <header class="top">
      <span
        v-if="busy && total === null"
        class="muted"
      >جارٍ البحث…</span>
      <span
        v-else
        class="count"
      >
        <b
          class="num"
          :data-value="lead?.count ?? total ?? 0"
          data-robotframework-id="viewer-search-total"
        >{{ said[0] }}</b>
        <span class="muted">{{ said[1] ? ` ${said[1]} ` : " " }}{{ lead ? TIER_LABELS[lead.tier] + " " : "" }}لـ «{{ search.searched ?? search.text }}»</span>
      </span>
      <button
        type="button"
        class="btn btn-icon btn-secondary btn-text"
        aria-label="أغلق النتائج"
        title="أغلق النتائج (Esc)"
        data-robotframework-id="viewer-search-close"
        @click="hide"
      >
        <i class="pi pi-times" />
      </button>
    </header>
    <ChoiceBar
      v-model="mode"
      :options="SEARCH_MODES"
      ids="viewer-search-mode"
      small
      aria-label="نوع البحث"
    />
    <div
      v-if="unusualOptions.length"
      class="chips"
    >
      <OptionChips
        :options="unusualOptions"
        ids="viewer-search-chip"
        @drop="dropOption(tab, $event, typed)"
      />
    </div>
    <p
      v-if="absent && !busy"
      class="none"
      data-robotframework-id="viewer-search-absent"
    >
      لم يرد بهذا اللفظ في هذا الكتاب
    </p>
    <p
      v-if="search.searched !== undefined && !busy"
      class="muted none"
      data-robotframework-id="viewer-search-shorter"
    >
      {{ shorterLine(search.text, search.searched) }}
    </p>
    <p
      v-if="search.unsigned.length > 0 && !busy"
      class="muted none"
      data-robotframework-id="viewer-search-unsigned"
    >
      {{ unsignedLine(search.unsigned, search.searched ?? search.text) }}
    </p>
    <p
      v-if="total === 0 && !busy"
      class="muted none"
      data-robotframework-id="viewer-search-none"
    >
      لا نتائج في هذا الكتاب. {{ mode === "root" ? "جرّب كلمة أخرى، أو كلمات أقلّ." : "جرّب الجذر." }}
    </p>
    <ol
      ref="list"
      class="hits"
      :class="{ stale: busy }"
    >
      <li
        v-for="(r, i) in rows"
        :key="r.hit.node_id"
      >
        <TierHeading
          v-if="heading(i)"
          :run="heading(i)!"
        />
        <a
          :href="'#/node/' + r.hit.node_id"
          :class="{ here: r.hit.node_id === current }"
          :aria-current="r.hit.node_id === current ? 'true' : undefined"
          data-robotframework-id="viewer-search-hit"
          @click.prevent="pick(r.hit.node_id)"
        >
          <span
            v-if="place(r.hit)"
            class="muted num where"
          >{{ place(r.hit) }}</span>
          <span
            v-if="r.hit.heading"
            class="head cut-end"
            data-digits="book"
          >{{ r.hit.heading }}</span>
          <span
            v-if="r.parts.length"
            class="snippet"
            data-digits="book"
          ><template
            v-for="(p, j) in r.parts"
            :key="j"
          ><mark v-if="p.hit">{{ p.text }}</mark><template v-else>{{ p.text }}</template></template></span>
        </a>
      </li>
    </ol>
    <ListPager
      v-model:page="search.page"
      :total="total ?? 0"
      :size="PAGE"
      :busy="busy"
      :top="list"
      label="صفحات النتائج"
      data-robotframework-id="viewer-search-pager"
    />
    <a
      class="full"
      :href="`#/search/${encodeURIComponent(search.text)}/${search.book}`"
      title="البحث النصي بخياراته كلها، في لسان آخر"
      data-robotframework-id="viewer-search-full"
      @click.prevent="open(`/search/${encodeURIComponent(search.text)}/${search.book}`)"
    >
      <i class="pi pi-external-link" />
      افتح في بحث نصي
    </a>
  </section>
</template>

<style scoped>
.book-search {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  flex: 1 1 auto;
  min-height: 0;
  overflow: auto;
  padding: 0 0.75rem 0.5rem;
}
.top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.count {
  font-size: 0.95rem;
}
.none {
  font-size: 0.9rem;
}
.hits {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
}
.hits.stale {
  opacity: 0.6;
}
/* rows out of sight are not laid out */
.hits li {
  content-visibility: auto;
  contain-intrinsic-size: auto 6rem;
}
.hits a {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  padding: 0.45rem 0.5rem;
  border-bottom: 1px solid var(--border);
  border-inline-start: 3px solid transparent;
  color: var(--text);
}
.hits a:hover,
.hits a:focus-visible {
  background: var(--surface-2);
  text-decoration: none;
}
.hits a.here {
  border-inline-start-color: var(--accent);
  background: var(--accent-soft);
}
.where {
  font-size: 0.8rem;
}
.head {
  font-family: var(--text-font);
  font-weight: 700;
  font-size: 1rem;
}
.snippet {
  font-family: var(--text-font);
  font-size: 1.02rem;
  line-height: 1.8;
  color: var(--text-2);
}
mark {
  background: var(--mark);
  color: inherit;
  border-radius: 4px;
  padding: 0 0.15em;
}
.full {
  align-self: flex-start;
  font-size: 0.9rem;
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
}
.full .pi {
  font-size: 0.8rem;
}
</style>
