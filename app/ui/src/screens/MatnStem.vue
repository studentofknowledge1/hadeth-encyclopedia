<script setup lang="ts">
// A branch of the tree of the texts (TakhreejScreen.vue): the balls of narrators one after another, each in the colour of
// his grade, then the texts that end at the last and the branches from him. The balls stay in view beside the texts as
// they scroll (sticky), as beads on the line of their branch: the chain of the text read is always whole over it.
import { computed, inject } from "vue";
import { shownName } from "../chaintree";
import { gradeLabel, NO_VERDICT } from "../grade";
import type { Stem } from "../matntree";
import { open } from "../router";
import MatnRow from "./MatnRow.vue";
import { MATNS } from "./matnContext";

const props = defineProps<{ stem: Stem }>();
const c = inject(MATNS)!;

/** A branch that ends in one text: the balls and the text in one line, no branch under them. */
const leaf = computed(() => props.stem.stems.length === 0 && props.stem.rows.length === 1);
const after = computed(() => props.stem.depth + props.stem.nodes.length);

const balls = computed(() =>
  props.stem.nodes.map((i) => {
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
/** The balls before are over the lines that start under them. */
const over = (depth: number): number => c.levels.value + 1 - depth;
const CUT = { mursal: "مرسل", muallaq: "معلق" } as const;
</script>

<template>
  <li class="stem">
    <div
      class="balls"
      :class="{ leaf }"
      :style="{ '--columns': leaf ? c.levels.value - stem.depth : stem.nodes.length, zIndex: over(stem.depth) }"
    >
      <template
        v-for="(b, k) in balls"
        :key="b.i"
      >
        <span
          class="joint"
          :class="{ own: b.own, cut: b.cut, first: k === 0, root: stem.depth === 0 && k === 0 }"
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
.joint {
  flex: none;
  width: calc(var(--col) - var(--ball));
  height: 2px;
  background: var(--tree-line);
}
/* from the middle of the ball before, under it */
.joint.first,
.line.first {
  position: relative;
  margin-inline-start: calc(var(--ball) / -2);
}
.joint.first {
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
.line {
  flex: 1;
  height: 1px;
  background: var(--border);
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
