<script setup lang="ts">
// A narration in the tree of the texts on a phone held upright (TakhreejScreen.vue), where the tree's columns would leave
// its text a word or two a line: the balls of its whole chain in a row of their own, and under them its reference and its
// text at the full width. No line joins it to the others.
import { computed, inject } from "vue";
import type { Row } from "../matntree";
import MatnBalls from "./MatnBalls.vue";
import MatnRow from "./MatnRow.vue";
import { MATNS } from "./matnContext";

const props = defineProps<{ row: Row }>();
const c = inject(MATNS)!;
/** Hundreds of chains of some hadiths: drawn as their texts are, near the view. */
const near = computed(() => c.near.has(props.row.key));
</script>

<template>
  <li
    class="chain"
    :data-chain="row.key"
    data-robotframework-id="takhreej-chain"
  >
    <div
      class="balls"
      :style="{ '--n': row.path.length }"
    >
      <MatnBalls
        v-if="near"
        :nodes="row.path"
        root
      />
    </div>
    <MatnRow :row="row" />
  </li>
</template>

<style scoped>
/* a place of the width for each ball, for a finger: they fill it side by side, and a chain too long for the line goes on in
   the next */
.chain {
  --ball: 1.05rem;
  --tall: 2.5rem;
  container-type: inline-size;
}
.balls {
  --col: clamp(1.7rem, calc((100cqi - 0.8rem) / var(--n)), 2.6rem);
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  min-height: var(--tall);
  padding-inline: 0.6rem 0.2rem;
}
.balls :deep(.joint.root) {
  display: none;
}
.balls :deep(.ball) {
  margin-block: calc((var(--tall) - var(--ball)) / 2);
}
.balls :deep(.ball)::before {
  content: "";
  position: absolute;
  inset: calc((var(--ball) - var(--tall)) / 2) calc((var(--ball) - var(--col)) / 2);
}
.chain :deep(.mrow) {
  padding-top: 0;
}
</style>
