<script setup lang="ts">
/** The topics level by level, each level a column beside the one it was opened from, from right to left: the way to the
 *  topic shown stands out in each, those around it in sight. More columns than fit are scrolled, the newest in view as it
 *  opens; the button at the edge goes to those before. A key of the arrows goes along a column and, to the left, down
 *  into a topic; to the right, back to the one over it. */
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { smooth } from "../motion";
import type { Topic, TopicTree } from "../subjects";
import { tabState } from "../tabs";

const props = defineProps<{ tree: TopicTree; way: readonly Topic[] }>();
const emit = defineEmits<{ open: [id: number] }>();

/** Each column: the topics under one of the way, and which of them the way goes on with. */
const columns = computed(() =>
  [props.tree.root, ...props.way]
    .filter((t) => t.under.length > 0)
    .map((over, i) => ({ over, topics: over.under, on: props.way[i]?.id ?? null })),
);
const last = computed(() => props.way.at(-1)?.id ?? null);

const strip = ref<HTMLElement | null>(null);
/** Where each column was scrolled to, by the topic over it, for who comes back. */
const tops = tabState<Record<number, number>>("subjects.tops", {});
const columnOf = (over: number): HTMLElement | null => strip.value?.querySelector(`[data-over="${over}"]`) ?? null;
const rowOf = (id: number): HTMLElement | null => strip.value?.querySelector(`.topic[data-id="${id}"]`) ?? null;

/** Brings a row into its column's view, a third of the way down, unless it is there. */
function reveal(row: HTMLElement | null): void {
  const col = row?.closest<HTMLElement>(".column");
  if (!row || !col) return;
  const r = row.getBoundingClientRect();
  const b = col.getBoundingClientRect();
  if (r.top < b.top || r.bottom > b.bottom) col.scrollTop += r.top - b.top - b.height / 3;
}

/** Columns are never cut: as many as fit side by side share the width, each this wide at least (rem). */
const NARROWEST = 15;
const RAIL = 1.9;
const box = ref<HTMLElement | null>(null);
const width = ref(0);
/** More of them than fit: a button at each side goes to those out of sight. */
const over = computed(() => columns.value.length > Math.max(Math.floor(width.value / NARROWEST), 1));
const room = computed(() => width.value - (over.value ? 2 * RAIL : 0));
const each = computed(() => room.value / Math.max(Math.floor(room.value / NARROWEST), 1));
/** Whether there are columns past the edges of the strip: before the first in view, after the last. */
const more = ref({ before: false, after: false });
function look(): void {
  const el = strip.value;
  if (el === null) return;
  const from = Math.abs(el.scrollLeft);
  more.value = { before: from > 4, after: el.scrollWidth - el.clientWidth - from > 4 };
}
/** The strip scrolled to its left end, where the newest column is. */
function toNewest(how: ScrollBehavior): void {
  const el = strip.value;
  el?.scrollTo?.({ left: el.clientWidth - el.scrollWidth, behavior: how });
}
function turn(by: 1 | -1): void {
  const el = strip.value;
  if (el === null) return;
  const one = el.firstElementChild?.clientWidth ?? el.clientWidth;
  el.scrollBy({ left: -by * Math.max(el.clientWidth - one, one), behavior: smooth() });
}

/** Shows the way in each column. `back`: come back to, as it was left. */
async function show(how: ScrollBehavior): Promise<void> {
  await nextTick();
  for (const c of columns.value) {
    const col = columnOf(c.over.id);
    const top = tops.value[c.over.id];
    if (col && top !== undefined) col.scrollTop = top;
    if (c.on !== null) reveal(rowOf(c.on));
  }
  toNewest(how);
  look();
}
/** A column moves as it is opened, not as one comes back to it. */
const live = ref(false);
watch(
  () => props.way,
  () => {
    live.value = true;
    void show(smooth());
  },
);

function measure(): void {
  const el = box.value;
  if (el !== null) width.value = el.clientWidth / parseFloat(getComputedStyle(document.documentElement).fontSize || "16");
}
let watched: ResizeObserver | undefined;
onMounted(() => {
  measure();
  void show("instant");
  if (typeof ResizeObserver === "undefined" || box.value === null) return;
  watched = new ResizeObserver(async () => {
    const before = width.value;
    measure();
    await nextTick();
    if (width.value !== before) toNewest("instant");
    for (const c of columns.value) if (c.on !== null) reveal(rowOf(c.on));
    look();
  });
  watched.observe(box.value);
});
onBeforeUnmount(() => watched?.disconnect());

function focus(row: HTMLElement | null | undefined): void {
  if (!row) return;
  row.focus({ preventScroll: true });
  const col = row.closest<HTMLElement>(".column");
  const el = strip.value;
  if (!col || !el) return;
  // as far as it needs, and no more
  const [r, c, s] = [row, col, el].map((x) => x.getBoundingClientRect()) as [DOMRect, DOMRect, DOMRect];
  if (r.top < c.top) col.scrollTop -= c.top - r.top;
  else if (r.bottom > c.bottom) col.scrollTop += r.bottom - c.bottom;
  if (c.left < s.left) el.scrollLeft -= s.left - c.left;
  else if (c.right > s.right) el.scrollLeft += c.right - s.right;
}
/** The keyboard on the topic shown, or on the first. */
function takeFocus(): void {
  focus(last.value === null ? strip.value?.querySelector<HTMLElement>(".topic") : rowOf(last.value));
}
defineExpose({ takeFocus });

async function key(e: KeyboardEvent, t: Topic, at: number): Promise<void> {
  if (e.altKey || e.ctrlKey || e.metaKey) return;
  const row = e.currentTarget as HTMLElement;
  const rows = [...(row.closest(".column")?.querySelectorAll<HTMLElement>(".topic") ?? [])];
  const i = rows.indexOf(row);
  const to =
    e.key === "ArrowDown" ? rows[i + 1]
    : e.key === "ArrowUp" ? rows[i - 1]
    : e.key === "Home" ? rows[0]
    : e.key === "End" ? rows.at(-1)
    : undefined;
  if (["ArrowDown", "ArrowUp", "Home", "End", "ArrowLeft", "ArrowRight"].includes(e.key)) e.preventDefault();
  if (to !== undefined) return focus(to);
  if (e.key === "ArrowRight") focus(at === 0 ? null : rowOf(props.way[at - 1]?.id ?? 0));
  if (e.key !== "ArrowLeft" || t.under.length === 0) return;
  if (columns.value[at]?.on !== t.id) {
    emit("open", t.id);
    await nextTick();
    await nextTick();
  }
  const next = columns.value[at + 1];
  focus(rowOf(next?.on ?? t.under[0]?.id ?? 0));
}
</script>

<template>
  <div
    ref="box"
    class="columns card"
    :class="{ live }"
    :style="{ '--each': `${each}rem` }"
  >
    <button
      v-if="over"
      type="button"
      class="edge"
      title="الأعمدة السابقة"
      aria-label="الأعمدة السابقة"
      tabindex="-1"
      :disabled="!more.before"
      data-robotframework-id="subjects-columns-before"
      @click="turn(-1)"
    >
      <i class="pi pi-chevron-right" />
    </button>
    <div
      ref="strip"
      class="strip"
      role="tree"
      aria-label="المواضيع"
      data-robotframework-id="subjects-columns"
      @scroll.passive="look"
    >
      <ul
        v-for="(c, at) in columns"
        :key="c.over.id"
        class="column"
        role="group"
        :aria-label="c.over.title"
        :data-over="c.over.id"
        data-robotframework-id="subjects-column"
        @scroll.passive="tops[c.over.id] = ($event.currentTarget as HTMLElement).scrollTop"
      >
        <li
          v-for="(t, i) in c.topics"
          :key="t.id"
          role="none"
        >
          <button
            type="button"
            class="topic"
            :class="{ on: t.id === c.on, here: t.id === last }"
            role="treeitem"
            :aria-level="at + 1"
            :aria-expanded="t.under.length === 0 ? undefined : t.id === c.on"
            :aria-selected="t.id === last"
            :tabindex="(last === null ? at === 0 && i === 0 : t.id === last) ? 0 : -1"
            :data-id="t.id"
            data-robotframework-id="subjects-item"
            @click="emit('open', t.id)"
            @keydown="key($event, t, at)"
          >
            <span>{{ t.title }}</span>
            <i
              v-if="t.under.length"
              class="pi pi-chevron-left"
              aria-hidden="true"
            />
          </button>
        </li>
      </ul>
    </div>
    <button
      v-if="over"
      type="button"
      class="edge"
      title="الأعمدة التالية"
      aria-label="الأعمدة التالية"
      tabindex="-1"
      :disabled="!more.after"
      data-robotframework-id="subjects-columns-after"
      @click="turn(1)"
    >
      <i class="pi pi-chevron-left" />
    </button>
  </div>
</template>

<style scoped>
.columns {
  display: flex;
  /* in a tall window all the main topics, which are 13 */
  height: clamp(9rem, max(42vh, 59vh - 8rem), 31.5rem);
  overflow: hidden;
  /* the room of the columns to come */
  background: color-mix(in srgb, var(--surface-2) 45%, var(--bg));
}
.strip {
  flex: 1;
  min-width: 0;
  display: flex;
  scrollbar-width: none;
  overflow-x: auto;
  overflow-y: hidden;
}
.column {
  flex: 1 0 var(--each);
  max-width: max(27rem, 25%, var(--each));
  background: var(--surface);
  list-style: none;
  margin: 0;
  padding: 0.4rem;
  overflow-y: auto;
  overscroll-behavior: contain;
  border-inline-end: 1px solid var(--border);
}
/* without it the names of a column that scrolls are drawn heavier than those beside it, as if in bold: on a screen whose
   letters are smoothed in colour WebKit does so only over an opaque ground */
.column li {
  background: var(--surface);
}
.topic {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  width: 100%;
  padding: 0.28rem 0.65rem;
  border: 0;
  border-radius: 7px;
  background: none;
  color: var(--text);
  font-family: var(--text-font);
  font-size: 1.1rem;
  line-height: 1.6;
  text-align: start;
  cursor: pointer;
}
.topic span {
  flex: 1;
  min-width: 0;
}
.topic .pi {
  flex: none;
  color: var(--muted);
  font-size: 0.7rem;
}
.strip::-webkit-scrollbar {
  display: none;
}
.topic:hover {
  background: var(--surface-2);
}
.topic:focus-visible {
  outline-offset: -2px;
}
.topic.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 700;
}
.topic.here {
  background: var(--accent);
  color: var(--accent-text);
}
.topic.here:focus-visible {
  outline-color: var(--accent-text);
  outline-offset: -4px;
}
.topic.on .pi {
  color: inherit;
}
.edge {
  flex: none;
  display: grid;
  place-items: center;
  width: 1.9rem;
  padding: 0;
  border: 0;
  background: var(--surface-2);
  color: var(--accent);
  cursor: pointer;
}
.edge:hover:not(:disabled) {
  background: var(--accent-soft);
}
.edge:disabled {
  color: var(--muted);
  opacity: 0.45;
  cursor: default;
}
@media (prefers-reduced-motion: no-preference) {
  .live .column {
    animation: opened 0.18s ease-out;
  }
  .topic {
    transition:
      background 0.12s,
      color 0.12s;
  }
}
/* a column comes from the one it was opened from */
@keyframes opened {
  from {
    opacity: 0;
    transform: translateX(1.2rem);
  }
}
</style>
