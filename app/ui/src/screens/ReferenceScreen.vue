<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import { get, type Schemas } from "../api";
import { go, open, route } from "../router";
import { filterable, filterNear, type Filterable } from "../arabic";
import { latest } from "../latest";
import { narratorNames } from "../names";
import { ar, num } from "../prefs";
import { guarded } from "../store";
import { openAt } from "../searched";
import type { Searched } from "../marks";
import { type Place, refHandlers } from "../refCard";
import { indexKinds, lexiconTag, type IndexKind } from "../vocabulary";
import NarratorName from "./NarratorName.vue";
import NodeList from "./NodeList.vue";
import PieceText from "./PieceText.vue";
import PillBar from "./PillBar.vue";
import ReferenceLink from "./ReferenceLink.vue";
import ReferenceTree, { type TreeItem } from "./ReferenceTree.vue";
import SectionField from "./SectionField.vue";
import SectionHits, { type SectionHit } from "./SectionHits.vue";
import ListPager from "./ListPager.vue";
import { pageOf, usePager } from "../pager";
import { tabState } from "../tabs";
import { TERMS } from "../terms";
import { keptFilter, toTop, useOpened } from "../listState";

type TextNode = Schemas["ServiceText"];

/** The reference works: lexicons, indexes (verses, people, poetry), proverbs… Its topics are a screen of
 *  their own (SubjectsScreen.vue). */
const KINDS = [
  { value: "gharib", label: "معجم الغريب", id: "reference-tab-gharib" },
  { value: "places", label: "معجم البلدان", id: "reference-tab-places" },
  { value: "indexes", label: "الفهارس", id: "reference-tab-indexes" },
  { value: "proverbs", label: "أمثال الحديث", id: "reference-tab-proverbs" },
  { value: "classes", label: "تصنيفات الرواة", id: "reference-tab-classes" },
  { value: "compound", label: "المتون المجمعة", id: "reference-tab-compound" },
  { value: "terms", label: "المصطلحات", id: "reference-tab-terms" },
  { value: "chains", label: "الأسانيد", id: "reference-tab-chains" },
  { value: "controversy", label: "المخالف", id: "reference-tab-controversy" },
];

const kind = ref(route.value.params[0] && KINDS.some((k) => k.value === route.value.params[0]) ? (route.value.params[0] as string) : "gharib");
watch(kind, (k) => {
  if (route.value.params[0] !== k) go("/reference/" + k);
});
watch(
  () => route.value.params.join("/"),
  () => {
    const k = route.value.params[0];
    if (k !== undefined && KINDS.some((x) => x.value === k)) kind.value = k;
    if (k === "indexes") void openFromRoute();
    if (k === "terms") void termFromRoute();
  },
);

// the item picked (a word, an index's item, a class of narrators), the filters and the index shown stay when
// the person comes back from a text opened in another tab, or by Back: kept in the tab's step and read again
// (listState.ts)
const picked = tabState<TreeItem | null>("reference.picked", null);
const ids = ref<number[]>([]);
const texts = ref<TextNode[]>([]);
const loading = ref(false);
/** What was picked last is what is shown: an earlier pick's answer arriving late is dropped. */
const picks = latest();

/** Picks an item and shows what `read` gives for it, unless another item was picked meanwhile. */
async function pick<T>(item: TreeItem | null, read: () => Promise<T>, write: (v: T | undefined) => void): Promise<void> {
  const ticket = picks();
  if (item !== null) picked.value = item;
  loading.value = true;
  const v = await guarded(read);
  if (!ticket()) return;
  write(v);
  loading.value = false;
}

const pickIds = (item: TreeItem, read: () => Promise<number[]>): Promise<void> => pick(item, read, (v) => (ids.value = v ?? []));
const pickChain = (item: TreeItem): Promise<void> => pickIds(item, () => get("/v1/hadith/by-chain", { narrators: (item.path ?? []).join(",") }));
const pickControversy = (item: TreeItem): Promise<void> => pickIds(item, () => get("/v1/topics/{topic}/controversy-services", { topic: item.id }));
// a term is known by its node: its row's own number is another term's («المكاتبة» gave «الوجادة»)
/** `#/reference/terms/<node>` opens a term (a word of a scholar links here, terms.ts), unless another was picked there
 *  since. */
const termTree = ref<InstanceType<typeof ReferenceTree> | null>(null);
async function termFromRoute(): Promise<void> {
  const node = Number(route.value.params[1]);
  const name = TERMS.find((t) => t.node === node)?.name;
  if (name === undefined || picked.value !== null) return;
  const found = await guarded(() => get("/v1/trees/{tree}/search", { tree: "expressions", q: name, limit: 50 }));
  await nextTick();
  const at = found?.hits.find((h) => h.item.node_id === node);
  if (at !== undefined) await termTree.value?.show(at);
}
const pickTerm = (item: TreeItem): Promise<void> => pickIds(item, () => get("/v1/topics/{topic}/hits", { topic: item.node_id ?? item.id }));

// معجم الغريب and معجم البلدان: a word's explanation and the hadiths it is in are found by its link, the number its tag
// has in the texts, not by its row's («الأب» gave «أبد»)
const LEXICON = { gharib: 1, places: 3 } as const;
/** The book the places are taken from. */
const PLACES_BOOK = 80;
/** The words an item of a lexicon stands for: itself, or for a root (link 0) its words; none for a letter (-1). */
async function wordLinks(lexicon: number, item: TreeItem): Promise<number[]> {
  const link = item.link_id ?? -1;
  if (link !== 0) return link > 0 ? [link] : [];
  const words = await get("/v1/trees/{tree}/children", { tree: `lexicon-${lexicon}` as "lexicon-1" | "lexicon-3", parent: item.id });
  return words.flatMap((w) => (w.link_id !== null && w.link_id > 0 ? [w.link_id] : []));
}
const pickLexicon = (lexicon: number, item: TreeItem): Promise<void> => {
  const tag = lexiconTag(lexicon);
  return pick(
    item,
    async () => {
      const links = await wordLinks(lexicon, item);
      const [said, places] = await Promise.all([
        Promise.all(links.map((l) => get("/v1/lexicons/{lexicon}/items/{item}/texts", { lexicon, item: l }))),
        Promise.all(links.map((l) => get("/v1/attribute-nodes", { source: "hadith", tag, value: String(l) }))),
      ]);
      return {
        texts: [...new Map(said.flat().map((t) => [t.id, t])).values()],
        ids: [...new Set(places.flat())].sort((a, b) => a - b),
      };
    },
    (v) => {
      texts.value = v?.texts ?? [];
      ids.value = v?.ids ?? [];
    },
  );
};
/** The word picked, marked in the hadiths it is in (a root's words are several: none is marked). */
const wordSearched = computed<Searched | null>(() => {
  const item = picked.value;
  if (item === null || !(kind.value === "gharib" || kind.value === "places") || (item.link_id ?? 0) <= 0) return null;
  return { label: item.label ?? "", link: { tag: lexiconTag(LEXICON[kind.value]), id: item.link_id as number } };
});
const wordHadiths = ref<HTMLElement | null>(null);

// the hadith that have a compound text (the services panel of each shows it)
const compoundIds = ref<number[]>([]);
/** Those whose text or book has what is typed; null: all of them. */
const compoundFound = ref<number[] | null>(null);
const compoundBusy = ref(false);
const compoundFilter = keptFilter("reference.compoundFilter", { carry: true });
const compoundLooks = latest();
/** The pause in the typing after which the texts are looked in (16,525 of them, a few ms once read). */
const PAUSE = 120;
let compoundPause: ReturnType<typeof setTimeout> | undefined;
watch(
  compoundFilter,
  (typed) => {
    clearTimeout(compoundPause);
    const ticket = compoundLooks();
    if (typed.trim() === "") {
      compoundFound.value = null;
      return;
    }
    if (kind.value !== "compound") return;
    compoundPause = setTimeout(() => {
      compoundBusy.value = true;
      void guarded(() => get("/v1/hadith/compound", { q: typed })).then((v) => {
        if (!ticket()) return;
        compoundBusy.value = false;
        compoundFound.value = v ?? [];
      });
    }, PAUSE);
  },
  { immediate: true },
);
/** What is typed, marked in the texts found, a part of a word too (`*`: any letters). */
const compoundSearched = computed<Searched | null>(() => {
  const typed = compoundFilter.value.trim();
  if (compoundFound.value === null || typed === "") return null;
  const text = typed.split(/\s+/).map((w) => `*${w}*`).join(" ");
  return { label: typed, words: { mode: "exact", combine: "any", misspell: true, text } };
});

// classifications of narrators (disputed hearing, mixing, concealment…): the types, and the narrators of the one picked
const classes = ref<TreeItem[]>([]);
async function classTypes(): Promise<TreeItem[]> {
  if (classes.value.length === 0) classes.value = await get("/v1/trees/{tree}/children", { tree: "relation-types", parent: 1 });
  return classes.value;
}
const classPicked = tabState<TreeItem | null>("reference.classPicked", null);
const classNarrators = ref<{ id: number; name: string; count: number }[]>([]);
const classBox = ref<HTMLElement | null>(null);
const classFilter = keptFilter("reference.classFilter", { restart: () => toTop(classBox.value) });
/** The place opened last from a list of the screen (a class's narrator, a proverb), marked when the person comes back. */
const opened = useOpened<string>("reference.opened");
function openKept(path: string): void {
  opened.note(path);
  open(path);
}
const classList = computed(() => filterable(classNarrators.value, (n) => n.name));
const classNear = computed(() => filterNear(classList.value, classFilter.value));
const shownClassNarrators = computed(() => classNear.value.items);
// the long lists (an index's items, the narrators of a class, the proverbs) are read a page at a time (pager.ts)
const classPager = usePager(undefined, [classFilter, classPicked]);

// the search over all the classes: a class by its name, and a narrator in each class he is in
type InClass = { type: TreeItem; narrator: { id: number; name: string } | null };
const classTyped = keptFilter("reference.classTyped", { carry: true });
const inClasses = ref<Filterable<InClass> | null>(null);
let classesRead: Promise<void> | null = null;
/** Every class with its narrators (7,196 rows in 13 classes), read once, when the field is first used. */
function readClasses(): Promise<void> {
  classesRead ??= (async () => {
    const lists = await guarded(async () => {
      const types = await classTypes();
      return Promise.all(types.map(async (type) => ({ type, rows: await get("/v1/relation-types/{relation_type}/narrators", { relation_type: type.node_id ?? type.id }) })));
    });
    if (lists === undefined) {
      classesRead = null;
      return;
    }
    const names = await narratorNames(lists.flatMap((l) => l.rows.map((r) => r.narrator_id)));
    const all = lists.flatMap(({ type, rows }): InClass[] => [
      { type, narrator: null },
      ...rows.map((r) => ({ type, narrator: { id: r.narrator_id, name: names.get(r.narrator_id) || "#" + ar(r.narrator_id) } })),
    ]);
    inClasses.value = filterable(all, (c) => c.narrator?.name ?? c.type.label);
  })();
  return classesRead;
}
watch(classTyped, (typed) => typed.trim() !== "" && void readClasses(), { immediate: true });
const classFoundNear = computed(() => (inClasses.value === null || classTyped.value.trim() === "" ? null : filterNear(inClasses.value, classTyped.value)));
const classFound = computed(() => classFoundNear.value?.items ?? null);
const classFoundPager = usePager(undefined, [classTyped]);
const classActive = ref(0);
watch([classTyped, classFoundPager.page], () => (classActive.value = 0));
const classShown = computed(() => pageOf(classFound.value ?? [], classFoundPager));
const classKey = (c: InClass): string => `${c.type.id}/${c.narrator?.id ?? ""}`;
const classHits = computed<SectionHit[]>(() =>
  classShown.value.map((c) => ({
    key: classKey(c),
    label: c.narrator?.name ?? c.type.label ?? "",
    narrator: c.narrator?.id,
    above: c.narrator === null ? [] : [{ label: c.type.label ?? "" }],
  })),
);
const classHitPicked = tabState<string | null>("reference.classHit", null);
function moveInClasses(by: 1 | -1): void {
  const n = classHits.value.length;
  if (n > 0) classActive.value = (classActive.value + by + n) % n;
}
/** One found is picked: its class is shown, turned to him, his row marked. */
async function pickInClasses(at: number): Promise<void> {
  const c = classShown.value[at];
  if (c === undefined) return;
  classActive.value = at;
  classHitPicked.value = classKey(c);
  classFilter.value = "";
  await pickClass(c.type);
  if (c.narrator === null || classPicked.value?.id !== c.type.id) return;
  const row = classNarrators.value.findIndex((n) => n.id === c.narrator?.id);
  if (row < 0) return;
  opened.note("/narrator/" + c.narrator.id);
  await nextTick();
  classPager.page.value = Math.floor(row / classPager.size) + 1;
  await nextTick();
  classBox.value?.querySelector(".opened")?.scrollIntoView({ block: "center" });
}

function pickClass(item: TreeItem): Promise<void> {
  classPicked.value = item;
  return pick(
    null,
    async () => {
      const rows = await get("/v1/relation-types/{relation_type}/narrators", { relation_type: item.node_id ?? item.id });
      const names = await narratorNames(rows.map((r) => r.narrator_id));
      return rows.map((r) => ({ id: r.narrator_id, name: names.get(r.narrator_id) ?? "", count: r.relations }));
    },
    (v) => (classNarrators.value = v ?? []),
  );
}

// indexes
const kinds = ref<IndexKind[]>([]);
const indexKind = tabState("reference.index", "", true);
/** The kind whose items are loaded (they are read once per kind chosen). */
const itemsKind = ref("");
const items = ref<[number, string][]>([]);
const itemsBox = ref<HTMLElement | null>(null);
const filter = keptFilter("reference.filter", { carry: true, restart: () => toTop(itemsBox.value) });
const chosen = tabState<number | null>("reference.indexItem", null);

const indexPills = computed(() => kinds.value.filter((k) => k.tag !== "").map((k) => ({ value: String(k.id), label: k.title, id: "reference-index-" + k.id })));
const itemList = computed(() => filterable(items.value, ([, t]) => t));
const itemsNear = computed(() => filterNear(itemList.value, filter.value));
const shownItems = computed(() => itemsNear.value.items);
const itemsPager = usePager(undefined, [filter, itemsKind]);

const indexLoads = latest();

/** Shows an index (its first kind when none is named), and an item of it when one is named: one loader for the
 * pills, the tab and a link from a text. */
async function showIndex(k: string, item?: number): Promise<void> {
  const ticket = indexLoads();
  if (kinds.value.length === 0) {
    const all = await guarded(indexKinds);
    if (!ticket()) return;
    kinds.value = all ?? [];
  }
  const target = k !== "" ? k : String(kinds.value.find((x) => x.tag !== "")?.id ?? "");
  if (target === "") return;
  indexKind.value = target;
  if (itemsKind.value !== target) {
    // another index: its own items, from the start (the first read of the screen keeps what the step kept)
    if (itemsKind.value !== "") {
      filter.value = "";
      chosen.value = null;
    }
    items.value = [];
    ids.value = [];
    const rows = await guarded(() => get("/v1/indexes/{index}/items", { index: Number(target) }));
    if (!ticket()) return;
    items.value = (rows ?? []).map((r) => [r.id, r.title ?? ""]);
    itemsKind.value = target;
  }
  if (item !== undefined) await pickItem(item);
}

/** What the texts of the item chosen are listed for: its links in them, which are marked. */
const chosenLink = computed<Searched | null>(() => {
  const tag = kinds.value.find((k) => String(k.id) === indexKind.value)?.tag;
  const item = items.value.find(([i]) => i === chosen.value);
  return tag === undefined || item === undefined ? null : { label: item[1], link: { tag, id: item[0] } };
});

function pickItem(id: number): Promise<void> {
  const tag = kinds.value.find((k) => String(k.id) === indexKind.value)?.tag;
  if (tag === undefined) return Promise.resolve();
  chosen.value = id;
  // a link names it: words typed before do not hide it
  if (items.value.some(([i]) => i === id) && !shownItems.value.some(([i]) => i === id)) filter.value = "";
  // an item opened from a link (a name in a text) may be far down its index (20,223 men): its page is shown, once
  // the index's own resets are done, and the item brought into the list's view
  void nextTick(() => showPageOf(id));
  return pick(null, () => get("/v1/attribute-nodes", { source: "hadith", tag, value: String(id) }), (v) => (ids.value = v ?? []));
}

/** Turns the index's list to the page of item `id`, when the filter leaves it in the list. */
function showPageOf(id: number): void {
  const at = shownItems.value.findIndex(([i]) => i === id);
  if (at < 0) return;
  itemsPager.page.value = Math.floor(at / itemsPager.size) + 1;
  void nextTick(() => document.querySelector<HTMLElement>('[data-robotframework-id="reference-items"] a.on')?.scrollIntoView({ block: "nearest" }));
}

/** `#/reference/indexes/<kind>/<item>` opens an item of an index (a name in a text links here). */
function openFromRoute(): Promise<void> {
  const [, k, i] = route.value.params;
  const kept = k === undefined || k === indexKind.value ? (chosen.value ?? undefined) : undefined;
  return showIndex(k ?? indexKind.value, i === undefined ? kept : Number(i));
}

// proverbs
const proverbs = ref<[number, string, number | null][]>([]);
const proverbBox = ref<HTMLElement | null>(null);
const proverbFilter = keptFilter("reference.proverbFilter", { carry: true, restart: () => toTop(proverbBox.value) });
const proverbList = computed(() => filterable(proverbs.value, ([, t]) => t));
const proverbsNear = computed(() => filterNear(proverbList.value, proverbFilter.value));
const shownProverbs = computed(() => proverbsNear.value.items);
const proverbPager = usePager(undefined, [proverbFilter]);
const proverbMark = (id: number): Searched => ({ label: "المثل", link: { tag: "متن", id } });
/** The references of the texts the proverbs shown stand in. */
const proverbTexts = ref(new Map<number, Schemas["NodeCard"]>());
watch(
  () => (kind.value === "proverbs" ? pageOf(shownProverbs.value, proverbPager).flatMap(([, , node]) => node ?? []) : []),
  async (nodes) => {
    if (nodes.length === 0 || nodes.every((n) => proverbTexts.value.has(n))) return;
    const cards = await guarded(() => get("/v1/nodes/cards", { ids: nodes.join(",") }));
    proverbTexts.value = new Map([...proverbTexts.value, ...(cards ?? []).map((c) => [c.id, c] as const)]);
  },
);
/** The text a proverb stands in, for its card, its words marked there as in the book. */
function proverbPlace(id: number, node: number): Place {
  const c = proverbTexts.value.get(node);
  return { node, links: [], book: c?.book_title ?? null, part: null, page: null, number: c?.number?.trim() || null, large: true, searched: proverbMark(id) };
}
/** Opens the text a proverb stands in, its words marked there. */
function openProverb(id: number, node: number): void {
  openKept(`/node/${node}`);
  openAt(proverbMark(id));
}

function openFirstProverb(): void {
  const [id, , node] = shownProverbs.value[0] ?? [];
  if (id !== undefined && node) openProverb(id, node);
}

/** The item a step kept, picked again when the screen is drawn anew (its texts read again). */
function pickAgain(k: string): void {
  const item = picked.value;
  if (item !== null) {
    if (k === "gharib" || k === "places") void pickLexicon(LEXICON[k], item);
    else if (k === "controversy") void pickControversy(item);
    else if (k === "chains") void pickChain(item);
    else if (k === "terms") void pickTerm(item);
  }
  if (k === "classes" && classPicked.value !== null) void pickClass(classPicked.value);
}

let drawn = false;
watch(
  kind,
  async (k) => {
    picks();
    loading.value = false;
    ids.value = [];
    texts.value = [];
    if (drawn) {
      picked.value = null;
      classPicked.value = null;
    } else pickAgain(k);
    drawn = true;
    if (k === "indexes") await openFromRoute();
    if (k === "terms") await termFromRoute();
    if (k === "compound" && compoundIds.value.length === 0) {
      compoundIds.value = (await guarded(() => get("/v1/hadith/compound"))) ?? [];
    }
    if (k === "classes") await guarded(classTypes);
    if (k === "proverbs" && proverbs.value.length === 0) {
      proverbs.value = ((await guarded(() => get("/v1/proverbs"))) ?? []).map((p) => [p.id, (p.text ?? "").replace(/<[^>]*>/g, ""), p.node_id ?? null]);
    }
  },
  { immediate: true },
);
</script>

<template>
  <section
    class="page"
    data-robotframework-id="reference-screen"
  >
    <div class="page-head">
      <h2>المعاجم والفهارس</h2>
    </div>
    <PillBar
      v-model="kind"
      :items="KINDS"
    />

    <div
      v-if="kind === 'gharib' || kind === 'places'"
      class="split"
    >
      <aside class="side card">
        <p
          v-if="kind === 'places'"
          class="muted note"
        >
          المواضع التي ذُكرت في الأحاديث. لغيرها:
          <a
            :href="'#/book/' + PLACES_BOOK"
            data-robotframework-id="reference-places-book"
            @click.prevent="open('/book/' + PLACES_BOOK)"
          >كتاب معجم البلدان</a>
        </p>
        <ReferenceTree
          :key="kind"
          :tree="kind === 'gharib' ? 'lexicon-1' : 'lexicon-3'"
          :find="kind === 'gharib' ? 'ابحث في ألفاظ الغريب…' : 'ابحث في البلدان…'"
          opens
          @pick="(i) => pickLexicon(LEXICON[kind as 'gharib' | 'places'], i)"
        />
      </aside>
      <div class="main">
        <div
          v-if="picked"
          class="word-head"
        >
          <h3>{{ picked.label }}</h3>
          <button
            v-if="texts.length && ids.length"
            type="button"
            class="btn btn-secondary btn-outlined btn-small"
            data-robotframework-id="reference-word-hadiths"
            :data-value="ids.length"
            @click="wordHadiths?.scrollIntoView({ block: 'start' })"
          >
            <i class="pi pi-arrow-down" />
            ورد في <b class="num">{{ num(ids.length) }}</b> من نصوص الأحاديث
          </button>
        </div>
        <p
          v-else
          class="empty"
        >
          <i class="pi pi-book" />
          {{ kind === "gharib" ? "اختر لفظًا لتقرأ شرحه من كتب الغريب، وترى الأحاديث التي ورد فيها." : "اختر موضعًا لتقرأ التعريف به، وترى الأحاديث التي ذُكر فيها." }}
        </p>
        <p
          v-if="picked && !loading && texts.length === 0"
          class="muted"
          data-robotframework-id="reference-no-text"
        >
          {{ picked.is_leaf ? "لا شرح له في كتب الموسوعة." : `هذا باب، اختر ${kind === "gharib" ? "لفظًا" : "موضعًا"} مما تحته.` }}
        </p>
        <article
          v-for="t in texts"
          :key="t.id"
          class="card entry"
          data-robotframework-id="reference-text"
        >
          <ReferenceLink
            class="text-ref"
            :node="t.id"
            :links="t.links"
            :book="t.book_title"
            :part="t.part"
            :page="t.page"
            data-robotframework-id="reference-text-ref"
          />
          <PieceText :content="t.content" />
        </article>
        <section
          v-if="picked && ids.length"
          ref="wordHadiths"
          class="word-hadiths"
        >
          <h4>{{ kind === "gharib" ? "الأحاديث التي ورد فيها" : "الأحاديث التي ذُكر فيها" }}</h4>
          <NodeList
            :ids="ids"
            :searched="wordSearched"
          />
        </section>
      </div>
    </div>

    <div
      v-else-if="kind === 'indexes'"
      class="indexes"
    >
      <PillBar
        :model-value="indexKind"
        :items="indexPills"
        @update:model-value="(k) => showIndex(k)"
      />
      <div class="split">
        <aside class="side card">
          <SectionField
            v-model="filter"
            placeholder="ابحث في الفهرس…"
            :found="items.length > 0 ? shownItems.length : null"
            :as="itemsNear.as"
            @enter="shownItems[0] && pickItem(shownItems[0][0])"
          />
          <ul
            ref="itemsBox"
            class="names"
            data-robotframework-id="reference-items"
          >
            <li
              v-for="[id, title] in pageOf(shownItems, itemsPager)"
              :key="id"
            >
              <a
                href="#"
                :class="{ on: chosen === id }"
                @click.prevent="pickItem(id)"
              >{{ title }}</a>
            </li>
          </ul>
          <ListPager
            v-model:page="itemsPager.page.value"
            :total="shownItems.length"
            label="صفحات الفهرس"
            data-robotframework-id="reference-items-pager"
          />
        </aside>
        <div class="main">
          <p
            v-if="chosen === null"
            class="empty"
          >
            <i class="pi pi-list" />
            اختر عنصرًا لترى المواضع التي ورد فيها.
          </p>
          <NodeList
            v-else
            :ids="ids"
            :searched="chosenLink"
            empty="لا مواضع."
          />
        </div>
      </div>
    </div>

    <div
      v-else-if="kind === 'proverbs'"
      class="proverbs"
    >
      <SectionField
        v-model="proverbFilter"
        placeholder="ابحث في الأمثال…"
        :found="proverbs.length > 0 ? shownProverbs.length : null"
        :as="proverbsNear.as"
        @enter="openFirstProverb"
      />
      <p
        v-if="proverbFilter.trim() === ''"
        class="muted"
      >
        <b class="num">{{ num(shownProverbs.length) }}</b> مثلًا
      </p>
      <ol
        ref="proverbBox"
        class="plist"
      >
        <li
          v-for="[id, text, node] in pageOf(shownProverbs, proverbPager)"
          :key="id"
        >
          <a
            v-if="node !== null"
            class="card entry"
            :class="{ opened: opened.is('/node/' + node) }"
            :href="'#/node/' + node"
            data-robotframework-id="reference-proverb"
            v-bind="refHandlers(proverbPlace(id, node))"
            @click.prevent="openProverb(id, node)"
          >{{ text }}</a>
          <span
            v-else
            class="card entry"
          >{{ text }}</span>
        </li>
      </ol>
      <ListPager
        v-model:page="proverbPager.page.value"
        :total="shownProverbs.length"
        label="صفحات الأمثال"
        data-robotframework-id="reference-proverbs-pager"
      />
    </div>

    <div
      v-else-if="kind === 'compound'"
      class="proverbs"
    >
      <SectionField
        v-model="compoundFilter"
        placeholder="ابحث في المتون المجمعة بألفاظها أو باسم الكتاب…"
        :found="compoundFound?.length ?? null"
        :busy="compoundBusy"
      />
      <p
        v-if="compoundFilter.trim() === ''"
        class="muted"
      >
        <b
          class="num"
          data-robotframework-id="reference-compound-total"
          :data-value="compoundIds.length"
        >{{ num(compoundIds.length) }}</b> حديثًا له متن مجمع. افتح حديثًا واختر «متن مجمع» من الخدمات.
      </p>
      <NodeList
        v-if="compoundFound === null || compoundFound.length > 0"
        :ids="compoundFound ?? compoundIds"
        :searched="compoundSearched"
        empty="لا أحاديث."
      />
    </div>

    <div
      v-else-if="kind === 'classes'"
      class="split"
    >
      <aside class="side card classes">
        <SectionField
          v-model="classTyped"
          placeholder="ابحث عن راوٍ في التصنيفات…"
          :found="classFound?.length ?? null"
          :as="classFoundNear?.as"
          busy
          list="reference-class-hits"
          :option="classHits.length > 0 ? `reference-class-hits-${classActive}` : undefined"
          @enter="pickInClasses(classActive)"
          @move="moveInClasses"
        />
        <SectionHits
          v-if="classHits.length > 0"
          id="reference-class-hits"
          v-model:page="classFoundPager.page.value"
          :hits="classHits"
          :total="classFound?.length ?? 0"
          :active="classActive"
          :picked="classHitPicked"
          @pick="pickInClasses"
        />
        <div
          v-if="classTyped.trim() === ''"
          class="dates"
        >
          <button
            v-for="c in classes"
            :key="c.id"
            type="button"
            class="date"
            :class="{ on: classPicked?.id === c.id }"
            data-robotframework-id="reference-class"
            @click="pickClass(c)"
          >
            {{ c.label }}
          </button>
        </div>
      </aside>
      <div class="main">
        <h3 v-if="classPicked">
          {{ classPicked.label }}
        </h3>
        <p
          v-else
          class="empty"
        >
          <i class="pi pi-users" />
          اختر تصنيفًا لترى الرواة الذين وردت فيهم أقوال.
        </p>
        <template v-if="classPicked">
          <SectionField
            v-model="classFilter"
            placeholder="ابحث في رواة هذا التصنيف…"
            :found="classNarrators.length > 0 ? shownClassNarrators.length : null"
            :as="classNear.as"
            ids="reference-class-filter"
          />
          <p
            v-if="classFilter.trim() === ''"
            class="muted"
          >
            <b
              class="num"
              data-robotframework-id="reference-class-count"
              :data-value="shownClassNarrators.length"
            >{{ num(shownClassNarrators.length) }}</b> راويًا
          </p>
          <ol
            ref="classBox"
            class="plist"
          >
            <li
              v-for="n in pageOf(shownClassNarrators, classPager)"
              :key="n.id"
            >
              <NarratorName
                :id="n.id"
                :name="n.name || '#' + ar(n.id)"
                class="card entry"
                :class="{ opened: opened.is('/narrator/' + n.id) }"
                data-robotframework-id="reference-class-narrator"
                @open="openKept('/narrator/' + n.id)"
              >
                <small class="muted"> · {{ num(n.count) }}</small>
              </NarratorName>
            </li>
          </ol>
          <ListPager
            v-model:page="classPager.page.value"
            :total="shownClassNarrators.length"
            label="صفحات الرواة"
            data-robotframework-id="reference-class-pager"
          />
        </template>
      </div>
    </div>

    <div
      v-else-if="kind === 'controversy'"
      class="split"
    >
      <aside class="side card">
        <ReferenceTree
          tree="controversy"
          find="ابحث في مسائل المخالف…"
          @pick="pickControversy"
        />
      </aside>
      <div class="main">
        <h3 v-if="picked">
          {{ picked.label }}
        </h3>
        <p
          v-else
          class="empty"
        >
          <i class="pi pi-sitemap" />
          اختر مسألة من المشكل والمخالف لتقرأ ما كُتب فيها.
        </p>
        <NodeList
          v-if="picked"
          :ids="ids"
          empty="اختر مسألة من الأوراق (لا نص مرتبط بهذا القسم)."
        />
      </div>
    </div>

    <div
      v-else-if="kind === 'chains'"
      class="split"
    >
      <aside class="side card">
        <ReferenceTree
          tree="asaned"
          find="ابحث عن راوٍ في الأسانيد…"
          @pick="pickChain"
        />
      </aside>
      <div class="main">
        <p
          v-if="!picked"
          class="empty"
        >
          <i class="pi pi-share-alt" />
          ابدأ بالصحابي، ثم من روى عنه، لتتبّع الطرق ثم ترى الأحاديث التي جاءت بهذه السلسلة.
        </p>
        <template v-else>
          <p
            class="chain"
            data-robotframework-id="reference-chain"
          >
            <template
              v-for="(n, i) in picked.trail ?? []"
              :key="i"
            >
              <i
                v-if="i > 0"
                class="pi pi-arrow-left sep"
              />
              <span class="who">{{ n }}</span>
            </template>
          </p>
          <NodeList
            :ids="ids"
            empty="لا أحاديث بهذه السلسلة من أولها."
          />
        </template>
      </div>
    </div>

    <div
      v-else
      class="split"
    >
      <aside class="side card">
        <ReferenceTree
          ref="termTree"
          tree="expressions"
          find="ابحث في المصطلحات…"
          @pick="pickTerm"
        />
      </aside>
      <div class="main">
        <h3 v-if="picked">
          {{ picked.label }}
        </h3>
        <p
          v-else
          class="empty"
        >
          <i class="pi pi-sitemap" />
          اختر مصطلحًا لتقرأ ما في كتب المصطلح عنه.
        </p>
        <NodeList
          v-if="picked"
          :ids="ids"
          :empty="picked.is_leaf ? 'لا نص مرتبط بهذا المصطلح.' : 'هذا باب، اختر مصطلحًا مما تحته.'"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.side {
  padding: 0.6rem;
  position: sticky;
  top: 0;
}
.main {
  min-width: 0;
}
.main h3 {
  font-family: var(--text-font);
  font-size: 1.5rem;
  margin-bottom: 0.7rem;
}
.word-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0.2rem 1rem;
}
.word-hadiths {
  margin-top: 1.4rem;
}
.word-hadiths h4 {
  margin: 0 0 0.4rem;
}
/* the tree under a note leaves it its room */
.note {
  margin: 0 0 0.4rem;
  padding: 0 0.3rem;
  font-size: 0.88rem;
}
.note + .in-tree {
  max-height: calc(100vh - 18rem);
}
.entry {
  display: block;
  padding: 0.8rem 1.1rem;
  margin-bottom: 0.6rem;
  color: var(--text);
}
/* a text's book, part and page (ReferenceLink.vue): the text in its card on hover, the book there on a click */
.text-ref {
  font-size: 0.88rem;
}
.names {
  list-style: none;
  margin: 0;
  padding: 0;
  max-height: calc(100vh - 21rem);
  overflow-y: auto;
}
.names > li {
  content-visibility: auto;
  contain-intrinsic-size: auto 2.4rem;
}
.names a {
  display: block;
  padding: 0.35rem 0.6rem;
  border-radius: 6px;
  color: var(--text);
  font-family: var(--text-font);
  font-size: 1.1rem;
}
.names a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
.names a.on {
  background: var(--accent-soft);
  color: var(--accent);
}
.cut {
  padding: 0.5rem;
  font-size: 0.9rem;
}
.chain {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  margin: 0 0 0.8rem;
}
.chain .who {
  padding: 0.15rem 0.7rem;
  border-radius: 999px;
  background: var(--surface);
  border: 1px solid var(--border);
}
.chain .sep {
  color: var(--muted);
  font-size: 0.8rem;
}
.plist {
  list-style: none;
  padding: 0;
  margin: 0;
}
.plist .entry {
  font-family: var(--text-font);
  font-size: 1.2rem;
  line-height: 2;
}
.plist .entry:hover {
  border-color: var(--accent);
  text-decoration: none;
}
.classes {
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 11rem);
}
.dates {
  display: flex;
  flex-direction: column;
  gap: 0.15rem;
  overflow-y: auto;
  min-height: 0;
}
.date {
  text-align: start;
  background: none;
  border: 0;
  border-radius: 8px;
  padding: 0.45rem 0.7rem;
  font: inherit;
  color: var(--text);
  cursor: pointer;
}
.date:hover {
  background: var(--accent-soft);
}
.date.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
</style>
