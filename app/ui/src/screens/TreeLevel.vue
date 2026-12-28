<script setup lang="ts" generic="T extends Leafy">
// One level of a tree (see tree.ts): its items as buttons, a branch opened in place. A long level (3,730 Companions
// head the chains, 3,885 headings under one of a book) is read a page at a time, its pager under it (pager.ts); each
// level turns to the page of its row on the path to the item chosen. The keys go along the rows shown, as they did
// along the rows drawn before. `name` makes the robot ids: <name>-item, <name>-fold, <name>-pager. `book`: the labels are a book's own
// headings: they are marked as text drawn from the books (text.ts draws their digits in the app's), and the words of
// theirs that are not drawn text (a one-line row's tooltip with its whole heading, the fold's name) take the app's
// digits here, as `ar()` draws them, following the digits as they change.
import { computed, ref, watch } from "vue";
import { ar } from "../prefs";
import type { Branch, Leafy } from "../tree";
import ListPager from "./ListPager.vue";
import { pageOf, usePager } from "../pager";

const props = withDefaults(
  defineProps<{ items: Branch<T>[]; chosen: number | null; depth: number; name?: string; oneLine?: boolean; book?: boolean }>(),
  { name: "reference-tree", oneLine: false, book: false },
);
const emit = defineEmits<{ toggle: [b: Branch<T>]; pick: [b: Branch<T>] }>();

const pager = usePager();
const visible = computed(() => pageOf(props.items, pager));
const level = ref<HTMLElement | null>(null);
/** A label as an attribute says it: a book's heading in the app's digits, as it is drawn. */
const said = (label: string): string => (props.book ? ar(label) : label);
/** Whether `id` is drawn under these open branches. */
function holds(level: Branch<T>[], id: number): boolean {
  return level.some((b) => b.item.id === id || (b.open && b.children !== undefined && holds(b.children, id)));
}
/** The row of this level on the path to the item chosen: the item itself, or the open branch it is drawn under (a
 *  text opened deep in a book: its book, its kitab, its bab, each on the page of its own level); -1 for none. */
const pathAt = computed(() => {
  const id = props.chosen;
  if (id === null) return -1;
  const at = props.items.findIndex((b) => b.item.id === id);
  return at >= 0 ? at : props.items.findIndex((b) => b.open && b.children !== undefined && holds(b.children, id));
});
// The level shows the page of its row on the path whenever another item is chosen or the path to it is opened (the
// tree opens it a level at a time after the item is chosen); another list (a filter typed, another book) without it
// starts from its first page. A page turned by hand stays as it is until then: opening or closing other branches
// leaves the path's row where it is, and nothing here changes.
watch(
  [() => props.items, () => props.chosen, pathAt],
  ([items, , at], [before]) => {
    if (at >= 0) pager.page.value = Math.floor(at / pager.size) + 1;
    else if (items !== before) pager.page.value = 1;
  },
  { immediate: true },
);

/** The keys of a tree (one tab stop for the tree): up and down go along the rows shown, left opens a branch or goes
 * into it and right closes it or goes up to its parent (the tree reads right to left), Home and End. */
function key(e: KeyboardEvent, b: Branch<T>): void {
  const label = e.currentTarget as HTMLElement;
  const tree = label.closest("[role=tree]");
  const rows = tree ? [...tree.querySelectorAll<HTMLElement>(".tree-label")] : [];
  const at = rows.indexOf(label);
  const focus = (el: HTMLElement | null | undefined): void => {
    if (!el) return;
    e.preventDefault();
    el.focus();
  };
  if (e.key === "ArrowDown") focus(rows[at + 1]);
  else if (e.key === "ArrowUp") focus(rows[at - 1]);
  else if (e.key === "Home") focus(rows[0]);
  else if (e.key === "End") focus(rows[rows.length - 1]);
  else if (e.key === "ArrowLeft" && !b.item.is_leaf) {
    e.preventDefault();
    if (b.open) focus(label.closest("li")?.querySelector<HTMLElement>(":scope > ul .tree-label"));
    else emit("toggle", b);
  } else if (e.key === "ArrowRight") {
    if (b.open && !b.item.is_leaf) {
      e.preventDefault();
      emit("toggle", b);
    } else focus(label.closest("ul")?.closest("li")?.querySelector<HTMLElement>(":scope > .row .tree-label"));
  }
}
</script>

<template>
  <ul
    ref="level"
    :role="depth === 0 ? 'tree' : 'group'"
    class="level"
    :class="{ 'one-line': oneLine }"
    :data-digits="book && depth === 0 ? 'book' : undefined"
  >
    <li
      v-for="b in visible"
      :key="b.item.id"
      role="treeitem"
      :aria-expanded="b.item.is_leaf ? undefined : b.open"
      :aria-selected="chosen === b.item.id"
    >
      <div
        class="row"
        :class="{ chosen: chosen === b.item.id }"
      >
        <button
          v-if="!b.item.is_leaf"
          type="button"
          class="fold"
          :aria-label="(b.open ? 'أغلق ' : 'افتح ') + said(b.label)"
          tabindex="-1"
          :data-robotframework-id="`${name}-fold`"
          @click="emit('toggle', b)"
        >
          <i :class="['pi', b.open ? 'pi-chevron-down' : 'pi-chevron-left']" />
        </button>
        <span
          v-else
          class="fold-space"
        />
        <button
          type="button"
          class="tree-label"
          :class="{ 'cut-end': oneLine }"
          :data-robotframework-id="`${name}-item`"
          :data-id="b.item.id"
          :data-card-of="b.item.rawy_id || undefined"
          :title="oneLine ? said(b.label) : undefined"
          :tabindex="chosen === b.item.id || (depth === 0 && b === items[0]) ? 0 : -1"
          @click="emit('pick', b)"
          @keydown="key($event, b)"
        >
          {{ b.label }}
        </button>
      </div>
      <TreeLevel
        v-if="b.open && b.children?.length"
        :items="b.children"
        :chosen="chosen"
        :depth="depth + 1"
        :name="name"
        :one-line="oneLine"
        :book="book"
        @toggle="(x) => emit('toggle', x)"
        @pick="(x) => emit('pick', x)"
      />
    </li>
    <li
      v-if="items.length > pager.size"
      class="more"
      role="none"
    >
      <ListPager
        v-model:page="pager.page.value"
        :total="items.length"
        :top="level"
        :data-robotframework-id="`${name}-pager`"
      />
    </li>
  </ul>
</template>

<style scoped>
.level {
  list-style: none;
  margin: 0;
  padding: 0;
}
.level .level {
  padding-inline-start: 1.1rem;
  border-inline-start: 1px solid var(--border);
  margin-inline-start: 0.7rem;
}
/* a narrow tree (a large interface in a small window): the levels go in less, so the words keep their room */
@container tree (max-width: 16rem) {
  .level .level {
    padding-inline-start: 0.35rem;
    margin-inline-start: 0.35rem;
  }
}
.row {
  display: flex;
  align-items: center;
  gap: 0.15rem;
  border-radius: 6px;
}
.row:hover {
  background: var(--surface-2);
}
.row.chosen {
  background: var(--accent-soft);
}
.fold,
.fold-space {
  flex: none;
  width: 1.6rem;
  height: 1.6rem;
}
.fold {
  border: none;
  background: none;
  color: var(--muted);
  cursor: pointer;
  border-radius: 50%;
}
.fold .pi {
  font-size: 0.75rem;
}
.tree-label {
  flex: 1;
  min-width: 0;
  text-align: start;
  border: none;
  background: none;
  color: var(--text);
  font-family: var(--text-font);
  font-size: 1.1rem;
  line-height: 1.7;
  padding: 0.05rem 0.3rem;
  cursor: pointer;
}
/* a row out of view is laid out when it comes into view: the shaping of 150 long one-line labels (a book's headings)
   took 120 ms of the main thread, 25 ms so */
.one-line > li {
  content-visibility: auto;
  contain-intrinsic-size: auto 2rem;
}
.one-line .tree-label {
  /* the row is painted within its own box: room in it for the marks over the letters */
  padding-block: 0.2rem;
  font-size: 1.05rem;
}
.row.chosen .tree-label {
  color: var(--accent);
  font-weight: 700;
}
</style>
