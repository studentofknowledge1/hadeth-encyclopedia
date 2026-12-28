<script setup lang="ts">
/** What the search inside a section found at every level of its tree (SectionField.vue): each with where it is, the path
 *  from the top under its name; a click picks it. A page at a time, as every long list. */
import { nextTick, ref, watch } from "vue";
import { PAGE_SIZE } from "../pager";
import ListPager from "./ListPager.vue";

/** A name, and the narrator it is, whose card it then has (narratorCard.ts). */
export interface Named {
  label: string;
  narrator?: number | null;
}
export interface SectionHit extends Named {
  key: number | string;
  /** where it is: what is above it, from the top */
  above: Named[];
}

const props = defineProps<{
  hits: readonly SectionHit[];
  total: number;
  /** the one the arrows chose, and the one picked last */
  active: number;
  picked?: number | string | null;
  id: string;
}>();
const emit = defineEmits<{ pick: [at: number] }>();
const page = defineModel<number>("page", { required: true });
const list = ref<HTMLElement | null>(null);

// the one the arrows chose stays in sight
watch(
  () => props.active,
  () => void nextTick(() => list.value?.querySelector(".on")?.scrollIntoView({ block: "nearest" })),
);
defineExpose({ list });
</script>

<template>
  <div
    class="found"
    data-card-beside
    data-robotframework-id="reference-hits"
  >
    <ul
      :id="id"
      ref="list"
      role="listbox"
      aria-label="نتائج البحث في القسم"
    >
      <li
        v-for="(h, i) in hits"
        :id="`${id}-${i}`"
        :key="h.key"
        role="option"
        :aria-selected="i === active"
        :class="{ on: i === active, opened: h.key === picked }"
        :data-id="h.key"
        data-robotframework-id="reference-hit"
        @click="emit('pick', i)"
      >
        <span
          class="name"
          :data-card-of="h.narrator || undefined"
        >{{ h.label }}</span>
        <span
          v-if="h.above.length > 0"
          class="where muted"
          data-robotframework-id="reference-hit-where"
        ><template
          v-for="(a, j) in h.above"
          :key="j"
        ><span
          v-if="j > 0"
          class="sep"
        > › </span><span :data-card-of="a.narrator || undefined">{{ a.label }}</span></template></span>
      </li>
    </ul>
    <ListPager
      v-model:page="page"
      :total="total"
      :size="PAGE_SIZE"
      :top="list"
      label="صفحات نتائج القسم"
      data-robotframework-id="reference-hits-pager"
    />
  </div>
</template>

<style scoped>
.found {
  overflow: auto;
  min-height: 0;
  container: found / inline-size;
}
ul {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  padding: 0.3rem 0.6rem;
  border-radius: 6px;
  cursor: pointer;
}
li:hover {
  background: var(--surface-2);
}
li.on {
  background: var(--accent-soft);
}
li.on .name {
  color: var(--accent);
}
.name {
  font-family: var(--text-font);
  font-size: 1.1rem;
  line-height: 1.7;
}
.where {
  font-size: 0.85rem;
  line-height: 1.7;
}
/* where there is the room (المواضيع), a line each: the name, and where it is beside it */
@container found (min-width: 46rem) {
  li {
    flex-direction: row;
    align-items: baseline;
    gap: 1.2rem;
  }
  .name {
    flex: 0 0 38%;
  }
  .where {
    font-size: 0.95rem;
  }
}
</style>
