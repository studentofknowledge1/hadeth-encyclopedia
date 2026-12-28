<script setup lang="ts" generic="T extends string | number | null">
// One choice of a list (a book, a category, a scope), in the place of the webview's own <select>, whose list has the
// system's looks and cannot be typed in. A button shows the choice and opens the options as a popover, over a dialog
// too; more than FEW of them have a field over them that filters as every list of the app does (arabic.ts `filterBy`:
// no need of the hamza or the vowels). To the keyboard a combobox: the arrows, Enter or Space open it; in it the arrows
// move, Enter picks, Escape closes it as it was, Tab goes on to what follows the button.
import { computed, nextTick, onBeforeUnmount, ref, useId } from "vue";
import { filterable, filterBy } from "../arabic";
import { pointedRows } from "../pointed";
import { closeOnScroll, place } from "../popover";
import { pointerAtRest } from "../still";

export interface Option<V> {
  value: V;
  label: string;
  /** how deep it stands in a tree of options */
  depth?: number;
}

const props = defineProps<{
  options: readonly Option<T>[];
  /** what is chosen here, to a screen reader */
  label: string;
  /** what the button says while nothing is chosen */
  placeholder?: string;
  disabled?: boolean;
  /** the robot ids: `<ids>` the button, `<ids>-list`, `-find`, `-option`, `-none` */
  ids: string;
}>();
const chosen = defineModel<T>({ required: true });

/** Up to so many options are seen at a glance: no field over them. */
const FEW = 8;
const listId = useId();
const optionId = (i: number): string => `${listId}-${i}`;
const button = ref<HTMLButtonElement | null>(null);
const pop = ref<HTMLElement | null>(null);
const field = ref<HTMLInputElement | null>(null);
const list = ref<HTMLElement | null>(null);

const open = ref(false);
const text = ref("");
const active = ref(0);
const long = computed(() => props.options.length > FEW);
const ready = computed(() => filterable(props.options, (o) => o.label));
const shown = computed(() => filterBy(ready.value, text.value));
const said = computed(() => props.options.find((o) => o.value === chosen.value)?.label);
const activeId = computed(() => (open.value && shown.value.length > 0 ? optionId(active.value) : undefined));
const { still, pointed } = pointedRows(active);

async function showActive(): Promise<void> {
  await nextTick();
  list.value?.children[active.value]?.scrollIntoView({ block: "nearest" });
}

let stopScroll: (() => void) | null = null;
async function toggled(e: Event): Promise<void> {
  open.value = (e as ToggleEvent).newState === "open";
  stopScroll?.();
  stopScroll = null;
  if (!open.value || pop.value === null || button.value === null) {
    text.value = "";
    return;
  }
  active.value = Math.max(0, props.options.findIndex((o) => o.value === chosen.value));
  still();
  pop.value.style.minWidth = `${button.value.offsetWidth}px`;
  pop.value.style.width = "";
  place(pop.value, button.value);
  // as wide as all its options, also while few of them are left
  pop.value.style.width = `${pop.value.offsetWidth}px`;
  stopScroll = closeOnScroll(pop.value);
  (field.value ?? list.value)?.focus({ preventScroll: true });
  await showActive();
}
onBeforeUnmount(() => stopScroll?.());

function close(): void {
  pop.value?.hidePopover();
  button.value?.focus({ preventScroll: true });
}

function pick(o: Option<T> | undefined): void {
  if (o === undefined) return;
  // what the list leaves under the pointer opens no card
  pointerAtRest();
  chosen.value = o.value;
  close();
}

async function typed(): Promise<void> {
  active.value = 0;
  still();
  await showActive();
  if (pop.value !== null && button.value !== null) place(pop.value, button.value);
}

function openKey(e: KeyboardEvent): void {
  if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
  e.preventDefault();
  pop.value?.showPopover();
}

function key(e: KeyboardEvent): void {
  const n = shown.value.length;
  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    if (n === 0) return;
    still();
    active.value = (active.value + (e.key === "ArrowDown" ? 1 : n - 1)) % n;
    void showActive();
  } else if (e.key === "Enter" || (e.key === " " && !long.value)) {
    // in a form: a pick, and not its sending
    e.preventDefault();
    pick(shown.value[active.value]);
  } else if (e.key === "Escape") {
    // the list alone closes, not the dialog it is in
    e.preventDefault();
    e.stopPropagation();
    close();
  } else if (e.key === "Tab") close();
}
</script>

<template>
  <div class="option-picker">
    <button
      ref="button"
      type="button"
      class="field shows"
      role="combobox"
      aria-haspopup="listbox"
      :aria-label="label"
      :aria-expanded="open"
      :aria-controls="listId"
      :disabled="disabled"
      :popovertarget="`${listId}-pop`"
      :title="said"
      :data-robotframework-id="ids"
      @keydown="openKey"
    >
      <span
        class="cut-end"
        :class="{ muted: said === undefined }"
      >{{ said ?? placeholder }}</span>
      <i class="pi pi-chevron-down" />
    </button>
    <!-- a click in it is none on a label around the picker, which would press the button again -->
    <div
      :id="`${listId}-pop`"
      ref="pop"
      popover
      class="options"
      dir="rtl"
      @toggle="toggled"
      @click.prevent
      @keydown="key"
    >
      <input
        v-if="long"
        ref="field"
        v-model="text"
        class="field"
        role="combobox"
        autocomplete="off"
        placeholder="اكتب لتصفية القائمة"
        aria-expanded="true"
        aria-autocomplete="list"
        :aria-label="label"
        :aria-controls="listId"
        :aria-activedescendant="activeId"
        :data-robotframework-id="`${ids}-find`"
        @input="typed"
      >
      <ul
        :id="listId"
        ref="list"
        role="listbox"
        :tabindex="long ? undefined : -1"
        :aria-label="label"
        :aria-activedescendant="long ? undefined : activeId"
        :data-robotframework-id="`${ids}-list`"
      >
        <li
          v-for="(o, i) in shown"
          :id="optionId(i)"
          :key="String(o.value)"
          role="option"
          :aria-selected="o.value === chosen"
          :class="{ on: i === active }"
          :style="o.depth ? { paddingInlineStart: `${0.6 + o.depth * 1.1}rem` } : undefined"
          :data-robotframework-id="`${ids}-option`"
          @mousedown.prevent
          @mousemove="pointed($event, i)"
          @click="pick(o)"
        >
          <span>{{ o.label }}</span>
          <i
            v-if="o.value === chosen"
            class="pi pi-check"
          />
        </li>
      </ul>
      <p
        v-if="shown.length === 0"
        class="muted"
        :data-robotframework-id="`${ids}-none`"
      >
        {{ text.trim() === "" ? "القائمة فارغة" : "لا نتائج" }}
      </p>
    </div>
  </div>
</template>

<style scoped>
.option-picker {
  display: inline-flex;
  min-width: 0;
  max-width: 100%;
}
.shows {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.6rem;
  width: 100%;
  text-align: start;
  cursor: pointer;
}
.shows:disabled {
  opacity: 0.6;
  cursor: default;
}
.shows .pi {
  flex: none;
  font-size: 0.8rem;
  color: var(--muted);
}
.options {
  inset: auto;
  margin: 0;
  max-width: calc(100vw - 1rem);
  max-height: min(24rem, 60vh);
  padding: 0.4rem;
  overflow: hidden;
  flex-direction: column;
  gap: 0.4rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
.options:popover-open {
  display: flex;
}
.options .field {
  flex: none;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  outline: none;
}
li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.8rem;
  padding: 0.35rem 0.6rem;
  border-radius: 6px;
  cursor: pointer;
}
li.on {
  background: var(--accent-soft);
}
li[aria-selected="true"] {
  color: var(--accent);
}
li .pi {
  flex: none;
  font-size: 0.8rem;
}
.options p {
  margin: 0.3rem 0.6rem;
}
</style>
