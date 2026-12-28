<script setup lang="ts">
// The options of a search that are not the usual ones (searchOptions.ts `unusual`), each a chip with a cross that makes
// it the usual one again: under the box of بحث نصي and over the hits of the reader's search in its book.
import type { Unusual } from "../searchOptions";

defineProps<{
  options: Unusual[];
  /** the start of the robot ids: `<ids>-<option>`, and `-drop` of its cross */
  ids: string;
}>();
const emit = defineEmits<{ drop: [option: Unusual] }>();
</script>

<template>
  <span
    v-for="o in options"
    :key="o.option"
    class="chip cond"
    :data-robotframework-id="`${ids}-${o.option}`"
  >
    {{ o.label }}
    <button
      type="button"
      class="x"
      title="كالمعتاد"
      :aria-label="'أزل ' + o.label"
      :data-robotframework-id="`${ids}-${o.option}-drop`"
      @click="emit('drop', o)"
    >
      <i class="pi pi-times" />
    </button>
  </span>
</template>
