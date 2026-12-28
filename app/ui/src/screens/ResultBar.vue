<script setup lang="ts">
// The bar of a hit opened from a list, in the hit's tab (results.ts): its place among the results, the previous and
// the next result (each a step of the tab's history), and the way back to the list.
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { go, section, show } from "../router";
import { activeTab, tabs } from "../tabs";
import { num } from "../prefs";
import { openAt, searchedIn } from "../searched";
import { positionOf, resultAt, trailOf } from "../results";
import { RESULT_KEYS, resultStepOf } from "../keys";
import { placeInTiers } from "../tiers";

const props = defineProps<{ node: number }>();

const tab = activeTab().id;
const trail = computed(() => trailOf(tab));
const at = computed(() => (trail.value ? positionOf(trail.value, props.node) : -1));
/** The place as said: in the tier the result is in («النتيجة ١ من ١٣ بهذا اللفظ»), or among all of them. The next goes on
 *  into the next tier when this one ends. */
const place = computed(() => placeInTiers(trail.value?.tiers, at.value) ?? { at: at.value, of: trail.value?.total ?? 0, label: "" });
const busy = ref(false);

/** The result before or after the one shown, in this tab. */
async function move(by: 1 | -1): Promise<void> {
  const t = trail.value;
  if (t === undefined || at.value < 0 || busy.value) return;
  busy.value = true;
  try {
    const node = await resultAt(t, at.value + by);
    if (node === undefined || tabs.active !== tab) return;
    go(`/node/${node}`);
    // it opens at its words, as from the list
    openAt(searchedIn(activeTab()));
  } finally {
    busy.value = false;
  }
}

/** The list's tab, or the list's place when that tab was closed; the list itself when it is in this tab. */
function toList(): void {
  const t = trail.value;
  if (t === undefined) return;
  if (t.back) t.back();
  else if (tabs.list.some((x) => x.id === t.from)) show(t.from);
  else if (t.reopen) {
    go(t.place);
    t.reopen();
  } else section(t.place);
}

function onKey(e: KeyboardEvent): void {
  if (tabs.active !== tab || at.value < 0) return;
  const by = resultStepOf(e);
  if (by === null) return;
  e.preventDefault();
  void move(by);
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));
</script>

<template>
  <nav
    v-if="trail && at >= 0"
    class="results"
    aria-label="نتائج القائمة"
    data-robotframework-id="viewer-results"
  >
    <button
      type="button"
      class="btn btn-secondary btn-text"
      :title="`النتيجة السابقة (${RESULT_KEYS.previous})`"
      :disabled="at === 0 || busy"
      data-robotframework-id="results-previous"
      @click="move(-1)"
    >
      <i class="pi pi-angle-right" />
      السابقة
    </button>
    <span
      class="num"
      data-robotframework-id="results-position"
      :data-value="place.at + 1"
    >النتيجة {{ num(place.at + 1) }} من {{ num(place.of) }}{{ place.label && ` ${place.label}` }}</span>
    <button
      type="button"
      class="btn btn-secondary btn-text"
      :title="`النتيجة التالية (${RESULT_KEYS.next})`"
      :disabled="at + 1 >= trail.total || busy"
      data-robotframework-id="results-next"
      @click="move(1)"
    >
      التالية
      <i class="pi pi-angle-left" />
    </button>
    <button
      type="button"
      class="btn btn-secondary btn-text to-list"
      title="العودة إلى النتائج"
      data-robotframework-id="results-list"
      @click="toList"
    >
      <i class="pi pi-list" />
      النتائج
    </button>
  </nav>
</template>

<style scoped>
.results {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  margin-block-end: 0.5rem;
  padding: 0.15rem 0.5rem;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--surface-2, transparent);
  font-size: 0.9rem;
}
.results .num {
  padding-inline: 0.5rem;
}
.to-list {
  margin-inline-start: auto;
}
</style>
