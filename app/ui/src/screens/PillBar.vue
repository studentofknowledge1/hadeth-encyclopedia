<script setup lang="ts">
/** A row of pills that wraps onto more lines instead of hiding what does not fit: every section is visible at once.
 * The keys of a tab list: one tab stop, the arrows move to the next pill (the left one first, the row being right to
 * left) and choose it, Home and End go to the first and the last. */
const props = defineProps<{ items: { value: string; label: string; count?: string; id?: string }[]; modelValue: string }>();
const emit = defineEmits<{ "update:modelValue": [value: string] }>();

function key(e: KeyboardEvent): void {
  const at = props.items.findIndex((i) => i.value === props.modelValue);
  const last = props.items.length - 1;
  const to =
    e.key === "ArrowLeft" ? (at + 1) % (last + 1)
    : e.key === "ArrowRight" ? (at - 1 + last + 1) % (last + 1)
    : e.key === "Home" ? 0
    : e.key === "End" ? last
    : -1;
  const next = props.items[to];
  if (next === undefined) return;
  e.preventDefault();
  emit("update:modelValue", next.value);
  const pills = (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[role=tab]");
  pills[to]?.focus();
}
</script>

<template>
  <div
    class="pills"
    role="tablist"
    @keydown="key"
  >
    <button
      v-for="i in items"
      :key="i.value"
      type="button"
      role="tab"
      class="pill"
      :class="{ on: modelValue === i.value }"
      :aria-selected="modelValue === i.value"
      :tabindex="modelValue === i.value || (i === items[0] && !items.some((x) => x.value === modelValue)) ? 0 : -1"
      :data-robotframework-id="i.id"
      @click="emit('update:modelValue', i.value)"
    >
      {{ i.label }}<span
        v-if="i.count !== undefined"
        class="n num"
      >{{ i.count }}</span>
    </button>
  </div>
</template>

<style scoped>
.pills {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
  margin-bottom: 0.8rem;
}
.pill {
  font: inherit;
  font-size: 0.95rem;
  padding: 0.35rem 1rem;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--text);
  cursor: pointer;
}
.pill:hover {
  border-color: var(--accent);
}
.pill.on {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--accent-text);
  font-weight: 600;
}
.n {
  margin-inline-start: 0.4rem;
  font-size: 0.8rem;
  opacity: 0.85;
}
</style>
