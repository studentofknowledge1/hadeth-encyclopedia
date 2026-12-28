<script setup lang="ts" generic="T">
/** A field that finds one of many (a topic among 21,994, a narrator among 30,087) as the person types, and picks it:
 *  type, see, pick. The items are read when the field is first used (`load`), filtered as every list of the app is
 *  (arabic.ts `filterBy`: what was typed first), the first `max` shown under it, each with where it is (`subOf`).
 *  To the keyboard a combobox: the arrows move in the list, Enter picks (the first, unless another is chosen), Escape
 *  closes it, a second Escape empties the field; the field is empty again after a pick, for the next one. `describe`
 *  tells the items shown apart when their texts do not (namesakes among the narrators): asked for those shown, once
 *  the typing pauses, each item once. */
import { computed, reactive, ref, shallowRef, useId, watch } from "vue";
import { filterBy, type Filterable } from "../arabic";
import { num } from "../prefs";
import { pointedRows } from "../pointed";
import { pointerAtRest } from "../still";
import { fail } from "../store";

const props = withDefaults(
  defineProps<{
    load: () => Promise<Filterable<T>>;
    keyOf: (item: T) => number;
    textOf: (item: T) => string;
    subOf?: (item: T) => string;
    describe?: (items: T[]) => Promise<Map<number, string>>;
    /** the narrator an item is: his card beside it (narratorCard.ts) */
    cardOf?: (item: T) => number;
    /** the robot ids: `<ids>-find`, `-options`, `-option`, `-more`, `-none` */
    ids: string;
    label: string;
    placeholder: string;
    max?: number;
  }>(),
  { subOf: undefined, describe: undefined, cardOf: undefined, max: 12 },
);
const emit = defineEmits<{ pick: [item: T] }>();

const list = shallowRef<Filterable<T> | null>(null);
const loading = ref(false);
let reading: Promise<void> | null = null;
function need(): Promise<void> {
  reading ??= (async () => {
    loading.value = true;
    try {
      list.value = await props.load();
    } catch (e) {
      reading = null;
      fail(e);
    } finally {
      loading.value = false;
    }
  })();
  return reading;
}

const text = ref("");
const open = ref(false);
const active = ref(0);
const found = computed(() => (list.value === null || text.value.trim() === "" ? [] : filterBy(list.value, text.value)));
const shown = computed(() => found.value.slice(0, props.max));
const listId = useId();

/** What `describe` said of the items shown so far, by key. */
const described = reactive(new Map<number, string>());
/** The pause in the typing after which the items shown are described. */
const PAUSE = 150;
let describing: ReturnType<typeof setTimeout> | undefined;
watch(shown, (items) => {
  clearTimeout(describing);
  const describe = props.describe;
  const want = items.filter((i) => !described.has(props.keyOf(i)));
  if (describe === undefined || want.length === 0) return;
  describing = setTimeout(() => {
    describe(want).then(
      (m) => m.forEach((v, k) => described.set(k, v)),
      () => undefined,
    );
  }, PAUSE);
});
const sub = (item: T): string => props.subOf?.(item) ?? described.get(props.keyOf(item)) ?? "";
const optionId = (i: number): string => `${listId}-${i}`;

const { still, pointed } = pointedRows(active);

function typed(): void {
  void need();
  open.value = true;
  active.value = 0;
  still();
}

function pick(item: T | undefined): void {
  if (item === undefined) return;
  // the list lies over the hits: the one it leaves under the pointer opens no card over the first
  pointerAtRest();
  emit("pick", item);
  text.value = "";
  open.value = false;
  active.value = 0;
}

function key(e: KeyboardEvent): void {
  const n = shown.value.length;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    if (n === 0) return;
    e.preventDefault();
    still();
    if (!open.value) open.value = true;
    else active.value = (active.value + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
  } else if (e.key === "Enter") {
    // inside the search's form: a pick, not a search
    e.preventDefault();
    if (open.value) pick(shown.value[active.value]);
  } else if (e.key === "Escape") {
    if (open.value && text.value !== "") open.value = false;
    else text.value = "";
    e.stopPropagation();
  }
}
</script>

<template>
  <div class="finder">
    <input
      v-model="text"
      class="field"
      type="search"
      role="combobox"
      autocomplete="off"
      :aria-label="label"
      :placeholder="placeholder"
      :aria-expanded="open && text.trim() !== ''"
      :aria-controls="listId"
      aria-autocomplete="list"
      :aria-activedescendant="open && shown.length > 0 ? optionId(active) : undefined"
      :data-robotframework-id="ids + '-find'"
      @focus="need"
      @input="typed"
      @keydown="key"
      @blur="open = false"
    >
    <div
      v-if="open && text.trim() !== ''"
      class="drop card"
      data-card-beside
    >
      <p
        v-if="loading"
        class="muted note"
      >
        <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
      </p>
      <p
        v-else-if="shown.length === 0"
        class="muted note"
        :data-robotframework-id="ids + '-none'"
      >
        لا نتائج لـ «{{ text.trim() }}».
      </p>
      <ul
        v-else
        :id="listId"
        role="listbox"
        :aria-label="label"
        :data-robotframework-id="ids + '-options'"
      >
        <li
          v-for="(item, i) in shown"
          :id="optionId(i)"
          :key="keyOf(item)"
          role="option"
          :aria-selected="i === active"
          :class="{ on: i === active }"
          :data-card-of="cardOf?.(item)"
          :data-robotframework-id="ids + '-option'"
          @mousedown.prevent
          @mousemove="pointed($event, i)"
          @click="pick(item)"
        >
          <span class="name">{{ textOf(item) }}</span>
          <span
            v-if="sub(item) !== ''"
            class="sub muted"
          >{{ sub(item) }}</span>
        </li>
      </ul>
      <p
        v-if="!loading && found.length > shown.length"
        class="muted note more"
        :data-robotframework-id="ids + '-more'"
      >
        و{{ num(found.length - shown.length) }} غيرها: زد كلمة لتضييقها.
      </p>
    </div>
  </div>
</template>

<style scoped>
.finder {
  position: relative;
  min-width: 16rem;
  flex: 1;
}
.finder .field {
  width: 100%;
}
.drop {
  position: absolute;
  inset-inline: 0;
  top: calc(100% + 0.25rem);
  z-index: 20;
  padding: 0.3rem;
  max-height: 22rem;
  overflow-y: auto;
  box-shadow: var(--shadow, 0 6px 24px rgb(0 0 0 / 0.18));
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  flex-direction: column;
  padding: 0.35rem 0.6rem;
  border-radius: 6px;
  cursor: pointer;
}
li.on {
  background: var(--accent-soft);
}
.name {
  font-family: var(--text-font);
  font-size: 1.1rem;
}
li.on .name {
  color: var(--accent);
}
.sub {
  font-size: 0.82rem;
}
.note {
  margin: 0;
  padding: 0.4rem 0.6rem;
  font-size: 0.9rem;
}
.more {
  border-top: 1px solid var(--border);
}
</style>
