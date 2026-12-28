<script setup lang="ts" generic="T extends string">
/** One of a few: a row of joined buttons, the chosen one filled. A radio group to the keyboard: one tab stop, the arrows
 * move to the next choice and take it (the left one first, the row being right to left), Home and End the first and
 * the last. Each choice is found by `<ids>-<value>` (a space in the value made a dash). */
const props = defineProps<{
  options: readonly { value: T; label: string; title?: string; font?: string }[];
  modelValue: T;
  ids?: string;
  small?: boolean;
}>();
const emit = defineEmits<{ "update:modelValue": [value: T] }>();

function key(e: KeyboardEvent): void {
  const at = props.options.findIndex((o) => o.value === props.modelValue);
  const count = props.options.length;
  const to =
    e.key === "ArrowLeft" || e.key === "ArrowDown" ? (at + 1) % count
    : e.key === "ArrowRight" || e.key === "ArrowUp" ? (at - 1 + count) % count
    : e.key === "Home" ? 0
    : e.key === "End" ? count - 1
    : -1;
  const next = props.options[to];
  if (next === undefined) return;
  e.preventDefault();
  emit("update:modelValue", next.value);
  (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[role=radio]")[to]?.focus();
}
</script>

<template>
  <div
    class="choice"
    :class="{ small }"
    role="radiogroup"
    @keydown="key"
  >
    <button
      v-for="(o, i) in options"
      :key="o.value"
      type="button"
      role="radio"
      :class="{ on: o.value === modelValue }"
      :aria-checked="o.value === modelValue"
      :tabindex="o.value === modelValue || (i === 0 && !options.some((x) => x.value === modelValue)) ? 0 : -1"
      :title="o.title"
      :style="o.font ? { fontFamily: `'${o.font}'` } : undefined"
      :data-robotframework-id="ids ? `${ids}-${o.value.replace(' ', '-')}` : undefined"
      @click="emit('update:modelValue', o.value)"
    >
      {{ o.label }}
    </button>
  </div>
</template>

<style scoped>
.choice {
  display: inline-flex;
  flex-wrap: wrap;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--surface-2);
  padding: 2px;
  gap: 2px;
}
button {
  font: inherit;
  padding: 0.4rem 0.9rem;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: var(--text-2);
  cursor: pointer;
  white-space: nowrap;
}
button:hover:not(.on) {
  color: var(--text);
}
button.on {
  background: var(--surface);
  color: var(--accent);
  font-weight: 600;
  box-shadow: 0 1px 2px rgb(0 0 0 / 12%);
}
.small button {
  padding: 0.25rem 0.7rem;
  font-size: 0.875rem;
}
</style>
