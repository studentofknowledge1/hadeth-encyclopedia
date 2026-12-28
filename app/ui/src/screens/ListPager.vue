<script setup lang="ts">
// The numbered pages under every long list (pager.ts): «السابق ١ [٢] ٣ … ٣٠ التالي» and under it «الصفحة ٢ من ٣٠ |
// ٥١–١٠٠ من ١٬٤٩٤», in the reader's digits. The current page is marked and is no button; «…» stands for the pages left
// out; السابق and التالي wait at the ends; no pager when the list fits in one page. Turning a page shows the top of the
// list (the element before the pager, or `top`).
import { computed, nextTick, ref, watch } from "vue";
import { ar, num } from "../prefs";
import { PAGE_SIZE, pageCount, pageItems } from "../pager";

const props = withDefaults(
  defineProps<{
    /** the rows of the whole list */
    total: number;
    /** the page shown, from 1 */
    page: number;
    size?: number;
    /** a page is being read (a page pressed meanwhile is let be) */
    busy?: boolean;
    /** what the pages are of, for a screen reader («صفحات من روى عنهم») */
    label?: string;
    /** the top of the list, shown when a page is turned (by default the element before the pager) */
    top?: HTMLElement | null;
  }>(),
  { size: PAGE_SIZE, busy: false, label: "الصفحات", top: null },
);
const emit = defineEmits<{ "update:page": [page: number] }>();

const count = computed(() => pageCount(props.total, props.size));
const at = computed(() => Math.min(Math.max(props.page, 1), Math.max(count.value, 1)));
const items = computed(() => pageItems(at.value, count.value));
const first = computed(() => (at.value - 1) * props.size + 1);
const last = computed(() => Math.min(at.value * props.size, props.total));

// a list grown shorter than the page shown keeps its last page
watch(count, (n) => {
  if (n > 0 && props.page > n) emit("update:page", n);
});

const nav = ref<HTMLElement | null>(null);

/** The nearest ancestor that scrolls, or none (the window). */
function scroller(el: HTMLElement): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement) {
    const y = getComputedStyle(p).overflowY;
    if ((y === "auto" || y === "scroll") && p.scrollHeight > p.clientHeight) return p;
  }
  return null;
}

async function go(p: number): Promise<void> {
  if (p < 1 || p > count.value || p === at.value || props.busy) return;
  emit("update:page", p);
  await nextTick();
  const top = props.top ?? (nav.value?.previousElementSibling as HTMLElement | null);
  if (top) {
    // a list that scrolls in itself starts again from its top
    if (top.scrollHeight > top.clientHeight) top.scrollTop = 0;
    const box = scroller(top);
    const from = box ? box.getBoundingClientRect().top : 0;
    if (top.getBoundingClientRect().top < from) top.scrollIntoView({ block: "start" });
  }
  // the button pressed is gone (it is the current page now) or waits at an end: the keyboard stays in the pager
  const focused = document.activeElement;
  if (!focused || focused === document.body || !nav.value?.contains(focused)) nav.value?.querySelector<HTMLElement>(".pager-current")?.focus({ preventScroll: true });
}
</script>

<template>
  <nav
    v-if="count > 1"
    ref="nav"
    class="pager"
    data-digits="app"
    :aria-label="label"
    :aria-busy="busy"
  >
    <div class="pager-pages">
      <button
        type="button"
        class="pager-step"
        data-robotframework-id="pager-prev"
        aria-label="الصفحة السابقة"
        :disabled="at === 1"
        @click="go(at - 1)"
      >
        السابق
      </button>
      <template
        v-for="(p, i) in items"
        :key="p === '…' ? `gap${i}` : p"
      >
        <span
          v-if="p === '…'"
          class="pager-gap"
          aria-hidden="true"
        >…</span>
        <span
          v-else-if="p === at"
          class="pager-page pager-current num"
          data-robotframework-id="pager-current"
          :data-page="p"
          aria-current="page"
          :aria-label="`الصفحة ${ar(p)}`"
          tabindex="-1"
        >{{ ar(p) }}</span>
        <button
          v-else
          type="button"
          class="pager-page num"
          data-robotframework-id="pager-page"
          :data-page="p"
          :aria-label="`الصفحة ${ar(p)}`"
          @click="go(p)"
        >
          {{ ar(p) }}
        </button>
      </template>
      <button
        type="button"
        class="pager-step"
        data-robotframework-id="pager-next"
        aria-label="الصفحة التالية"
        :disabled="at === count"
        @click="go(at + 1)"
      >
        التالي
      </button>
    </div>
    <p
      class="pager-status"
      data-robotframework-id="pager-status"
      :data-page="at"
      :data-pages="count"
      :data-total="total"
      aria-live="polite"
    >
      <i
        v-if="busy"
        class="pi pi-spin pi-spinner"
      />
      الصفحة {{ ar(at) }} من {{ ar(count) }} <span
        class="pager-sep"
        aria-hidden="true"
      >|</span> {{ num(first) }}–{{ num(last) }} من {{ num(total) }}
    </p>
  </nav>
</template>

<style scoped>
.pager {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3rem;
  margin: 0.75rem auto;
}
.pager-pages {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  align-items: center;
  gap: 0.25rem;
}
.pager-step,
.pager-page {
  min-width: 2rem;
  padding: 0.15rem 0.5rem;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface);
  color: var(--accent);
  font: inherit;
  text-align: center;
  cursor: pointer;
}
.pager-step:hover:not(:disabled),
.pager-page:hover:not(:disabled) {
  background: var(--accent-soft);
}
.pager-step:disabled {
  color: var(--muted);
  cursor: default;
  opacity: 0.6;
}
.pager-current {
  border-color: var(--accent);
  background: var(--accent);
  color: var(--accent-text);
  font-weight: bold;
  cursor: default;
}
.pager-current:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.pager-gap {
  color: var(--muted);
  padding: 0 0.1rem;
}
/* a bar, not the agreed «·»: beside the Arabic digits a dot (a middle dot, a bullet) reads as the Arabic zero «٠» */
.pager-sep {
  margin: 0 0.2em;
  color: var(--border);
}
.pager-status {
  margin: 0;
  color: var(--muted);
  font-size: 0.9em;
}
</style>
