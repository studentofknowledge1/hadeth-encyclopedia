<script setup lang="ts">
/** The way to the topic shown, in one line, over its texts: their title while the columns are in sight, and what is left of
 *  the columns while the person reads: it stays at the top as the texts go up under it. Each topic of it is a link; the
 *  button brings the columns back. */
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import type { Topic } from "../subjects";

const props = defineProps<{ way: readonly Topic[]; reading: boolean }>();
const emit = defineEmits<{ open: [id: number]; all: []; columns: [] }>();

const line = ref<HTMLElement | null>(null);
/** A way longer than the line shows its end, the topic itself, and fades where it goes on. */
const cut = ref(false);
async function toEnd(): Promise<void> {
  await nextTick();
  const el = line.value;
  if (el === null) return;
  el.scrollLeft = el.clientWidth - el.scrollWidth;
  cut.value = el.scrollWidth > el.clientWidth + 1;
}
let watched: ResizeObserver | undefined;
onMounted(() => {
  void toEnd();
  if (typeof ResizeObserver === "undefined" || line.value === null) return;
  watched = new ResizeObserver(() => void toEnd());
  watched.observe(line.value);
});
onBeforeUnmount(() => watched?.disconnect());
watch(() => props.way, toEnd);
</script>

<template>
  <div
    class="path"
    :class="{ reading }"
    data-robotframework-id="subjects-path"
  >
    <a
      href="#/subjects"
      class="all"
      title="المواضيع الرئيسة"
      aria-label="المواضيع الرئيسة"
      data-robotframework-id="subjects-path-all"
      @click.prevent="emit('all')"
    ><i class="pi pi-th-large" /></a>
    <nav
      ref="line"
      class="line"
      :class="{ cut }"
      aria-label="موضع هذا الموضوع"
    >
      <template
        v-for="(t, i) in way"
        :key="t.id"
      >
        <i
          v-if="i > 0"
          class="pi pi-angle-left sep"
          aria-hidden="true"
        />
        <a
          v-if="i < way.length - 1"
          class="part cut-end"
          :class="{ short: t.title.length < 12 }"
          :href="`#/subjects/${t.id}`"
          data-robotframework-id="subjects-path-part"
          :data-id="t.id"
          @click.prevent="emit('open', t.id)"
        >{{ t.title }}</a>
        <h3
          v-else
          class="cut-end"
          data-robotframework-id="subjects-title"
          :data-id="t.id"
        >
          {{ t.title }}
        </h3>
      </template>
    </nav>
    <button
      type="button"
      class="btn btn-small btn-outlined"
      title="أظهر أعمدة المواضيع"
      data-robotframework-id="subjects-columns-show"
      :disabled="!reading"
      @click="emit('columns')"
    >
      <i class="pi pi-angle-double-up" />
      الأعمدة
    </button>
  </div>
</template>

<style scoped>
.path {
  position: sticky;
  top: 0;
  z-index: 3;
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding-block: 0.45rem;
  border-bottom: 1px solid transparent;
  background: var(--bg);
}
/* the sides of the texts going under it, their shadow with them, are covered too */
.path.reading {
  border-bottom-color: var(--border);
  box-shadow:
    -0.6rem 0 var(--bg),
    0.6rem 0 var(--bg),
    0 6px 10px -8px rgb(0 0 0 / 30%);
}
.line {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.4rem;
  overflow-x: auto;
  overflow-y: hidden;
  scrollbar-width: none;
}
.line.cut {
  mask-image: linear-gradient(to left, transparent, #000 2.5rem);
}
.line::-webkit-scrollbar {
  display: none;
}
.all {
  flex: none;
  display: grid;
  place-items: center;
  width: 2rem;
  height: 2rem;
  border-radius: 6px;
}
.all:hover {
  background: var(--accent-soft);
  text-decoration: none;
}
.sep {
  flex: none;
  color: var(--muted);
  font-size: 0.8rem;
}
.part {
  flex: 0 1 auto;
  min-width: 4.5rem;
  font-family: var(--text-font);
  font-size: 1.1rem;
}
/* a short one is not worth a cut */
.part.short {
  flex-shrink: 0;
  min-width: 0;
}
h3 {
  flex: 0 0 auto;
  max-width: 100%;
  font-family: var(--text-font);
  font-size: 1.35rem;
  line-height: 1.7;
}
.btn {
  flex: none;
}
/* its place is kept: the line is the same as the columns go */
.btn:disabled {
  visibility: hidden;
}
</style>
