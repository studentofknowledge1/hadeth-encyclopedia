<script setup lang="ts">
// A commentary of «الشرح» as a line of its list: its part and page, a reference as everywhere (ReferenceLink.vue), and
// its opening words, which open the whole text under the line and close it. The text is read when it is first opened:
// all those of a hadith can be over a megabyte. While it is open its line stays at the top of the page, to close it
// from anywhere in it.
import { nextTick, ref, watch } from "vue";
import { get } from "../api";
import { placeText } from "../refCard";
import { guarded } from "../store";
import PieceText from "./PieceText.vue";
import ReferenceLink from "./ReferenceLink.vue";

const props = defineProps<{ node: number; book: string; part: number | null; page: number | null; opening: string }>();

/** Asked open: kept by the panel, so that it is open again when the tab is shown again. */
const open = defineModel<boolean>("open", { default: false });

const line = ref<HTMLElement | null>(null);
/** Its text is there to be shown. */
const shown = ref(false);
/** The text, once read. */
const content = ref<string | null>();
const busy = ref(false);

async function toggle(): Promise<void> {
  if (busy.value) return;
  // asked before: the panel keeps it, and it reads as it was until the panel is drawn
  const closes = open.value;
  open.value = !closes;
  if (!closes) return;
  // closed from far down in the text: the line is again where the person looks
  await nextTick();
  line.value?.scrollIntoView({ block: "nearest" });
}

watch(
  open,
  async (asked) => {
    if (asked && content.value === undefined) {
      busy.value = true;
      const found = await guarded(() => get("/v1/nodes/texts", { ids: String(props.node) }));
      busy.value = false;
      if (found === undefined) {
        open.value = false;
        return;
      }
      content.value = found[0]?.content ?? null;
    }
    shown.value = open.value;
  },
  { immediate: true },
);
</script>

<template>
  <div
    ref="line"
    class="line"
    :class="{ shown }"
  >
    <ReferenceLink
      class="at"
      :node="node"
      :book="book"
      :part="part"
      :page="page"
      data-robotframework-id="services-text-ref"
    >
      <i class="pi pi-book" /> {{ placeText({ book: null, part, page, number: null }) }}
    </ReferenceLink>
    <button
      type="button"
      class="opener"
      :aria-expanded="shown"
      data-robotframework-id="services-commentary"
      @click="toggle"
    >
      <span
        class="opening cut-end"
        data-digits="book"
      >{{ opening }}</span>
      <i :class="['pi', busy ? 'pi-spin pi-spinner' : shown ? 'pi-angle-up' : 'pi-angle-down']" />
    </button>
  </div>
  <article
    v-if="shown"
    class="whole"
    data-robotframework-id="services-text"
  >
    <PieceText :content="content ?? null" />
  </article>
</template>

<style scoped>
.line {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
.line.shown {
  position: sticky;
  top: 0;
  z-index: 1;
  background: var(--surface);
}
.at {
  flex: none;
  min-width: 4.5rem;
  font-size: 0.9rem;
}
.opener {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0.1rem 0;
  border: 0;
  background: none;
  color: inherit;
  text-align: start;
  cursor: pointer;
}
.opener:hover {
  color: var(--accent);
}
.opener .pi {
  margin-inline-start: auto;
  color: var(--muted);
}
.opening {
  font-family: var(--text-font);
  font-size: 1.1rem;
}
/* read line after line: a line as wide as a large window loses the reader on his way to the next */
.whole :deep(.text) {
  max-width: 70rem;
}
</style>
