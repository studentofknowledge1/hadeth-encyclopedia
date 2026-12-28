<script setup lang="ts">
// «الألوان» of شجرة الأسانيد and شجرة المتون: a button that opens what their colours and lines mean, so that the
// explanation takes no room of the tree. A popover of the platform: Escape, a click outside and
// the button itself close it. What else a narrow line has no room for goes in its slot.
import { onBeforeUnmount, ref, useId } from "vue";
import { GRADE_LABEL, GRADES } from "../grade";
import { closeOnScroll, place } from "../popover";
import GradeDot from "./GradeDot.vue";

const id = useId();
const button = ref<HTMLButtonElement | null>(null);
const pop = ref<HTMLElement | null>(null);
const open = ref(false);

let stopScroll: (() => void) | null = null;
function toggled(e: Event): void {
  open.value = (e as ToggleEvent).newState === "open";
  stopScroll?.();
  stopScroll = null;
  if (!open.value || pop.value === null || button.value === null) return;
  place(pop.value, button.value);
  stopScroll = closeOnScroll(pop.value);
}
onBeforeUnmount(() => stopScroll?.());
</script>

<template>
  <div class="tree-legend">
    <button
      ref="button"
      type="button"
      class="btn btn-text btn-small"
      :aria-expanded="open"
      :aria-controls="id"
      :popovertarget="id"
      data-robotframework-id="tree-legend"
    >
      <i class="pi pi-palette" />
      الألوان
    </button>
    <div
      :id="id"
      ref="pop"
      class="says"
      popover="auto"
      data-robotframework-id="tree-legend-list"
      @toggle="toggled"
    >
      <slot />
      <ul aria-label="درجة الراوي في تقريب التهذيب">
        <li
          v-for="g in GRADES"
          :key="g"
        >
          <GradeDot :verdict="{ grade: g, rank: null, by: null, from: null }" />{{ GRADE_LABEL[g] }}
        </li>
        <li><span class="own" />سند هذا الحديث</li>
        <li><span class="madar" />المدار</li>
        <li><span class="cut" />منقطع: مرسل أو معلق</li>
      </ul>
    </div>
  </div>
</template>

<style scoped>
.tree-legend {
  display: inline-flex;
  flex: none;
}
.says {
  inset: auto;
  margin: 0;
  max-width: calc(100vw - 1rem);
  padding: 0.7rem 0.9rem;
  overflow-y: auto;
  font-size: 0.9rem;
  background: var(--surface);
  color: var(--text);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  box-shadow: var(--shadow);
}
/* two columns: all of it in a low window at a large interface size */
ul {
  display: grid;
  grid-template-rows: repeat(6, auto);
  grid-auto-flow: column;
  gap: 0.35rem 1.4rem;
  margin: 0;
  padding: 0;
  list-style: none;
}
li {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}
/* the signs one under another, whatever their width */
li > span {
  flex: none;
  margin-inline: calc((1.6rem - var(--sign)) / 2);
}
li > .gdot {
  --sign: 0.95rem;
}
.own {
  --sign: 1.4rem;
  width: var(--sign);
  height: 3px;
  border-radius: 2px;
  background: var(--accent);
}
.madar {
  --sign: 0.9rem;
  width: var(--sign);
  height: var(--sign);
  border-radius: 50%;
  border: 2px solid var(--tree-glow);
}
.cut {
  --sign: 1.6rem;
  width: var(--sign);
  border-top: 2px dashed var(--warn);
}
</style>
