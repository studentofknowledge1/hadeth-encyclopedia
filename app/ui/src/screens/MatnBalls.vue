<script setup lang="ts">
// The balls of narrators one after another in the tree of the texts (MatnStem.vue, MatnChain.vue), each in the colour of his
// grade and a link to him, with the line that joins it to the one before.
import { computed, inject } from "vue";
import { shownName } from "../chaintree";
import { gradeLabel, NO_VERDICT } from "../grade";
import { open } from "../router";
import { MATNS } from "./matnContext";

const props = defineProps<{
  nodes: number[];
  /** the first of them is the first of the chain: no line comes to it */
  root: boolean;
}>();
const c = inject(MATNS)!;

const balls = computed(() =>
  props.nodes.map((i) => {
    const node = c.tree.value?.nodes[i];
    const who = c.people.value.get(node?.narrator ?? -1);
    const grade = who?.grade ?? NO_VERDICT;
    const madar = c.madars.value.has(i);
    return {
      i,
      narrator: node?.narrator ?? 0,
      // the data's own places for a narrator it does not name (0 and 1) have no page and no card
      named: (node?.narrator ?? 0) > 1,
      grade: grade.grade,
      madar,
      own: node?.own === true,
      cut: node?.cut?.kind ?? null,
      label: [shownName(who), gradeLabel(grade), madar ? "المدار" : ""].filter(Boolean).join("، "),
    };
  }));
const CUT = { mursal: "مرسل", muallaq: "معلق" } as const;
</script>

<template>
  <template
    v-for="(b, k) in balls"
    :key="b.i"
  >
    <span
      class="joint"
      :class="{ own: b.own, cut: b.cut, first: k === 0, root: root && k === 0 }"
      :title="b.cut ? CUT[b.cut] : undefined"
      :data-cut="b.cut"
    />
    <a
      v-if="b.named"
      class="ball gdot"
      :class="[b.grade, { madar: b.madar }]"
      :href="`#/narrator/${b.narrator}`"
      :aria-label="b.label"
      :data-i="b.i"
      :data-grade="b.grade"
      :data-robotframework-id="b.madar ? 'takhreej-madar' : 'takhreej-ball'"
      data-cell
      tabindex="-1"
      @click.prevent="open(`/narrator/${b.narrator}`)"
    />
    <span
      v-else
      class="ball gdot none"
      role="img"
      :aria-label="b.label"
      :title="b.label"
      :data-i="b.i"
      data-grade="none"
      data-robotframework-id="takhreej-ball-unnamed"
      data-cell
      tabindex="-1"
    />
  </template>
</template>

<style scoped>
/* --col a column of the tree, --ball a ball: over them all in TakhreejScreen.vue */
.joint {
  flex: none;
  width: calc(var(--col) - var(--ball));
  height: 2px;
  background: var(--tree-line);
}
/* from the middle of the ball before, under it */
.joint.first {
  position: relative;
  margin-inline-start: calc(var(--ball) / -2);
  width: calc(var(--col) - var(--ball) / 2);
}
.joint.root {
  visibility: hidden;
}
.joint.own {
  background: var(--accent);
}
.joint.cut {
  background: repeating-linear-gradient(90deg, var(--warn) 0 3px, transparent 3px 5px);
}
.ball {
  position: relative;
  z-index: 1;
  width: var(--ball);
  height: var(--ball);
  text-decoration: none;
}
a.ball:hover,
.ball.lit {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}
.ball:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.ball.madar {
  box-shadow:
    0 0 0 1.5px var(--g-ring),
    0 0 0 4px var(--surface),
    0 0 0 6px var(--tree-glow);
}
</style>
