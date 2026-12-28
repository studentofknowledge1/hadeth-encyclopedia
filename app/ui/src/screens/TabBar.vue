<script setup lang="ts">
// The tabs, as a browser's: one per place opened from a link, the first (home) never closed. A tab is shown by a
// click, closed by its button or a middle click; the tab shown after a close takes the focus. Past the bar's width the
// tabs scroll (each keeps enough of its name to be told apart), without a scrollbar over them: the tab shown is
// scrolled into view, a mouse wheel over the bar scrolls along it, and two arrows at its ends, there only while the
// tabs do not fit, bring the tabs cut at their end whole into view. A tab closed that is not the one shown leaves the
// bar where it is, so the next close button is still under the pointer (it went back to the tab shown at each close:
// closing tabs at the far end of twenty took a scroll before every click).
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { moveTabs, parseHash, show } from "../router";
import { iconOf, routeTitle } from "../sections";
import { closeAll, closeTab, givenTitle, HOME, pathOf, type Tab, tabs } from "../tabs";
import { KEYS } from "../keys";

const title = (t: Tab): string => givenTitle(t) ?? routeTitle(parseHash(pathOf(t)));
const icon = (t: Tab): string => iconOf(parseHash(pathOf(t)));

/** The tab shown takes the focus, without scrolling the bar: the tab shown is brought into view by `showActive` when
 *  it changes, and only then. */
function focusTab(): void {
  document.querySelector<HTMLElement>('.tabbar [role="tab"][aria-selected="true"]')?.focus({ preventScroll: true });
}
async function focusShown(): Promise<void> {
  await nextTick();
  focusTab();
}

const inBar = (el: Element | null): boolean => el?.closest(".tabbar") != null;

/** After a click of the pointer the keys belong to what the tab shows: the left arrow goes to the next hadith, and not
 *  to the next tab. One who came to the bar by the keyboard stays in it, and its arrows move between the tabs. The
 *  focus a screen took as it was shown (the box of the search) is left to it. */
async function focusAfter(e: MouseEvent): Promise<void> {
  // the click of a key (Enter, Space) counts none
  if (e.detail === 0 && e.type === "click") return focusShown();
  await nextTick();
  const at = document.activeElement;
  if (at === null || at === document.body || inBar(at)) document.getElementById("tab-panel")?.focus({ preventScroll: true });
}

function pick(id: number, e: MouseEvent): void {
  show(id);
  void focusAfter(e);
}

function close(id: number, e: MouseEvent): void {
  if (id === HOME) return;
  moveTabs(() => closeTab(id));
  void focusAfter(e);
}

function closeEvery(e: MouseEvent): void {
  moveTabs(closeAll);
  void focusAfter(e);
}

// another tab shown by its keys (Ctrl+Tab) while the focus is on a tab: the focus goes with it, so the arrows go on from
// the tab shown
watch(
  () => tabs.active,
  () => {
    if (document.activeElement?.closest('.tabbar [role="tab"]') != null) focusTab();
  },
  { flush: "post" },
);

const list = ref<HTMLElement | null>(null);

/** The tab shown, scrolled into the bar's view, its close button included (a tab opened past the bar's width, or
 *  shown by the keys); not when another tab is closed. */
async function showActive(): Promise<void> {
  await nextTick();
  list.value?.querySelector<HTMLElement>(".tab.on")?.scrollIntoView({ block: "nearest", inline: "nearest" });
}
watch(
  () => [tabs.active, tabs.list.length] as const,
  ([active, n], [was, m]) => {
    if (active !== was || n > m) void showActive();
    void nextTick(measure);
  },
);

/** Whether the tabs are wider than the bar, and whether there are tabs past each of its ends. The bar runs right to
 *  left: its start (scrollLeft 0) is the right edge, the later tabs to the left (scrollLeft negative). */
const over = ref(false);
const atStart = ref(true);
const atEnd = ref(true);
function measure(): void {
  const el = list.value;
  if (el === null) return;
  const room = el.scrollWidth - el.clientWidth;
  over.value = room > 1;
  atStart.value = Math.abs(el.scrollLeft) <= 1;
  atEnd.value = Math.abs(el.scrollLeft) >= room - 1;
}
let resize: ResizeObserver | null = null;
onMounted(() => {
  void showActive();
  measure();
  if (typeof ResizeObserver !== "undefined" && list.value !== null) {
    resize = new ResizeObserver(measure);
    resize.observe(list.value);
  }
});
onBeforeUnmount(() => resize?.disconnect());

/** An arrow: the tab cut (or hidden) nearest the bar's edge on its side is brought whole into view at the other edge,
 *  the tabs after it with it: a bar's width at a time, every tab passed whole, its close button included. */
function page(later: boolean): void {
  const el = list.value;
  if (el === null) return;
  const bar = el.getBoundingClientRect();
  const rects = [...el.querySelectorAll<HTMLElement>(".tab")].map((t) => t.getBoundingClientRect());
  if (later) {
    const cut = rects.find((r) => r.left < bar.left - 1);
    if (cut) el.scrollBy({ left: cut.right - bar.right, behavior: "smooth" });
  } else {
    const cut = rects.reverse().find((r) => r.right > bar.right + 1);
    if (cut) el.scrollBy({ left: cut.left - bar.left, behavior: "smooth" });
  }
}

/** A wheel turned over the bar scrolls the tabs along it (the bar has no height to scroll): down goes on to the tabs
 *  after, to the left, the bar running right to left. A sideways scroll (a touchpad) is left to the browser. */
function wheel(e: WheelEvent): void {
  const el = list.value;
  if (el === null || e.deltaX !== 0 || e.deltaY === 0 || el.scrollWidth <= el.clientWidth) return;
  e.preventDefault();
  el.scrollLeft -= e.deltaY;
}

/** The arrows move between the tabs (the right one to the one before: the bar runs right to left). */
function key(e: KeyboardEvent, i: number): void {
  // Alt and Ctrl with an arrow are the program's own (keys.ts)
  if (e.altKey || e.ctrlKey || e.metaKey) return;
  const by = e.key === "ArrowLeft" ? 1 : e.key === "ArrowRight" ? -1 : 0;
  if (by === 0) return;
  e.preventDefault();
  const next = tabs.list[(i + by + tabs.list.length) % tabs.list.length];
  if (next) {
    show(next.id);
    void focusShown();
  }
}
</script>

<template>
  <div class="tabbar">
    <button
      v-if="over"
      type="button"
      class="arrow"
      tabindex="-1"
      aria-label="الألسنة السابقة"
      title="الألسنة السابقة"
      data-robotframework-id="tabs-earlier"
      :disabled="atStart"
      @click="page(false)"
    >
      <i class="pi pi-chevron-right" />
    </button>
    <div
      ref="list"
      class="tabs"
      role="tablist"
      aria-label="الألسنة"
      data-robotframework-id="tabs"
      @wheel="wheel"
      @scroll.passive="measure"
    >
      <div
        v-for="(t, i) in tabs.list"
        :key="t.id"
        :class="['tab', { on: t.id === tabs.active }]"
        :data-robotframework-id="'tab-' + i"
        @auxclick.prevent="$event.button === 1 && close(t.id, $event)"
        @mousedown.middle.prevent
      >
        <button
          :id="'tab-' + t.id"
          type="button"
          role="tab"
          class="name"
          :aria-selected="t.id === tabs.active"
          aria-controls="tab-panel"
          :title="`${title(t)}\n${KEYS['next-tab']}: اللسان التالي، ${KEYS['previous-tab']}: السابق`"
          :data-robotframework-id="'tab-' + i + '-show'"
          @click="pick(t.id, $event)"
          @keydown="key($event, i)"
        >
          <i :class="['pi', t.id === HOME ? 'pi-home' : icon(t)]" />
          <span class="cut-end">{{ title(t) }}</span>
        </button>
        <button
          v-if="t.id !== HOME"
          type="button"
          class="close"
          :aria-label="'إغلاق ' + title(t)"
          :title="`إغلاق (${KEYS['close-tab']})`"
          :data-robotframework-id="'tab-' + i + '-close'"
          @click="close(t.id, $event)"
        >
          <i class="pi pi-times" />
        </button>
      </div>
    </div>
    <button
      v-if="over"
      type="button"
      class="arrow"
      tabindex="-1"
      aria-label="الألسنة التالية"
      title="الألسنة التالية"
      data-robotframework-id="tabs-later"
      :disabled="atEnd"
      @click="page(true)"
    >
      <i class="pi pi-chevron-left" />
    </button>
    <button
      v-if="tabs.list.length > 2"
      type="button"
      class="btn btn-text btn-secondary btn-small all"
      title="إغلاق الألسنة كلها"
      data-robotframework-id="tabs-close-all"
      @click="closeEvery"
    >
      إغلاق الكل
    </button>
  </div>
</template>

<style scoped>
.tabbar {
  /* a whole pixel, as the bar over it (App.vue) */
  min-height: round(up, 2.75rem + 1px, 1px);
  display: flex;
  align-items: flex-end;
  gap: 0.25rem;
  padding: 0.35rem 1rem 0;
  border-bottom: 1px solid var(--border);
  background: var(--surface-2);
}
.tabs {
  display: flex;
  align-items: flex-end;
  gap: 0.25rem;
  flex: 1;
  min-width: 0;
  overflow-x: auto;
  /* no scrollbar: WebKitGTK draws its overlay scrollbar across the lower half of the tabs and takes their clicks
     there (it scrolls the bar instead of showing the tab clicked); the bar scrolls by the wheel, a touchpad, the
     arrows, and to the tab shown */
  scrollbar-width: none;
}
/* a tab no narrower than a book's name and a hadith number («صحيح البخاري ٤٦٤٨»): narrower, ten tabs showed a letter
   of their names each and could not be told apart; past the bar's width they scroll */
.tab {
  display: flex;
  align-items: center;
  flex: 0 1 13rem;
  min-width: 12.5rem;
  margin-bottom: -1px;
  border: 1px solid transparent;
  border-bottom: none;
  border-radius: 8px 8px 0 0;
  color: var(--muted);
}
.tab:hover {
  background: color-mix(in srgb, var(--surface) 55%, transparent);
}
.tab.on {
  border-color: var(--border);
  background: var(--surface);
  color: var(--text);
  box-shadow: inset 0 2px 0 var(--accent);
}
.tab button {
  border: none;
  background: none;
  color: inherit;
  font: inherit;
  cursor: pointer;
}
.name {
  display: flex;
  align-items: center;
  gap: 0.45rem;
  flex: 1;
  min-width: 0;
  padding: 0.4rem 0.7rem;
  font-size: 0.9rem;
}
.tab.on .name .pi {
  color: var(--accent);
}
.close {
  display: grid;
  place-items: center;
  width: 1.5rem;
  height: 1.5rem;
  margin-inline-end: 0.3rem;
  border-radius: 50%;
  flex: none;
}
.close .pi {
  font-size: 0.7rem;
}
.close:hover {
  background: var(--border);
}
.tab button:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: -2px;
  border-radius: 6px;
}
.all {
  flex: none;
  align-self: center;
}
/* the arrows sit beside the tabs, outside the tablist that scrolls: they never cover a tab or its close button */
.arrow {
  display: grid;
  place-items: center;
  flex: none;
  align-self: center;
  width: 1.6rem;
  height: 1.6rem;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--text);
  cursor: pointer;
}
.arrow .pi {
  font-size: 0.75rem;
}
.arrow:hover:not(:disabled) {
  background: var(--border);
}
.arrow:disabled {
  color: var(--muted);
  opacity: 0.4;
  cursor: default;
}
</style>
