<script setup lang="ts">
/** The search inside a section of المعاجم والفهارس: one field, over the
 *  section's list, that behaves the same in all of them. What is typed is found at each letter, the count under it, and
 *  plain words when there is none; Enter takes the first found (or the one the arrows chose, where the section's list
 *  has them), Escape or the cross empties it, and the list the section starts with is back. */
import { ref, watch } from "vue";
import { vEscapeClears } from "../escapeClears";
import { countedParts, RESULTS } from "../counted";
import { closeRefCard } from "../refCard";
import { pointerAtRest } from "../still";
import NoMatch from "./NoMatch.vue";

const text = defineModel<string>({ required: true });
withDefaults(
  defineProps<{
    placeholder: string;
    /** how many were found; null while they are not known */
    found: number | null;
    /** the word they were found by, when nothing holds the one typed (`filterNear`) */
    as?: string | null;
    busy?: boolean;
    /** the field's robot id; `<ids>-clear` and `<ids>-found` are its cross and its count */
    ids?: string;
    /** the list of what is found, its id and its option chosen by the arrows, for who reads the screen by ear */
    list?: string;
    option?: string;
  }>(),
  { as: null, busy: false, ids: "reference-filter", list: undefined, option: undefined },
);
const emit = defineEmits<{ enter: []; move: [by: 1 | -1] }>();

// the list under a pointer at rest changes as one types: the card of a text gone from it does not stay over the field,
// and what comes under the pointer opens none
watch(text, () => {
  closeRefCard();
  pointerAtRest();
});

const box = ref<HTMLInputElement | null>(null);
function clear(): void {
  text.value = "";
  box.value?.focus();
}
defineExpose({ focus: () => box.value?.focus() });
</script>

<template>
  <div class="section-field">
    <div class="line">
      <i class="pi pi-search" />
      <input
        ref="box"
        v-model="text"
        v-escape-clears
        type="text"
        role="searchbox"
        autocomplete="off"
        class="field"
        :placeholder="placeholder"
        :aria-label="placeholder.replace('…', '')"
        :aria-controls="list"
        :aria-activedescendant="option"
        :data-robotframework-id="ids"
        @keydown.enter.prevent="emit('enter')"
        @keydown.down.prevent="emit('move', 1)"
        @keydown.up.prevent="emit('move', -1)"
      >
      <button
        v-if="text !== ''"
        type="button"
        class="clear"
        title="امسح البحث (Esc)"
        aria-label="امسح البحث"
        :data-robotframework-id="ids + '-clear'"
        @click="clear"
      >
        <i class="pi pi-times" />
      </button>
    </div>
    <div
      v-if="text.trim() !== ''"
      class="said"
      role="status"
    >
      <NoMatch
        v-if="found === 0"
        :query="text"
      />
      <span
        v-else-if="found !== null"
        class="muted"
      ><b
        class="num"
        :data-robotframework-id="ids + '-found'"
        :data-value="found"
      >{{ countedParts(found, RESULTS)[0] }}</b> {{ countedParts(found, RESULTS)[1] }}<template v-if="as"> بلفظ <b data-robotframework-id="found-as">«{{ as }}»</b></template></span>
      <span
        v-else-if="busy"
        class="muted"
      ><i class="pi pi-spin pi-spinner" /> جارٍ البحث…</span>
      <slot />
    </div>
  </div>
</template>

<style scoped>
.section-field {
  margin-bottom: 0.5rem;
  max-width: 34rem;
}
.line {
  position: relative;
}
.line > .pi {
  position: absolute;
  inset-inline-start: 0.7rem;
  top: 50%;
  transform: translateY(-50%);
  color: var(--muted);
  font-size: 0.9rem;
  pointer-events: none;
}
.field {
  width: 100%;
  padding-inline: 2.2rem;
}
.clear {
  position: absolute;
  inset-inline-end: 0.3rem;
  top: 50%;
  transform: translateY(-50%);
  display: grid;
  place-items: center;
  width: 1.7rem;
  height: 1.7rem;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: var(--surface-2);
  color: var(--text);
  cursor: pointer;
}
.clear .pi {
  font-size: 0.75rem;
}
.clear:hover {
  background: var(--accent-soft);
  color: var(--accent);
}
.said {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.1rem 0.8rem;
  padding: 0.25rem 0.3rem 0;
  font-size: 0.88rem;
}
.said :deep(.back) {
  display: inline-flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.1rem 0.6rem;
  border: 1px solid var(--accent);
  border-radius: 1rem;
  background: none;
  color: var(--accent);
  font: inherit;
  cursor: pointer;
}
.said :deep(.back .pi) {
  font-size: 0.8rem;
}
.said :deep(.back:hover) {
  background: var(--accent-soft);
}
.said :deep(.no-match) {
  margin: 0;
  padding: 0;
}
</style>
