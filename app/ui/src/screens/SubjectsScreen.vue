<script setup lang="ts">
// المواضيع: the tree of topics. It starts with the main topics as cards (SubjectCards.vue);
// a topic opened shows the levels down to it as columns (SubjectColumns.vue), and under them, the whole width, its texts,
// over which the columns fold to the line of its way (SubjectPath.vue) as one reads. Over all of it the search.
// The address is the topic shown, `#/subjects/<id>` (a hadith's «الربط الموضوعي» links here), and each topic opened is a
// step of the tab: Back finds the one before as it was left, the cards at last.
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useId, watch } from "vue";
import { get, type Schemas } from "../api";
import { latest } from "../latest";
import { smooth } from "../motion";
import { searchWithTopic } from "../multiSearch";
import { go, parseHash, scroller } from "../router";
import { booksOf, usableScopes } from "../scopes";
import { guarded, ofUser } from "../store";
import { topics, topicWay, type TopicTree } from "../subjects";
import { activeTab, keepScroll, nameTab, pathOf, setStateOf, tabState } from "../tabs";
import { useTreeSearch } from "../treeSearch";
import ChoiceBar from "./ChoiceBar.vue";
import NodeList from "./NodeList.vue";
import OptionPicker from "./OptionPicker.vue";
import SectionField from "./SectionField.vue";
import SectionHits from "./SectionHits.vue";
import SubjectCards from "./SubjectCards.vue";
import SubjectColumns from "./SubjectColumns.vue";
import SubjectPath from "./SubjectPath.vue";

const tree = shallowRef<TopicTree | null>(null);
/** This screen's own tab: another one shown is none of its places. */
const tab = activeTab();
/** The number in the address; none for the start of the page, or for another screen this tab has gone on to. */
const asked = computed(() => {
  const { name, params } = parseHash(pathOf(tab));
  return name === "subjects" && params[0] !== undefined ? Number(params[0]) : null;
});
/** The way to the topic shown, from the main topics down; empty: the cards. */
const way = computed(() => (tree.value === null || asked.value === null ? [] : topicWay(tree.value, asked.value)));
const topic = computed(() => way.value.at(-1) ?? null);

// a topic's texts: with the topics under it or alone, in
// all books or in a scope of the user's (مجال العرض)
const SUBJECT_SCOPES = [
  { value: "under", label: "الموضوع وما يندرج تحته", title: "نصوص الموضوع ونصوص المواضيع المندرجة تحته" },
  { value: "only", label: "الموضوع وحده", title: "النصوص المرتبطة بهذا الموضوع نفسه" },
] as const;
const subjectOnly = tabState<"under" | "only">("subjects.only", "under");
const scope = tabState<number | null>("subjects.scope", null);
const scopes = ref<Schemas["UserScope"][]>([]);
const usable = computed(() => usableScopes(scopes.value));
const scopesRead = ofUser(() => get("/v1/user/scopes")).then((v) => void (scopes.value = v));

const search = useTreeSearch(() => "subject", "subjects", { carry: true, root: () => tree.value?.root.id });
const { filter, shows, page, found, looking, listed, hits, active } = search;
const listId = useId();
// a topic come to by its address is what is shown, not what was typed before it
watch(
  asked,
  (id) => {
    if (id !== null && tab.view[tab.at]?.["subjects.shows"] === undefined) shows.value = "tree";
  },
  { immediate: true },
);

/** The texts shown, what they were read for, and their page. */
const texts = shallowRef<{ ids: number[]; of: string } | null>(null);
const textsPage = tabState<number>("subjects.texts", 1);
/** What was asked last is what is shown: an earlier answer arriving late is dropped. */
const reads = latest();
async function readTexts(): Promise<void> {
  const ticket = reads();
  const t = topic.value;
  if (t === null) {
    texts.value = null;
    return;
  }
  // a scope kept by the step waits for the scopes
  await scopesRead;
  if (!ticket()) return;
  const books = booksOf(scopes.value.find((x) => x.id === scope.value));
  const wanted = {
    id: t.id,
    ...(subjectOnly.value === "only" ? { only: true } : {}),
    ...(books !== null ? { books: books.join(",") } : {}),
  };
  const of = JSON.stringify(wanted);
  if (of === texts.value?.of) return;
  const ids = await guarded(() => get("/v1/subjects/{id}/hits", wanted));
  if (ticket()) texts.value = { ids: ids ?? [], of };
}
watch(
  [topic, subjectOnly, scope],
  ([t]) => {
    if (t !== null) nameTab(`/subjects/${t.id}`, t.title);
    void readTexts();
  },
  { immediate: true },
);
/** Another choice of the same topic's texts starts from their first page. */
function choose(only: "under" | "only", of: number | null): void {
  textsPage.value = 1;
  subjectOnly.value = only;
  scope.value = of;
}

/** Opens a topic: a step of the tab, with the choices and the search of the one before. `stay`: from the columns, which
 *  stay where they are on the screen. */
function open(id: number, stay = false): void {
  if (id === topic.value?.id) {
    shows.value = "tree";
    return;
  }
  const kept = { only: subjectOnly.value, scope: scope.value, filter: filter.value, page: page.value, shows: "tree", tops: { ...tops() } };
  const top = stay ? Math.min(scroller.el?.scrollTop ?? 0, columnsEnd()) : 0;
  go(`/subjects/${id}`);
  for (const [name, value] of Object.entries(kept)) setStateOf(tab.id, `subjects.${name}`, value);
  keepScroll(top);
}
const tops = (): Record<number, number> => (tab.view[tab.at]?.["subjects.tops"] as Record<number, number> | undefined) ?? {};

/** The main topics again, with nothing typed. */
function start(): void {
  go("/subjects");
  setStateOf(tab.id, "subjects.filter", "");
}

/** What was found is picked: the columns open at it. */
function pickHit(at: number): void {
  const h = found.value?.hits[at];
  if (h === undefined) return;
  active.value = at;
  open(h.item.id);
}
function enter(): void {
  if (listed.value) pickHit(active.value);
  else if (found.value !== null) shows.value = "hits";
}

const cards = ref<InstanceType<typeof SubjectCards> | null>(null);
const columns = ref<InstanceType<typeof SubjectColumns> | null>(null);
/** The arrows go along what was found; with nothing typed, from the field to the topics under it. */
function move(by: 1 | -1): void {
  if (filter.value.trim() !== "") search.move(by);
  else if (by === 1) (cards.value ?? columns.value)?.takeFocus();
}
const columnsBox = ref<HTMLElement | null>(null);
/** How far the page is scrolled when the columns are out of sight. */
const columnsEnd = (): number => (columnsBox.value === null ? 0 : columnsBox.value.offsetTop + columnsBox.value.offsetHeight);

/** A card is gone once it is opened: the keyboard goes on in the columns. */
async function openCard(id: number): Promise<void> {
  open(id);
  await nextTick();
  await nextTick();
  columns.value?.takeFocus();
}

/** The person reads: the columns are out of sight, the line of the way in their place. */
const reading = ref(false);
let seen: IntersectionObserver | undefined;
watch(columnsBox, (box) => {
  seen?.disconnect();
  reading.value = false;
  if (box === null || typeof IntersectionObserver === "undefined") return;
  seen = new IntersectionObserver(([e]) => void (reading.value = e !== undefined && !e.isIntersecting && e.boundingClientRect.height > 0), { root: scroller.el });
  seen.observe(box);
});
onBeforeUnmount(() => seen?.disconnect());
function showColumns(): void {
  scroller.el?.scrollTo({ top: 0, behavior: smooth() });
  columns.value?.takeFocus();
}

const field = ref<InstanceType<typeof SectionField> | null>(null);
onMounted(async () => {
  // from the menu a topic is typed next, as in قائمة الرواة
  if (asked.value === null) field.value?.focus();
  if (filter.value.trim() !== "") void search.look();
  tree.value = (await guarded(topics)) ?? null;
});

/** The topic shown, as a criterion of بحث نصي's multi search. */
function toSearch(): void {
  const t = topic.value;
  if (t !== null) searchWithTopic({ id: t.id, title: t.title, only: subjectOnly.value === "only" });
}
</script>

<template>
  <section
    class="page subjects"
    data-robotframework-id="subjects-screen"
  >
    <div class="page-head">
      <h2>المواضيع</h2>
      <SectionField
        ref="field"
        :model-value="filter"
        class="find"
        placeholder="ابحث في المواضيع…"
        :found="found?.total ?? null"
        :as="found?.found_as"
        :busy="looking"
        :list="listId"
        :option="listed && hits.length > 0 ? `${listId}-${active}` : undefined"
        @update:model-value="search.typed"
        @enter="enter"
        @move="move"
      >
        <button
          v-if="!listed && (found?.total ?? 0) > 0"
          type="button"
          class="back"
          data-robotframework-id="reference-hits-back"
          @click="shows = 'hits'"
        >
          <i class="pi pi-list" />
          العودة إلى النتائج
        </button>
      </SectionField>
    </div>
    <SectionHits
      v-if="listed && hits.length > 0"
      :id="listId"
      v-model:page="page"
      class="card hits"
      :hits="hits"
      :total="found?.total ?? 0"
      :active="active"
      :picked="topic?.id"
      @pick="pickHit"
    />
    <template v-if="tree !== null">
      <SubjectCards
        v-if="topic === null"
        v-show="!listed"
        ref="cards"
        :topics="tree.root.under"
        @open="openCard"
      />
      <div
        v-else
        v-show="!listed"
      >
        <div ref="columnsBox">
          <SubjectColumns
            ref="columns"
            :tree="tree"
            :way="way"
            @open="(id) => open(id, true)"
          />
        </div>
        <SubjectPath
          :way="way"
          :reading="reading"
          @open="(id) => open(id)"
          @all="start"
          @columns="showColumns"
        />
        <div class="subject-bar">
          <ChoiceBar
            :model-value="subjectOnly"
            :options="SUBJECT_SCOPES"
            ids="reference-subject-only"
            small
            aria-label="نصوص الموضوع"
            @update:model-value="(v) => choose(v, scope)"
          />
          <label
            v-if="usable.length"
            class="scope"
          >
            <span class="muted">المجال</span>
            <OptionPicker
              :model-value="scope"
              :options="[{ value: null, label: 'جميع كتب الموسوعة' }, ...usable.map((o) => ({ value: o.id, label: o.name }))]"
              label="المجال"
              ids="reference-subject-scope"
              @update:model-value="(v) => choose(subjectOnly, v)"
            />
          </label>
          <button
            type="button"
            class="btn btn-secondary btn-outlined btn-small"
            title="ابحث في بحث نصي عن النصوص المرتبطة بهذا الموضوع، وأضف إليه كلمات أو شروطًا أخرى"
            data-robotframework-id="reference-subject-to-search"
            @click="toSearch"
          >
            <i class="pi pi-plus" />
            أضف إلى البحث المتعدد
          </button>
        </div>
        <NodeList
          v-if="texts !== null"
          :key="texts.of"
          v-model:page="textsPage"
          :ids="texts.ids"
          empty="لا أحاديث مرتبطة بهذا الموضوع."
        />
      </div>
    </template>
  </section>
</template>

<style scoped>
/* the topics take the width there is */
.subjects {
  max-width: 120rem;
  padding-top: min(1.25rem, 2.2vh);
}
.page-head {
  margin-bottom: min(1rem, 1.8vh);
  flex-wrap: nowrap;
  align-items: flex-start;
  gap: 1.2rem;
}
.page-head h2 {
  flex: none;
  line-height: 2.3rem;
}
.find {
  flex: 1;
  margin-bottom: 0;
}
.hits {
  padding: 0.4rem;
}
.subject-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.6rem 1rem;
  margin: 0.2rem 0 0.7rem;
}
.subject-bar .scope {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  max-width: 100%;
}
</style>
