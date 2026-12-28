<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useId, watch } from "vue";
import { get, type Schemas } from "../api";
import { latest } from "../latest";
import { ar } from "../prefs";
import { guarded } from "../store";
import { tabState } from "../tabs";
import { toTop } from "../listState";
import type { Branch } from "../tree";
import { type Found, named, type TreeName, useTreeSearch } from "../treeSearch";
import BookOffer from "./BookOffer.vue";
import SectionField from "./SectionField.vue";
import SectionHits from "./SectionHits.vue";
import TreeLevel from "./TreeLevel.vue";

/** An item of a tree, and (the trees of chains) the narrators from the root down to it, and their names. */
export type TreeItem = Schemas["TreeItem"] & { path?: number[]; trail?: string[] };

/** One of the content's trees (lexicons, expressions, chains…), opened level by level, drawn by TreeLevel
 *  (light buttons; a long level a page at a time). A level comes in some tens of ms: no loading sign unless a call
 *  takes longer than SLOW. Over the tree, the search inside it (SectionField.vue): what is typed is looked for in every level (`GET
 *  /v1/trees/{tree}/search`), each item found shown with where it is; one picked is opened in the tree, at its place, and
 *  a click brings the others back. `find`: what its field says. `opens`: picking a branch opens it too (a lexicon's
 *  letters and roots, whose words are what is looked for). */
const props = defineProps<{ tree: TreeName; find: string; opens?: boolean }>();
const emit = defineEmits<{ pick: [item: TreeItem] }>();

const SLOW = 400;
const roots = ref<Branch<TreeItem>[]>([]);
const box = ref<HTMLElement | null>(null);
// what the person chose, typed and opened stays when they come back to the tree (from another tab, or by Back): the
// tree is read again and its branches opened again (listState.ts)
const chosen = tabState<number | null>(`reftree.${props.tree}.chosen`, null);
const openIds = tabState<number[]>(`reftree.${props.tree}.open`, []);
const slow = ref(false);
/** The one root of a tree is its title. */
const title = computed(() => (roots.value.length === 1 ? roots.value[0]?.item.id : undefined));
const { filter, typed, shows, page, found, looking, listed, hits, active, move, look } = useTreeSearch(() => props.tree, `reftree.${props.tree}`, {
  carry: true,
  root: () => title.value,
  restart: () => shows.value === "hits" && toTop(box.value),
});

function branch(i: TreeItem, above?: TreeItem): Branch<TreeItem> {
  const label = (i.label ?? "").trim() || `#${ar(i.id)}`;
  return { item: { ...i, path: [...(above?.path ?? []), ...(i.rawy_id ? [i.rawy_id] : [])], trail: [...(above?.trail ?? []), label] }, label, open: false };
}

/** A call, with the loading sign only if it is slow. */
async function timed<T>(work: () => Promise<T>): Promise<T> {
  const t = setTimeout(() => (slow.value = true), SLOW);
  try {
    return await work();
  } finally {
    clearTimeout(t);
    slow.value = false;
  }
}

async function children(parent: number, above?: TreeItem): Promise<Branch<TreeItem>[]> {
  const rows = (await timed(() => guarded(() => get("/v1/trees/{tree}/children", { tree: props.tree, parent })))) ?? [];
  return rows.map((r) => branch(r, above));
}

/** The branches whose children are being read: a second click meanwhile does not read them again. */
const opening = new Set<Branch<TreeItem>>();

async function toggle(b: Branch<TreeItem>): Promise<void> {
  if (opening.has(b)) return;
  if (b.children === undefined) {
    const ticket = loads.peek();
    opening.add(b);
    const kids = await children(b.item.id, b.item);
    opening.delete(b);
    if (!ticket()) return;
    b.children = kids;
  }
  b.open = !b.open;
  const id = b.item.id;
  openIds.value = b.open ? [...openIds.value.filter((x) => x !== id), id] : openIds.value.filter((x) => x !== id);
}

/** The branches kept open opened again, a level at a time, when the tree is read again. */
async function reopen(level: Branch<TreeItem>[], want: Set<number>, ticket: () => boolean): Promise<void> {
  for (const b of level) {
    if (!b.open && want.has(b.item.id)) await toggle(b);
    if (!ticket()) return;
    if (b.open && b.children !== undefined) await reopen(b.children, want, ticket);
  }
}

function pick(b: Branch<TreeItem>): void {
  chosen.value = b.item.id;
  if (props.opens && b.item.is_leaf === false && !b.open) void toggle(b);
  emit("pick", b.item);
}

const loads = latest();

/** Reads the tree; `again`: as the person left it (the item chosen, the filter, the branches open), else from its
 *  start. */
async function load(again = false): Promise<void> {
  const ticket = loads();
  const want = new Set(again ? openIds.value : []);
  if (!again) {
    chosen.value = null;
    filter.value = "";
  } else if (filter.value.trim() !== "") void look();
  openIds.value = [];
  roots.value = [];
  const rows = await children(0);
  if (!ticket()) return;
  roots.value = rows;
  // the tree has one root (its title): its children are shown at once
  const root = roots.value[0];
  if (roots.value.length === 1 && root !== undefined) await toggle(root);
  if (ticket() && want.size > 0) await reopen(roots.value, want, ticket);
  if (!ticket() || !again || chosen.value === null) return;
  // what they had chosen is in view again, among those around it
  await nextTick();
  bringToView(chosen.value);
}

/** The chains' names (797,473 items) are read at the first search: asked for as the field is entered, not at the first
 *  letter. */
let warm = false;
function warmUp(): void {
  if (warm) return;
  warm = true;
  get("/v1/trees/{tree}/search", { tree: props.tree, q: "" }).catch(() => (warm = false));
}

const listId = useId();

async function pickFound(h: Found["hits"][number]): Promise<void> {
  const steps = [...h.above, h.item];
  emit("pick", { ...h.item, path: steps.flatMap((s) => s.rawy_id ?? []), trail: steps.map((s) => named(s).label) });
  await reveal(h.above.map((a) => a.id), h.item.id);
}
/** One found is picked: what it holds is shown, and the tree opened at it. */
async function pickHit(at: number): Promise<void> {
  const h = found.value?.hits[at];
  if (h === undefined) return;
  active.value = at;
  shows.value = "tree";
  await pickFound(h);
}
function enter(): void {
  if (listed.value) void pickHit(active.value);
  else if (found.value !== null) shows.value = "hits";
}

/** Shows an item as if it had been found and picked: a place in the section opened by its address. */
async function show(h: Found["hits"][number]): Promise<void> {
  filter.value = "";
  await pickFound(h);
}
defineExpose({ show });

/** Opens the tree at an item, the way down to it first, and brings its row into the tree's view. */
async function reveal(above: number[], id: number): Promise<Branch<TreeItem> | undefined> {
  await loaded;
  const ticket = loads.peek();
  let level = roots.value;
  for (const step of above) {
    const b = level.find((x) => x.item.id === step);
    if (b === undefined) return undefined;
    if (!b.open) await toggle(b);
    if (!ticket()) return undefined;
    level = b.children ?? [];
  }
  const b = level.find((x) => x.item.id === id);
  if (b === undefined) return undefined;
  if (props.opens && b.item.is_leaf === false && !b.open) await toggle(b);
  chosen.value = id;
  await nextTick();
  await nextTick();
  bringToView(id);
  return b;
}
function bringToView(id: number): void {
  const row = box.value?.querySelector<HTMLElement>(`.tree-label[data-id="${id}"]`);
  if (row && box.value) box.value.scrollTop += row.getBoundingClientRect().top - box.value.getBoundingClientRect().top - box.value.clientHeight / 3;
}

let loaded: Promise<void> = Promise.resolve();
watch(() => props.tree, () => void (loaded = load()));
onMounted(() => void (loaded = load(true)));
</script>

<template>
  <div class="in-tree">
    <SectionField
      :model-value="filter"
      :placeholder="find"
      :found="found?.total ?? null"
      :as="found?.found_as"
      :busy="looking"
      :list="listId"
      :option="listed && hits.length > 0 ? `${listId}-${active}` : undefined"
      @update:model-value="typed"
      @focusin="warmUp"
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
      <BookOffer
        v-if="tree === 'expressions' && found?.total === 0"
        :query="filter"
        say="وهذا اسم كتاب. افتحه:"
      />
    </SectionField>
    <SectionHits
      v-if="listed && hits.length > 0"
      :id="listId"
      v-model:page="page"
      :hits="hits"
      :total="found?.total ?? 0"
      :active="active"
      :picked="chosen"
      @pick="pickHit"
    />
    <div
      v-show="!listed"
      ref="box"
      class="reftree"
      data-card-beside
      data-robotframework-id="reference-tree"
    >
      <p
        v-if="slow"
        class="muted"
      >
        <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
      </p>
      <TreeLevel
        :key="tree"
        :items="roots"
        :chosen="chosen"
        :depth="0"
        @toggle="toggle"
        @pick="pick"
      />
    </div>
  </div>
</template>

<style scoped>
/* the field stays over the list, which scrolls under it */
.in-tree {
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 14rem);
}
.in-tree > .section-field {
  flex: none;
}
.reftree {
  overflow: auto;
  min-height: 0;
  padding: 0.3rem;
  container: tree / inline-size;
}
</style>
