<script setup lang="ts">
// A branch of the tree of the texts (TakhreejScreen.vue): the balls of narrators one after another, each in the colour of
// his grade, then the texts that end at the last and the branches from him. The balls stay in view beside the texts as
// they scroll (sticky), as beads on the line of their branch: the chain of the text read is always whole over it.
import { computed, inject } from "vue";
import type { Stem } from "../matntree";
import MatnBalls from "./MatnBalls.vue";
import MatnRow from "./MatnRow.vue";
import { MATNS } from "./matnContext";

const props = defineProps<{ stem: Stem }>();
const c = inject(MATNS)!;

/** A branch that ends in one text: the balls and the text in one line, no branch under them. */
const leaf = computed(() => props.stem.stems.length === 0 && props.stem.rows.length === 1);
const after = computed(() => props.stem.depth + props.stem.nodes.length);

/** The balls before are over the lines that start under them. */
const over = (depth: number): number => c.levels.value + 1 - depth;
</script>

<template>
  <li class="stem">
    <div
      class="balls"
      :class="{ leaf }"
      :style="{ '--columns': leaf ? c.levels.value - stem.depth : stem.nodes.length, zIndex: over(stem.depth) }"
    >
      <MatnBalls
        :nodes="stem.nodes"
        :root="stem.depth === 0"
      />
      <span
        v-if="leaf"
        class="line"
      />
    </div>
    <MatnRow
      v-if="leaf"
      :row="stem.rows[0]!"
    />
    <ul
      v-else
      class="from"
    >
      <li
        v-for="r in stem.rows"
        :key="r.key"
        class="stem"
      >
        <div
          class="balls leaf"
          :style="{ '--columns': c.levels.value - after, zIndex: over(after) }"
        >
          <span class="line first" />
        </div>
        <MatnRow :row="r" />
      </li>
      <MatnStem
        v-for="s in stem.stems"
        :key="s.nodes[0]"
        :stem="s"
      />
    </ul>
  </li>
</template>

<style scoped>
/* --col a column of the tree, --ball a ball, --head where the line of a row is: over them all in TakhreejScreen.vue */
.from {
  flex: 1;
  min-width: 0;
  margin: 0;
  padding: 0;
  list-style: none;
}
.stem {
  position: relative;
  display: flex;
  align-items: flex-start;
}
/* the line down from the ball before, along the branches from him: it stops at the last */
.from > .stem::before {
  content: "";
  position: absolute;
  inset-inline-start: calc(var(--ball) / -2 - 1px);
  top: 0;
  bottom: 0;
  width: 2px;
  background: var(--tree-line);
}
.from > .stem:first-child::before {
  top: var(--head);
}
.from > .stem:last-child::before {
  bottom: auto;
  height: var(--head);
}
.from > .stem:only-child::before {
  display: none;
}
.balls {
  position: sticky;
  top: var(--bar, 0);
  flex: none;
  display: flex;
  align-items: center;
  width: calc(var(--columns) * var(--col));
  height: calc(2 * var(--head));
}
/* the last ball of the longest chain does not touch the texts */
.balls.leaf {
  width: calc(var(--columns) * var(--col) + 0.6rem);
}
/* from the middle of the ball before, under it */
.line.first {
  position: relative;
  margin-inline-start: calc(var(--ball) / -2);
}
.line {
  flex: 1;
  height: 1px;
  background: var(--border);
}
</style>
