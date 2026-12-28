<script setup lang="ts">
// Picking books from a list: one place for the three pickers (comparison, its narrators, the comments' scopes). A
// button shows the choice (the titles, or past three books how many) and opens, as a popover, the books as checkboxes
// with a filter.
import { computed, onBeforeUnmount, ref, useId } from "vue";
import { closeOnScroll, place } from "../popover";
import { ar } from "../prefs";
import type { Schemas } from "../api";

const props = defineProps<{ options: Schemas["BookListing"][]; placeholder: string }>();
const chosen = defineModel<number[]>({ required: true });
const id = useId();
const button = ref<HTMLButtonElement | null>(null);
const pop = ref<HTMLElement | null>(null);
const filter = ref("");

const shown = computed(() => {
  const f = filter.value.trim();
  return f === "" ? props.options : props.options.filter((b) => b.title.includes(f));
});
const label = computed(() => {
  if (chosen.value.length > 3) return `الكتب المختارة: ${ar(chosen.value.length)}`;
  const titles = props.options.filter((b) => chosen.value.includes(b.book_id)).map((b) => b.title);
  return titles.length ? titles.join("، ") : props.placeholder;
});

let stopScroll: (() => void) | null = null;
function toggled(e: Event): void {
  const open = (e as ToggleEvent).newState === "open";
  stopScroll?.();
  stopScroll = null;
  if (open && pop.value && button.value) {
    place(pop.value, button.value);
    stopScroll = closeOnScroll(pop.value);
  } else filter.value = "";
}
onBeforeUnmount(() => stopScroll?.());

/** A click on the list's own background is no click on the field's label around the picker (which would close it). */
function keep(e: MouseEvent): void {
  if (!(e.target as Element).closest("label, input")) e.preventDefault();
}
</script>

<template>
  <div class="book-picker">
    <button
      ref="button"
      type="button"
      class="field picker-button"
      :popovertarget="id"
    >
      <span
        class="cut-end"
        :class="{ muted: chosen.length === 0 }"
      >{{ label }}</span>
      <i class="pi pi-chevron-down" />
    </button>
    <div
      :id="id"
      ref="pop"
      popover
      class="picker-pop"
      dir="rtl"
      @toggle="toggled"
      @click="keep"
    >
      <input
        v-model="filter"
        class="field"
        placeholder="تصفية"
        aria-label="تصفية الكتب"
      >
      <ul>
        <li
          v-for="b in shown"
          :key="b.book_id"
        >
          <label>
            <input
              v-model="chosen"
              type="checkbox"
              :value="b.book_id"
            >
            {{ b.title }}
          </label>
        </li>
      </ul>
      <p
        v-if="shown.length === 0"
        class="muted"
      >
        لا نتائج
      </p>
    </div>
  </div>
</template>

<style scoped>
.book-picker {
  display: inline-flex;
  min-width: 0;
}
.picker-button {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  width: 100%;
  min-width: 12rem;
  text-align: start;
  cursor: pointer;
}
.picker-pop {
  inset: auto;
  margin: 0;
  width: min(22rem, 90vw);
  max-height: min(24rem, 60vh);
  padding: 0.5rem;
  overflow: hidden;
  flex-direction: column;
  gap: 0.4rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
.picker-pop:popover-open {
  display: flex;
}
.picker-pop ul {
  list-style: none;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}
.picker-pop label {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.3rem 0.4rem;
  border-radius: var(--radius);
  cursor: pointer;
}
.picker-pop label:hover {
  background: var(--surface-2);
}
.picker-pop p {
  margin: 0.3rem 0.4rem;
}
</style>
