<script setup lang="ts">
/** Where بحث نصي searches: one place for the question «in which books?». A button says it («في كل الكتب», «في الصحيحين»,
 *  «في صحيح مسلم») and opens a list under it: all the books, the two Sahihs, the six books, the person's own scopes, then
 *  the books one by one, with a field that finds any of them by name (the arrows move, Enter picks the first found or the
 *  one moved to); one that is not searched, as the commentaries, is offered to be opened. What is not all the books is drawn as the conditions of the search are, with a cross. */
import { computed, nextTick, onBeforeUnmount, ref, shallowRef, useId } from "vue";
import { get, type Schemas } from "../api";
import { filterable, filterBy } from "../arabic";
import { closeOnScroll, place } from "../popover";
import type { ScopeId, SearchPlace } from "../scopes";
import { pointedRows } from "../pointed";
import { pointerAtRest } from "../still";
import { guarded } from "../store";
import BookOffer from "./BookOffer.vue";

const props = defineProps<{ places: SearchPlace[]; scope: ScopeId | null; book: { id: number; title: string } | null }>();
const emit = defineEmits<{ scope: [id: ScopeId | null]; book: [book: { id: number; title: string }] }>();

const chosen = computed(() => props.places.find((p) => p.id === props.scope));
const label = computed(() => (props.book ? `في ${props.book.title}` : (chosen.value?.in ?? "في كل الكتب")));
const narrowed = computed(() => props.book !== null || chosen.value !== undefined);

/** The hadith books, read when the list is first opened. */
const books = shallowRef<Schemas["BookListing"][]>([]);
const HADITH = 2;
async function need(): Promise<void> {
  if (books.value.length === 0) books.value = (await guarded(() => get("/v1/book-categories/{root}/books", { root: HADITH }))) ?? [];
}

interface Row {
  key: string;
  name: string;
  on: boolean;
  pick: () => void;
  /** the first of the books, after the sets of them */
  first: boolean;
}
const rows = computed<Row[]>(() => [
  { key: "all", name: "كل الكتب", on: !narrowed.value, pick: () => emit("scope", null), first: false },
  ...props.places.map((p) => ({ key: `s${p.id}`, name: p.name, on: props.book === null && p.id === props.scope, pick: () => emit("scope", p.id), first: false })),
  ...books.value.map((b, i) => ({
    key: `b${b.book_id}`,
    name: b.title,
    on: props.book?.id === b.book_id,
    pick: () => emit("book", { id: b.book_id, title: b.title }),
    first: i === 0,
  })),
]);
const typed = ref("");
const list = computed(() => filterable(rows.value, (r) => r.name));
const shown = computed(() => (typed.value.trim() === "" ? rows.value : filterBy(list.value, typed.value)));

const id = useId();
const button = ref<HTMLButtonElement | null>(null);
const pop = ref<HTMLElement | null>(null);
const field = ref<HTMLInputElement | null>(null);
const active = ref(0);
const pointer = pointedRows(active);

let stopScroll: (() => void) | null = null;
async function toggled(e: Event): Promise<void> {
  stopScroll?.();
  stopScroll = null;
  if ((e as ToggleEvent).newState !== "open") return void (typed.value = "");
  field.value?.focus();
  await need();
  active.value = Math.max(0, rows.value.findIndex((r) => r.on));
  pointer.still();
  await nextTick();
  if (pop.value === null || button.value === null) return;
  place(pop.value, button.value);
  stopScroll = closeOnScroll(pop.value);
  toActive();
}
onBeforeUnmount(() => stopScroll?.());

const toActive = (): void => pop.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });

function find(): void {
  active.value = 0;
  pointer.still();
}
function pick(r: Row | undefined): void {
  if (r === undefined) return;
  // the list lies over the hits: the one it leaves under the pointer opens no card over the first
  pointerAtRest();
  if (typeof pop.value?.hidePopover === "function") pop.value.hidePopover();
  if (!r.on) r.pick();
}
async function move(by: number): Promise<void> {
  const n = shown.value.length;
  if (n === 0) return;
  pointer.still();
  active.value = (active.value + by + n) % n;
  await nextTick();
  toActive();
}
</script>

<template>
  <span
    class="where"
    :class="{ 'chip cond': narrowed }"
  >
    <button
      ref="button"
      type="button"
      class="open"
      title="اختر الكتب التي يُبحث فيها"
      :popovertarget="id"
      data-robotframework-id="search-books"
    >
      <span class="cut-end">{{ label }}</span>
      <i class="pi pi-chevron-down" />
    </button>
    <button
      v-if="narrowed"
      type="button"
      class="x"
      title="ابحث في كل الكتب"
      aria-label="ابحث في كل الكتب"
      data-robotframework-id="search-books-clear"
      @click="emit('scope', null)"
    >
      <i class="pi pi-times" />
    </button>
    <div
      :id="id"
      ref="pop"
      popover
      class="pop"
      dir="rtl"
      @toggle="toggled"
    >
      <input
        ref="field"
        v-model="typed"
        class="field"
        type="text"
        role="combobox"
        autocomplete="off"
        placeholder="اكتب اسم الكتاب…"
        aria-label="ابحث في كتاب"
        aria-expanded="true"
        aria-autocomplete="list"
        :aria-controls="id + '-list'"
        :aria-activedescendant="shown.length > 0 ? `${id}-${active}` : undefined"
        data-robotframework-id="search-books-find"
        @input="find"
        @keydown.down.prevent="move(1)"
        @keydown.up.prevent="move(-1)"
        @keydown.enter.prevent="pick(shown[active])"
      >
      <ul
        :id="id + '-list'"
        role="listbox"
        aria-label="الكتب التي يُبحث فيها"
      >
        <li
          v-for="(r, i) in shown"
          :id="`${id}-${i}`"
          :key="r.key"
          role="option"
          :aria-selected="i === active"
          :class="{ active: i === active, on: r.on, first: r.first && typed.trim() === '' }"
          data-robotframework-id="search-books-option"
          @mousedown.prevent
          @mousemove="pointer.pointed($event, i)"
          @click="pick(r)"
        >
          {{ r.name }}
        </li>
      </ul>
      <BookOffer
        v-if="shown.length === 0"
        :query="typed"
        say="يُبحث في كتب الحديث وحدها. افتح الكتاب:"
      >
        <p
          class="muted"
          data-robotframework-id="search-books-none"
        >
          لا كتاب بهذا الاسم.
        </p>
      </BookOffer>
    </div>
  </span>
</template>

<style scoped>
.where {
  display: inline-flex;
  align-items: center;
  max-width: 100%;
  vertical-align: middle;
}
.open {
  all: unset;
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  min-width: 0;
  max-width: 22rem;
  cursor: pointer;
  color: var(--accent);
}
.open .pi {
  font-size: 0.7rem;
}
.open:hover > .cut-end,
.open:focus-visible > .cut-end {
  text-decoration: underline;
}
.open:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
  border-radius: 4px;
}
.pop {
  inset: auto;
  margin: 0;
  width: min(20rem, 90vw);
  max-height: min(24rem, 70vh);
  padding: 0.6rem;
  overflow: hidden;
  flex-direction: column;
  gap: 0.4rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
  font-size: 1rem;
}
.pop:popover-open {
  display: flex;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}
li {
  padding: 0.35rem 0.6rem;
  border-radius: 6px;
  cursor: pointer;
}
li.active {
  background: var(--accent-soft);
}
li.on {
  color: var(--accent);
  font-weight: 700;
}
li.first {
  position: relative;
  margin-top: 0.9rem;
}
li.first::before {
  content: "";
  position: absolute;
  inset-inline: 0;
  top: -0.45rem;
  border-top: 1px solid var(--border);
}
p {
  margin: 0.3rem 0.4rem;
}
</style>
