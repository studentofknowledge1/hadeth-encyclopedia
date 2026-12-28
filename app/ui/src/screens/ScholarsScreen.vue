<script setup lang="ts">
import { vEscapeClears } from "../escapeClears";
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { get, type Schemas } from "../api";
import { filterable, filterBy } from "../arabic";
import { latest } from "../latest";
import { narratorNames } from "../names";
import { go, open, route } from "../router";
import { ar, num } from "../prefs";
import { guarded } from "../store";
import { refHandlers } from "../refCard";
import { tabState } from "../tabs";
import { keptFilter, toTop, useOpened } from "../listState";
import NarratorName from "./NarratorName.vue";
import NoMatch from "./NoMatch.vue";
import PillBar from "./PillBar.vue";
import ListPager from "./ListPager.vue";
import ReferenceLink from "./ReferenceLink.vue";
import { PAGE_SIZE, TEXT_PAGE_SIZE, type Pager, pageOf, usePager } from "../pager";


/** What scholars said: on the grade of hadith, on narrators, the terms of criticism (جرح وتعديل) and the sciences of hadith;
 *  each verdict and saying with where it is said, a ReferenceLink (its card on hover, the book at the passage on a
 *  click). */
const TABS = [
  { value: "judgments", label: "الحكم على الأحاديث", id: "scholars-tab-judgments" },
  { value: "critics", label: "الجرح والتعديل في الرواة", id: "scholars-tab-critics" },
  { value: "terms", label: "ألفاظ الجرح والتعديل", id: "scholars-tab-terms" },
  { value: "sciences", label: "علوم الحديث", id: "scholars-tab-sciences" },
];
/** Every list is read a page at a time (pager.ts): the cards of a scholar's verdicts or sayings 20 at a time, the
 *  scholars, the terms and the narrators of a term («ثقة» was said of 5,157) 50 at a time. A scholar's verdicts come
 *  from the server a page at a time, filtered there by the window's rule (الدارقطني has 39,006 of them); his
 *  sayings are read whole and filtered here. */
const PAGE = TEXT_PAGE_SIZE;
const TERM_PAGE = PAGE_SIZE;
/** The row filter fetches the first page of what it finds once the typing pauses. */
const PAUSE = 150;

const tab = ref(TABS.some((t) => t.value === route.value.params[0]) ? (route.value.params[0] as string) : "judgments");
watch(tab, (t) => {
  if (route.value.params[0] !== t) go("/scholars/" + t);
});
watch(
  () => route.value.params[0],
  (t) => {
    if (t !== undefined && TABS.some((x) => x.value === t)) tab.value = t;
  },
);

interface Scholar {
  id: number;
  name: string;
  count?: number;
}
const scholars = ref<Scholar[]>([]);
// the scholar or term picked, the filters and the place opened last stay when the person comes back from a hadith or
// a narrator opened in another tab (listState.ts): kept in the tab's step, read again
const scholar = tabState<Scholar | null>("scholars.scholar", null);
const listBox = ref<HTMLElement | null>(null);
const filter = keptFilter("scholars.filter", { restart: () => toTop(listBox.value) });
const rowFilter = tabState("scholars.rowFilter", "");
const opened = useOpened<string>("scholars.opened");
function openKept(path: string): void {
  opened.note(path);
  open(path);
}
/** A list is being read (the scholars of the tab, or the rows of the one chosen). */
const loadingList = ref(false);
const loadingRows = ref(false);
/** A page of cards, or of a term's narrators, is being read. */
const busy = ref(false);
/** The page of cards shown (of a scholar's verdicts or sayings), and of a term's narrators: the tab's, shown again
 *  when the person comes back to the screen. */
const cardsPage = tabState("scholars.cardsPage", 1);
const termPage = tabState("scholars.termPage", 1);
/** The page of the list of scholars or terms, the tab's too. */
const listPage = tabState("scholars.listPage", 1);

const scholarList = computed(() => filterable(scholars.value, (s) => s.name));
const shownScholars = computed(() => filterBy(scholarList.value, filter.value));
const scholarsPager = usePager(undefined, [filter, scholars]);
watch(scholarsPager.page, (p) => (listPage.value = p));

type SayRef = Schemas["SayRef"];

// judgments: hadith with the verdict of the chosen scholar, and where he said it
interface Verdict {
  hadith: number;
  judgment: number;
  text: string;
  book: string;
  number: string;
  head: string;
  refs: readonly SayRef[];
}
const verdictCards = ref<Verdict[]>([]);
/** How many verdicts of the scholar the row filter finds, as the server counts them; none while it is read. */
const verdictTotal = ref<number | null>(null);

// critics and sciences: sayings of the chosen scholar about narrators, or on the topics
interface Saying {
  id: number;
  narrator: number;
  name: string;
  text: string;
  refs: readonly SayRef[];
}
/** A saying of the list: on a narrator its id and the narrator's, read with its references a page at a time; on a
 *  topic the topic's node, narrator 0, the topic's title and the text, and its references, given with the list. */
interface SayingRow {
  id: number;
  narrator: number;
  text: string;
  refs?: readonly SayRef[];
}
const sayings = ref<SayingRow[]>([]);
const sayingCards = ref<Saying[]>([]);
const sayingList = computed(() => filterable(sayings.value, (x) => x.text));
const sayingRows = computed(() => filterBy(sayingList.value, rowFilter.value));

const rowsFound = computed(() => (tab.value === "judgments" ? (verdictTotal.value ?? 0) : sayingRows.value.length));
/** Whether the count shown is known: the verdicts' arrives with their page, the sayings' follows each letter. */
const countKnown = computed(() => !loadingRows.value && (tab.value !== "judgments" || verdictTotal.value !== null));

/** The cards of the rows: a page is read for the rows and the filter of the moment, and written only if those are
 * still the ones shown (another scholar, another letter typed, make it stale). */
const pages = latest();

const ids = (xs: readonly number[]): string => [...new Set(xs)].join(",");

/** The references of sayings on narrators, by saying (/v1/sayings gives a row per saying and critic). */
async function refsOfSayings(sayIds: readonly number[]): Promise<Map<number, readonly SayRef[]>> {
  if (sayIds.length === 0) return new Map();
  const rows = await get("/v1/sayings", { ids: ids(sayIds) });
  return new Map(rows.map((r) => [r.say_id, r.refs]));
}

type HadithVerdict = Schemas["HadithVerdict"];

/** The cards of a page of verdicts: each hadith's book, number and head, and each verdict's references. */
async function verdictPage(rows: readonly HadithVerdict[]): Promise<Verdict[]> {
  if (rows.length === 0) return [];
  const [nodes, judged] = await Promise.all([
    get("/v1/nodes/cards", { ids: ids(rows.map((v) => v.hadith_id)) }),
    get("/v1/judgments", { ids: ids(rows.map((v) => v.judgment_id)) }),
  ]);
  const by = new Map(nodes.map((n) => [n.id, n]));
  const refs = new Map(judged.map((j) => [j.id, j.refs]));
  return rows.map(({ hadith_id: hadith, judgment_id: judgment, text: said }) => {
    const text = said ?? "";
    const n = by.get(hadith);
    return {
      hadith,
      judgment,
      text,
      book: n?.book_title ?? "",
      number: n?.number?.trim() ?? "",
      head: (n?.tarf ?? "").trim(),
      refs: refs.get(judgment) ?? [],
    };
  });
}

async function sayingPage(rows: readonly SayingRow[]): Promise<Saying[]> {
  const onNarrators = rows.filter((x) => x.narrator > 0);
  const [names, refs] = await Promise.all([
    narratorNames(onNarrators.map((x) => x.narrator)),
    refsOfSayings(onNarrators.map((x) => x.id)),
  ]);
  return rows.map(({ id, narrator, text, refs: given }) => {
    const plain = text.replace(/<[^>]*>/g, "");
    // a saying on a topic of the sciences starts with the topic's title, then its text
    if (narrator === 0) {
      const [title, ...rest] = plain.split("\n");
      return { id, narrator, name: title ?? "", text: rest.join(" "), refs: given ?? [] };
    }
    return { id, narrator, name: names.get(narrator) || "#" + ar(narrator), text: plain, refs: refs.get(id) ?? [] };
  });
}

/** A page of a scholar's verdicts, with how many the row filter finds: the server pages and filters them. */
async function turnVerdicts(page: number, ticket: () => boolean): Promise<void> {
  const s = scholar.value;
  if (s === null) return;
  busy.value = true;
  const filter = rowFilter.value.trim();
  const read = await guarded(() =>
    get("/v1/judgments/scholars/{scholar}/verdicts", {
      scholar: s.id,
      offset: (page - 1) * PAGE,
      limit: PAGE,
      ...(filter === "" ? {} : { filter }),
    }),
  );
  if (!ticket()) return;
  loadingRows.value = false;
  if (read === undefined) {
    busy.value = false;
    return;
  }
  verdictTotal.value = read.total;
  const cards = await guarded(() => verdictPage(read.verdicts));
  if (!ticket()) return;
  verdictCards.value = cards ?? [];
  busy.value = false;
}

/** A page of cards (the first for another scholar or filter). */
async function turnCards(page = 1): Promise<void> {
  const ticket = pages();
  cardsPage.value = page;
  if (tab.value === "judgments") return turnVerdicts(page, ticket);
  const from = (page - 1) * PAGE;
  const next = sayingRows.value.slice(from, from + PAGE);
  if (next.length === 0) {
    sayingCards.value = [];
    busy.value = false;
    return;
  }
  busy.value = true;
  const cards = await guarded(() => sayingPage(next));
  if (!ticket()) return;
  if (cards !== undefined) sayingCards.value = cards;
  busy.value = false;
}

// terms
interface Term {
  id: number;
  text: string;
}
const terms = ref<Term[]>([]);
const term = tabState<Term | null>("scholars.term", null);
/** A saying that gave a narrator the term, as its row shows it: its critics, its words and where it is quoted. */
interface TermSaying {
  id: number;
  critics: { id: number | null; name: string }[];
  text: string;
  refs: readonly SayRef[];
}
/** The narrators a term was said of, each with the sayings that did; their names and sayings a page at a time. */
const termCounts = ref<[number, number[]][]>([]);
const termNarrators = ref<{ id: number; name: string; sayings: TermSaying[] }[]>([]);
const termList = computed(() => filterable(terms.value, (t) => t.text));
const shownTerms = computed(() => filterBy(termList.value, filter.value));
const termsPager = usePager(undefined, [filter, terms]);
watch(termsPager.page, (p) => (listPage.value = p));

/** The list's page kept, once the list is drawn again (its pager goes back to the first when the list arrives). */
async function listPageAgain(pager: Pager, page: number): Promise<void> {
  await nextTick();
  pager.page.value = page;
}

const picks = latest();

/** A scholar picked; `row` and `page`: the filter of his rows and the page of his cards (kept, when he is picked
 *  again as the screen is drawn anew). */
async function pickScholar(s: Scholar, row = "", page = 1): Promise<void> {
  const ticket = picks();
  pages();
  scholar.value = s;
  rowFilter.value = row;
  verdictTotal.value = null;
  sayings.value = [];
  verdictCards.value = [];
  sayingCards.value = [];
  busy.value = false;
  loadingRows.value = true;
  const t = tab.value;
  if (t === "judgments") {
    // the first page and the count come together; the rows are loaded once they are here
    await turnCards(page);
    return;
  }
  if (t === "sciences") {
    const rows = await guarded(async () => {
      const topics = await get("/v1/topics/scholars/{scholar}", { scholar: s.id });
      const said = await Promise.all(topics.map((t) => get("/v1/topics/{topic}/sayings", { topic: t.topic_node_id, scholar: s.id })));
      return topics.flatMap((t, i): SayingRow[] =>
        (said[i] ?? []).map((x) => ({
          id: t.topic_node_id,
          narrator: 0,
          text: `${(t.text ?? "").trim()}\n${x.text ?? ""}`,
          refs: x.refs,
        })),
      );
    });
    if (!ticket()) return;
    sayings.value = rows ?? [];
  } else {
    const rows = await guarded(() => get("/v1/critics/scholars/{scholar}/sayings", { scholar: s.id }));
    if (!ticket()) return;
    sayings.value = rows?.map((x) => ({ id: x.id, narrator: x.narrator_id, text: x.text ?? "" })) ?? [];
  }
  loadingRows.value = false;
  await turnCards(page);
}

/** A page of a term's narrators, their names and the sayings that gave them the term read for that page. */
async function turnTermNarrators(page = 1): Promise<void> {
  const ticket = pages();
  termPage.value = page;
  const next = termCounts.value.slice((page - 1) * TERM_PAGE, page * TERM_PAGE);
  if (next.length === 0) return;
  busy.value = true;
  const read = await guarded(async () => {
    const sayIds = next.flatMap(([, says]) => says);
    return Promise.all([
      narratorNames(next.map(([id]) => id)),
      sayIds.length === 0 ? Promise.resolve([]) : get("/v1/sayings", { ids: ids(sayIds) }),
    ]);
  });
  if (!ticket()) return;
  busy.value = false;
  if (read === undefined) return;
  const [names, rows] = read;
  // a row per saying and critic: the critics' names of a saying together, in their rows' order
  const said = new Map<number, TermSaying>();
  for (const r of rows) {
    const name = (r.critic_name ?? "").trim();
    const s = said.get(r.say_id);
    const his = name === "" ? [] : [{ id: r.scholar_id, name }];
    if (s === undefined) {
      said.set(r.say_id, { id: r.say_id, critics: his, text: (r.text ?? "").replace(/<[^>]*>/g, ""), refs: r.refs });
    } else if (!s.critics.some((c) => c.name === name)) {
      s.critics.push(...his);
    }
  }
  termNarrators.value = next.map(([id, says]) => ({
    id,
    name: names.get(id) || "#" + ar(id),
    sayings: says.flatMap((x) => said.get(x) ?? []),
  }));
}

async function pickTerm(t: Term, page = 1): Promise<void> {
  const ticket = picks();
  pages();
  term.value = t;
  termCounts.value = [];
  termNarrators.value = [];
  loadingRows.value = true;
  const pairs = await guarded(() => get("/v1/jarh-terms/{term}/narrators", { term: t.id }));
  if (!ticket()) return;
  loadingRows.value = false;
  const counts = new Map<number, number[]>();
  for (const { narrator_id: n, say_id: say } of pairs ?? []) {
    const says = counts.get(n) ?? [];
    if (say !== null && !says.includes(say)) says.push(say);
    counts.set(n, says);
  }
  termCounts.value = [...counts];
  await turnTermNarrators(page);
}

let pause: ReturnType<typeof setTimeout> | undefined;
watch(rowFilter, () => {
  // the sayings' count follows each letter, the verdicts' comes with their page; the cards are read when the typing
  // pauses
  pages();
  if (tab.value === "judgments") verdictTotal.value = null;
  verdictCards.value = [];
  sayingCards.value = [];
  cardsPage.value = 1;
  clearTimeout(pause);
  pause = setTimeout(() => void turnCards(1), PAUSE);
});
onBeforeUnmount(() => clearTimeout(pause));

let drawn = false;
watch(
  tab,
  async (t) => {
    const ticket = picks();
    pages();
    // drawn anew (the person back from another tab, or by Back): the scholar or term kept is picked again
    const again = drawn ? null : {
      scholar: scholar.value, term: term.value, row: rowFilter.value, cards: cardsPage.value, terms: termPage.value, list: listPage.value,
    };
    drawn = true;
    if (again === null) {
      scholar.value = null;
      term.value = null;
      filter.value = "";
      rowFilter.value = "";
    }
    if (t === "terms") {
      if (terms.value.length === 0) {
        loadingList.value = true;
        const rows = await guarded(() => get("/v1/jarh-terms"));
        if (!ticket()) return;
        terms.value = (rows ?? []).map((x) => ({ id: x.id, text: x.text ?? "" }));
        loadingList.value = false;
      }
      if (again) await listPageAgain(termsPager, again.list);
      if (again?.term) await pickTerm(again.term, again.terms);
      return;
    }
    scholars.value = [];
    loadingList.value = true;
    const list = await guarded(async (): Promise<Scholar[]> => {
      if (t === "judgments") {
        return (await get("/v1/judgments/scholars")).map((s) => ({ id: s.id, name: s.name ?? "" }));
      }
      if (t === "sciences") {
        const rows = await get("/v1/topics/scholars");
        const names = await narratorNames(rows.map((r) => r.scholar_id));
        return rows.map((r) => ({ id: r.scholar_id, name: names.get(r.scholar_id) || "#" + ar(r.scholar_id), count: r.sayings }));
      }
      return (await get("/v1/critics/scholars")).map((x) => ({ id: x.scholar_id, name: x.name ?? "", count: x.sayings }));
    });
    if (!ticket()) return;
    scholars.value = list ?? [];
    loadingList.value = false;
    if (again) await listPageAgain(scholarsPager, again.list);
    if (again?.scholar) await pickScholar(again.scholar, again.row, again.cards);
  },
  { immediate: true },
);
</script>

<template>
  <section
    class="page"
    data-robotframework-id="scholars-screen"
  >
    <div class="page-head">
      <h2>أقوال العلماء</h2>
    </div>
    <PillBar
      v-model="tab"
      :items="TABS"
    />

    <div
      v-if="tab !== 'terms'"
      class="split"
    >
      <aside
        class="side card"
        data-card-beside
      >
        <input
          v-model="filter"
          v-escape-clears
          class="field find"
          placeholder="ابحث باسم العالم…"
          aria-label="ابحث باسم العالم"
          data-robotframework-id="scholars-filter"
        >
        <ul
          ref="listBox"
          class="names"
          data-robotframework-id="scholars-list"
        >
          <li
            v-for="s in pageOf(shownScholars, scholarsPager)"
            :key="s.id"
          >
            <a
              href="#"
              :class="{ on: scholar?.id === s.id }"
              :data-card-of="s.id"
              data-robotframework-id="scholars-row"
              @click.prevent="pickScholar(s)"
            >
              <span>{{ s.name }}</span>
              <span
                v-if="s.count"
                class="n num"
              >{{ num(s.count) }}</span>
            </a>
          </li>
          <li
            v-if="loadingList"
            class="muted cut"
          >
            <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
          </li>
          <NoMatch
            v-if="!loadingList && filter.trim() !== '' && shownScholars.length === 0"
            tag="li"
            :query="filter"
          />
        </ul>
        <ListPager
          v-model:page="scholarsPager.page.value"
          :total="shownScholars.length"
          label="صفحات العلماء"
          data-robotframework-id="scholars-list-pager"
        />
      </aside>
      <div class="main">
        <p
          v-if="!scholar"
          class="empty"
        >
          <i class="pi pi-users" />
          اختر عالمًا لترى {{ tab === "judgments" ? "الأحاديث التي حكم عليها وحكمه" : tab === "sciences" ? "ما قاله في علوم الحديث" : "ما قاله في الرواة" }}.
        </p>
        <template v-else>
          <div class="bar">
            <h3>
              <NarratorName
                :id="scholar.id"
                :name="scholar.name"
                speaker
                data-robotframework-id="scholars-scholar"
              />
            </h3>
            <input
              v-model="rowFilter"
              class="field sub"
              :placeholder="tab === 'judgments' ? 'ابحث في الأحكام (صحيح، ضعيف…)' : 'ابحث في الأقوال'"
              aria-label="ابحث في القائمة"
              data-robotframework-id="scholars-row-filter"
            >
            <span class="muted">
              <b
                class="num"
                data-robotframework-id="scholars-total"
                :data-value="countKnown ? rowsFound : undefined"
              >{{ countKnown ? num(rowsFound) : "…" }}</b>
              {{ tab === "judgments" ? "حكمًا" : "قولًا" }}
            </span>
          </div>
          <p
            v-if="loadingRows"
            class="muted"
          >
            <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
          </p>
          <ol v-if="tab === 'judgments'">
            <li
              v-for="(v, i) in verdictCards"
              :key="v.hadith + '-' + v.judgment + '-' + i"
            >
              <article
                class="card row verdict-row"
                :class="{ opened: opened.is('/node/' + v.hadith) }"
                data-robotframework-id="scholars-item"
                :data-hadith="v.hadith"
                :data-judgment="v.judgment"
              >
                <a
                  class="hit"
                  :href="'#/node/' + v.hadith"
                  data-robotframework-id="scholars-hadith"
                  v-bind="refHandlers({ node: v.hadith, links: [], book: v.book || null, part: null, page: null, number: v.number || null, large: true })"
                  @click.prevent="openKept('/node/' + v.hadith)"
                >
                  <span class="verdict">{{ v.text }}</span>
                  <span class="meta"><span class="chip">{{ v.book }}</span> <span
                    v-if="v.number"
                    class="muted num"
                  >حديث {{ ar(v.number) }}</span></span>
                  <span
                    class="head"
                    data-digits="book"
                  >{{ v.head }}</span>
                </a>
                <ul
                  v-if="v.refs.length > 0"
                  class="refs"
                >
                  <li
                    v-for="r in v.refs"
                    :key="r.node_id"
                  >
                    <ReferenceLink
                      :node="r.node_id"
                      :links="r.link_ids"
                      :book="r.book_title"
                      :part="r.part"
                      :page="r.page"
                      :number="r.hadith_number"
                      data-robotframework-id="scholars-ref"
                    />
                  </li>
                </ul>
              </article>
            </li>
          </ol>
          <ol v-else>
            <li
              v-for="(s, i) in sayingCards"
              :key="s.id + '-' + s.narrator + '-' + i"
            >
              <article
                class="card row"
                :class="{ opened: s.narrator > 0 && opened.is('/narrator/' + s.narrator) }"
                data-robotframework-id="scholars-item"
              >
                <NarratorName
                  v-if="s.narrator > 0"
                  :id="s.narrator"
                  :name="s.name"
                  class="who"
                  data-robotframework-id="scholars-narrator"
                  @open="openKept('/narrator/' + s.narrator)"
                />
                <b
                  v-else
                  class="who"
                >{{ s.name }}</b>
                <span class="say">{{ s.text }}</span>
                <ul
                  v-if="s.refs.length > 0"
                  class="refs"
                >
                  <li
                    v-for="r in s.refs"
                    :key="r.node_id"
                  >
                    <ReferenceLink
                      :node="r.node_id"
                      :links="r.link_ids"
                      :book="r.book_title"
                      :part="r.part"
                      :page="r.page"
                      :number="r.hadith_number"
                      data-robotframework-id="scholars-ref"
                    />
                  </li>
                </ul>
              </article>
            </li>
          </ol>
          <ListPager
            :page="cardsPage"
            :total="countKnown ? rowsFound : 0"
            :size="PAGE"
            :busy="busy"
            :label="tab === 'judgments' ? 'صفحات الأحكام' : 'صفحات الأقوال'"
            data-robotframework-id="scholars-pager"
            @update:page="(p: number) => turnCards(p)"
          />
        </template>
      </div>
    </div>

    <div
      v-else
      class="split"
    >
      <aside class="side card">
        <input
          v-model="filter"
          v-escape-clears
          class="field find"
          placeholder="ابحث في الألفاظ…"
          aria-label="ابحث في الألفاظ"
          data-robotframework-id="scholars-filter"
        >
        <ul
          ref="listBox"
          class="names"
          data-robotframework-id="scholars-list"
        >
          <li
            v-for="t in pageOf(shownTerms, termsPager)"
            :key="t.id"
          >
            <a
              href="#"
              :class="{ on: term?.id === t.id }"
              data-robotframework-id="scholars-row"
              @click.prevent="pickTerm(t)"
            >{{ t.text }}</a>
          </li>
          <li
            v-if="loadingList"
            class="muted cut"
          >
            <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
          </li>
          <NoMatch
            v-if="!loadingList && filter.trim() !== '' && shownTerms.length === 0"
            tag="li"
            :query="filter"
          />
        </ul>
        <ListPager
          v-model:page="termsPager.page.value"
          :total="shownTerms.length"
          label="صفحات الألفاظ"
          data-robotframework-id="scholars-list-pager"
        />
      </aside>
      <div class="main">
        <p
          v-if="!term"
          class="empty"
        >
          <i class="pi pi-tags" />
          اختر لفظًا (ثقة، ضعيف، متروك…) لترى الرواة الذين قيلت فيهم.
        </p>
        <template v-else>
          <h3>{{ term.text }}</h3>
          <p class="muted">
            <b
              class="num"
              data-robotframework-id="scholars-total"
              :data-value="termCounts.length"
            >{{ loadingRows ? "…" : num(termCounts.length) }}</b> راويًا
          </p>
          <ul class="people">
            <li
              v-for="n in termNarrators"
              :key="n.id"
              :class="{ opened: opened.is('/narrator/' + n.id) }"
            >
              <div class="person">
                <NarratorName
                  :id="n.id"
                  :name="n.name"
                  data-robotframework-id="scholars-item"
                  @open="openKept('/narrator/' + n.id)"
                />
                <span
                  class="chip num"
                  title="الأقوال التي قيل فيها هذا اللفظ"
                >{{ num(n.sayings.length) }}</span>
              </div>
              <ul
                v-if="n.sayings.length > 0"
                class="term-says"
              >
                <li
                  v-for="x in n.sayings"
                  :key="x.id"
                  data-robotframework-id="scholars-term-saying"
                  :data-say="x.id"
                >
                  <b v-if="x.critics.length > 0"><template
                    v-for="(c, i) in x.critics"
                    :key="c.name"
                  >{{ i > 0 ? "، " : "" }}<NarratorName
                    :id="c.id"
                    :name="c.name"
                    speaker
                    data-robotframework-id="scholars-critic"
                    @open="(id) => openKept('/narrator/' + id)"
                  /></template>:</b>
                  <span class="term-text">{{ x.text }}</span>
                  <ReferenceLink
                    v-for="r in x.refs"
                    :key="r.node_id"
                    :node="r.node_id"
                    :links="r.link_ids"
                    :book="r.book_title"
                    :part="r.part"
                    :page="r.page"
                    :number="r.hadith_number"
                    data-robotframework-id="scholars-ref"
                  />
                </li>
              </ul>
            </li>
          </ul>
          <ListPager
            :page="termPage"
            :total="termCounts.length"
            :busy="busy"
            label="صفحات الرواة"
            data-robotframework-id="scholars-pager"
            @update:page="(p: number) => turnTermNarrators(p)"
          />
        </template>
      </div>
    </div>
  </section>
</template>

<style scoped>
.side {
  padding: 0.7rem;
  position: sticky;
  top: 0;
}
.find {
  width: 100%;
}
.names {
  list-style: none;
  margin: 0.6rem 0 0;
  padding: 0;
  max-height: calc(100vh - 21rem);
  overflow-y: auto;
}
.names > li {
  content-visibility: auto;
  contain-intrinsic-size: auto 2.3rem;
}
.names a {
  display: flex;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.4rem 0.6rem;
  border-radius: 6px;
  color: var(--text);
}
.names a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
.names a.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
.n {
  font-size: 0.8rem;
  color: var(--muted);
}
.cut {
  padding: 0.5rem;
  font-size: 0.9rem;
}
.main {
  min-width: 0;
}
.bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.8rem;
  margin-bottom: 0.8rem;
}
.bar h3,
.main > h3 {
  font-family: var(--text-font);
  font-size: 1.5rem;
}
.sub {
  min-width: 16rem;
}
ol {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}
.row {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  padding: 0.7rem 1rem;
  color: var(--text);
}
.hit {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  color: var(--text);
}
.hit:hover {
  text-decoration: none;
}
.verdict-row:has(.hit:hover) {
  border-color: var(--accent);
}
.refs {
  display: flex;
  flex-wrap: wrap;
  gap: 0.2rem 1.1rem;
  list-style: none;
  margin: 0.1rem 0 0;
  padding: 0;
  font-size: 0.88rem;
}
.verdict {
  font-weight: 700;
  color: var(--accent);
}
.meta {
  font-size: 0.9rem;
}
.head {
  font-family: var(--text-font);
  font-size: 1.15rem;
}
.who {
  font-weight: 700;
}
.say {
  font-family: var(--text-font);
  font-size: 1.15rem;
  line-height: 1.95;
}
.people {
  list-style: none;
  margin: 0;
  padding: 0;
}
.people > li {
  padding: 0.45rem 0.2rem;
  border-bottom: 1px solid var(--border);
}
.person {
  display: flex;
  align-items: center;
  gap: 0.8rem;
}
.person > a {
  flex: 1;
}
.term-says {
  list-style: none;
  margin: 0.2rem 0 0;
  padding: 0;
  padding-inline-start: 1rem;
  font-size: 0.92rem;
}
.term-says > li {
  padding: 0.1rem 0;
}
.term-says b {
  font-weight: 600;
  margin-inline-end: 0.3rem;
}
.term-text {
  font-family: var(--text-font);
  font-size: 1.05rem;
  margin-inline-end: 0.6rem;
}
.term-says .reflink {
  font-size: 0.85rem;
  margin-inline-end: 0.8rem;
}
</style>
