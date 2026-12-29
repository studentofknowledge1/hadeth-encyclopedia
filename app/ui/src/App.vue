<script setup lang="ts">
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { back, forward, holdAddress, moveTabs, open, route, scroller, section as toSection, show } from "./router";
import { SCREENS, sectionOf } from "./sections";
import { activeTab, canBack, canForward, closeTab, scrollOf, tabs } from "./tabs";
import { isWebviewKey, KEYS, MAC, mouseStepOf, shortcutOf } from "./keys";
import TabBar from "./screens/TabBar.vue";
import RenderCheck from "./RenderCheck.vue";
import BooksScreen from "./screens/BooksScreen.vue";
import BookViewer from "./screens/BookViewer.vue";
// the screens opened at start (the books, the reader) come with the app; each other one is loaded when first shown
const ChainTreeScreen = defineAsyncComponent(() => import("./screens/ChainTreeScreen.vue"));
const CommentsScreen = defineAsyncComponent(() => import("./screens/CommentsScreen.vue"));
const CompareScreen = defineAsyncComponent(() => import("./screens/CompareScreen.vue"));
const NarratorsScreen = defineAsyncComponent(() => import("./screens/NarratorsScreen.vue"));
const ReferenceScreen = defineAsyncComponent(() => import("./screens/ReferenceScreen.vue"));
const ScholarsScreen = defineAsyncComponent(() => import("./screens/ScholarsScreen.vue"));
const SearchScreen = defineAsyncComponent(() => import("./screens/SearchScreen.vue"));
const FetchScreen = defineAsyncComponent(() => import("./screens/FetchScreen.vue"));
const SettingsScreen = defineAsyncComponent(() => import("./screens/SettingsScreen.vue"));
const SetupScreen = defineAsyncComponent(() => import("./screens/SetupScreen.vue"));
const StatisticsScreen = defineAsyncComponent(() => import("./screens/StatisticsScreen.vue"));
const SubjectsScreen = defineAsyncComponent(() => import("./screens/SubjectsScreen.vue"));
const TakhreejScreen = defineAsyncComponent(() => import("./screens/TakhreejScreen.vue"));
const UpdateCheck = defineAsyncComponent(() => import("./screens/UpdateCheck.vue"));
import { app, clearError, start } from "./store";
import { closeCard, watchNames } from "./narratorCard";
import ContextMenu from "./screens/ContextMenu.vue";
import NarratorCard from "./screens/NarratorCard.vue";
import { closeRefCard } from "./refCard";
import ReferenceCard from "./screens/ReferenceCard.vue";
import TermCard from "./screens/TermCard.vue";
import { closeTermCard } from "./termCard";
import ModalDialog from "./screens/ModalDialog.vue";
import ReportProblem from "./screens/ReportProblem.vue";
import { fetching } from "./phone";
import { prefs, scaleUi, THEMES } from "./prefs";
import { navFolded, navFoldsAtWork, toggleNav, watchWidth } from "./nav";
import { low, watchSize } from "./phoneSize";
import { checkAtFirstStart, checkForUpdates } from "./update";
import { dropRoom, watchPointer } from "./still";
import { watchWork, worked } from "./work";

const showRenderCheck = computed(() => window.location.hash === "#/render-check");

const screens = SCREENS;

/** The nav entry that a route belongs to. */
const section = computed(() => sectionOf(route.value.name));

const quick = ref("");
function quickSearch(): void {
  const q = quick.value.trim();
  if (q === "") return;
  open("/search/" + encodeURIComponent(q));
  // the words are in the box of بحث نصي now: this one is free for the next
  quick.value = "";
}

const theme = computed(() => THEMES.find((t) => t.value === prefs.theme) ?? THEMES[0]);
function nextTheme(): void {
  const i = THEMES.findIndex((t) => t.value === prefs.theme);
  prefs.theme = THEMES[(i + 1) % THEMES.length]?.value ?? "auto";
}

/** «بلّغ عن مشكلة», over the page the person is on. */
const reporting = ref(false);

/** «التحقق من التحديثات». The first start checks by itself, once the window is of use (no first-start screen, whose greeting
 *  it would cover), and says only that there is a newer version. */
const updating = ref(false);
const found = ref(false);
const usable = computed(() => app.loaded && app.setup === null && app.status.content);
watch(usable, async (is) => {
  if (is && (await checkAtFirstStart())) found.value = true;
});
watch(
  () => usable.value && found.value,
  (now) => {
    if (!now) return;
    found.value = false;
    updating.value = true;
  },
);
function checkNow(): void {
  updating.value = true;
  void checkForUpdates();
}

const screen = computed(() => {
  switch (route.value.name) {
    case "book":
    case "node":
      return BookViewer;
    case "chains":
      return ChainTreeScreen;
    case "narrators":
    case "narrator":
      return NarratorsScreen;
    case "search":
      return SearchScreen;
    case "takhreej":
      return TakhreejScreen;
    case "compare":
      return CompareScreen;
    case "subjects":
      return SubjectsScreen;
    case "reference":
      return ReferenceScreen;
    case "scholars":
      return ScholarsScreen;
    case "statistics":
      return StatisticsScreen;
    case "comments":
      return CommentsScreen;
    case "settings":
      return SettingsScreen;
    default:
      return BooksScreen;
  }
});

const content = ref<HTMLElement | null>(null);
watch(content, (el) => (scroller.el = el));

/** The step a tab shows: a screen is drawn anew for each tab (its own state), and each step is shown at the scroll it was left with. Its text
 * comes after the screen is mounted, late on a slow computer: the scroll is set again as the content grows, until the
 * person moves the page. */
const shown = computed(() => `${tabs.active}:${activeTab().at}`);
watch(shown, async () => {
  const top = scrollOf(activeTab());
  const key = shown.value;
  await nextTick();
  const el = content.value;
  if (el === null) return;
  dropRoom(el);
  el.scrollTop = top;
  if (top === 0) return;
  const until = Date.now() + 8000;
  const moved = new AbortController();
  for (const by of ["wheel", "pointerdown", "keydown"]) {
    window.addEventListener(by, () => moved.abort(), { capture: true, passive: true, signal: moved.signal });
  }
  const again = (): void => {
    if (moved.signal.aborted) return;
    if (shown.value !== key || Math.abs(el.scrollTop - top) < 2 || Date.now() > until) {
      moved.abort();
      return;
    }
    el.scrollTop = top;
    requestAnimationFrame(again);
  };
  requestAnimationFrame(again);
});

/** The shortcuts (keys.ts): `/` or Ctrl+K puts the cursor in the quick search box; Ctrl+W closes the tab shown (not the
 * first), Ctrl+Tab and Ctrl+PageDown show the next tab, Ctrl+Shift+Tab and Ctrl+PageUp the one before; Alt+→ steps
 * back in the tab and Alt+← forward, as its buttons; Ctrl+=, Ctrl+- and Ctrl+0 size the interface (Settings); Ctrl+B folds
 * or unfolds the side menu, as its toggle (nav.ts). The webview's own keys do nothing (`isWebviewKey`). */
function shortcut(e: KeyboardEvent): void {
  const action = shortcutOf(e);
  if (action === null) {
    if (isWebviewKey(e)) e.preventDefault();
    return;
  }
  // with no tab to close, a Mac's Cmd+W is its menu's: it closes the window
  if (MAC && action === "close-tab" && tabs.list.length === 1) return;
  e.preventDefault();
  switch (action) {
    case "search":
      document.querySelector<HTMLInputElement>('[data-robotframework-id="top-search"]')?.focus();
      break;
    case "close-tab":
      moveTabs(() => closeTab(tabs.active));
      break;
    case "next-tab":
    case "previous-tab": {
      const i = tabs.list.findIndex((t) => t.id === tabs.active);
      const by = action === "next-tab" ? 1 : -1;
      const to = tabs.list[(i + by + tabs.list.length) % tabs.list.length];
      if (to) show(to.id);
      break;
    }
    case "back":
    case "forward":
      stepIn(action);
      break;
    case "ui-bigger":
      scaleUi(1);
      break;
    case "ui-smaller":
      scaleUi(-1);
      break;
    case "ui-normal":
      scaleUi(0);
      break;
    case "toggle-nav":
      toggleNav();
      break;
  }
  // the search, the tabs and the steps in them are work in the page; the size of the interface and the menu are none
  if (action !== "toggle-nav" && !action.startsWith("ui-") && content.value) worked(content.value);
}

/** A step back or forward in the tab shown, when it has one. */
function stepIn(way: "back" | "forward"): void {
  if (way === "back" && canBack()) back();
  if (way === "forward" && canForward()) forward();
}

/** The mouse's back and forward buttons step in the tab's history as Alt+→ and Alt+←, once, when the button is let
 *  go. Their press is the webview's too: WebKitGTK steps in its own history on them, which is not the tabs' (a step
 *  of its own is undone by the router, `holdAddress`). */
function mouseStep(e: MouseEvent): void {
  const way = mouseStepOf(e);
  if (way === null) return;
  e.preventDefault();
  if (e.type !== "mouseup") return;
  holdAddress();
  stepIn(way);
}

// a screen's error goes with it (the loaders of the next screen show their own)
watch(() => [route.value.name, ...route.value.params].join("/"), () => {
  clearError();
  closeCard();
  closeRefCard();
  closeTermCard();
});

/** The side menu, folded once the person works in the page (nav.ts, work.ts). */
const nav = ref<HTMLElement | null>(null);
const unwatch: (() => void)[] = [];
onBeforeUnmount(() => unwatch.forEach((stop) => stop()));

onMounted(() => {
  watchWidth();
  unwatch.push(watchSize(), navFoldsAtWork(() => nav.value), watchPointer(), watchWork(), watchNames());
  window.addEventListener("keydown", shortcut);
  for (const type of ["mousedown", "mouseup", "auxclick"] as const) window.addEventListener(type, mouseStep);
  void start();
});
</script>

<template>
  <main
    data-robotframework-id="app-shell-root"
    dir="rtl"
    class="shell"
    :class="{ rail: navFolded, low }"
  >
    <RenderCheck v-if="showRenderCheck" />
    <template v-else>
      <aside
        ref="nav"
        class="side"
      >
        <div class="brand">
          <img
            class="logo"
            src="/logo.png"
            alt=""
          >
          <h1 data-robotframework-id="app-shell-title">
            موسوعة طالب الحديث
          </h1>
          <button
            type="button"
            class="nav-toggle"
            :aria-expanded="!navFolded"
            :aria-label="navFolded ? 'توسيع القائمة' : 'طيّ القائمة'"
            :title="`${navFolded ? 'توسيع القائمة: أسماء الأقسام' : 'طيّ القائمة إلى أيقوناتها'} (${KEYS['toggle-nav']})`"
            data-robotframework-id="nav-toggle"
            @click="toggleNav"
          >
            <i :class="['pi', navFolded ? 'pi-angle-double-left' : 'pi-angle-double-right']" />
          </button>
        </div>
        <nav
          data-robotframework-id="nav"
          aria-label="الأقسام"
        >
          <a
            v-for="s in screens"
            :key="s.name"
            :href="'#/' + s.name"
            :class="{ on: section === s.name }"
            :title="navFolded ? s.label : undefined"
            :aria-label="s.label"
            :data-robotframework-id="'nav-' + s.name"
            :aria-current="section === s.name ? 'page' : undefined"
            @click.prevent="toSection('/' + s.name)"
          >
            <i :class="['pi', s.icon]" />
            <span>{{ s.label }}</span>
          </a>
        </nav>
      </aside>
      <div class="main">
        <header class="top">
          <button
            type="button"
            class="btn btn-icon btn-secondary btn-text"
            aria-label="رجوع"
            :title="`رجوع (${KEYS.back})`"
            data-robotframework-id="top-back"
            :disabled="!canBack()"
            @click="back"
          >
            <i class="pi pi-arrow-right" />
          </button>
          <button
            type="button"
            class="btn btn-icon btn-secondary btn-text"
            aria-label="تقدّم"
            :title="`تقدّم (${KEYS.forward})`"
            data-robotframework-id="top-forward"
            :disabled="!canForward()"
            @click="forward"
          >
            <i class="pi pi-arrow-left" />
          </button>
          <form
            class="quick"
            role="search"
            @submit.prevent="quickSearch"
          >
            <i class="pi pi-search" />
            <input
              v-model="quick"
              class="field"
              placeholder="ابحث في نصوص الأحاديث…  (/)"
              :title="`بحث سريع (${KEYS.search})`"
              aria-label="بحث سريع"
              data-robotframework-id="top-search"
            >
          </form>
          <button
            type="button"
            class="btn btn-icon btn-secondary btn-text theme"
            :aria-label="'المظهر: ' + theme.label"
            :title="'المظهر: ' + theme.label"
            data-robotframework-id="top-theme"
            @click="nextTheme"
          >
            <i :class="'pi ' + theme.icon" />
          </button>
          <button
            type="button"
            class="btn btn-small btn-secondary btn-text update"
            title="التحقق من التحديثات"
            aria-label="التحقق من التحديثات"
            data-robotframework-id="top-update"
            @click="checkNow"
          >
            <i class="pi pi-sync" />
            <span>التحقق من التحديثات</span>
          </button>
          <button
            type="button"
            class="btn btn-small btn-secondary btn-text report"
            title="بلّغ عن مشكلة في هذه الصفحة"
            aria-label="بلّغ عن مشكلة"
            data-robotframework-id="top-report"
            @click="reporting = true"
          >
            <i class="pi pi-flag" />
            <span>بلّغ عن مشكلة</span>
          </button>
        </header>
        <ModalDialog
          v-model:visible="reporting"
          header="بلّغ عن مشكلة"
          width="38rem"
          data-robotframework-id="report"
        >
          <ReportProblem
            ids="report"
            mail
          />
        </ModalDialog>
        <ModalDialog
          v-model:visible="updating"
          header="التحقق من التحديثات"
          width="34rem"
          data-robotframework-id="update-dialog"
        >
          <UpdateCheck />
        </ModalDialog>
        <div
          v-if="app.appError"
          role="alert"
          class="notice"
          data-robotframework-id="app-notice"
        >
          <i class="pi pi-times-circle" />
          <span>{{ app.appError }}</span>
          <button
            type="button"
            class="btn btn-icon btn-text btn-small"
            aria-label="إغلاق"
            @click="app.appError = ''"
          >
            <i class="pi pi-times" />
          </button>
        </div>
        <div
          v-if="app.error"
          role="alert"
          class="notice"
          data-robotframework-id="app-error"
        >
          <i class="pi pi-times-circle" />
          <span>{{ app.error }}</span>
          <button
            type="button"
            class="btn btn-icon btn-text btn-small"
            aria-label="إغلاق"
            @click="clearError"
          >
            <i class="pi pi-times" />
          </button>
        </div>
        <FetchScreen
          v-if="fetching"
          :fetch="fetching"
        />
        <SetupScreen
          v-else-if="app.setup"
          :setup="app.setup"
          :integrity="app.status.integrity"
          @retry="start"
        />
        <div
          v-else-if="app.loaded && !app.status.content && route.name !== 'settings'"
          class="welcome card"
          data-robotframework-id="app-no-content"
        >
          <i class="pi pi-book" />
          <h2 data-robotframework-id="greeting">
            السلام عليكم ورحمة الله
          </h2>
          <p
            class="app-name"
            data-robotframework-id="greeting-app"
          >
            موسوعة طالب الحديث
          </p>
          <p>
            لم يُعثر على محتوى الموسوعة المرفق بالبرنامج.
          </p>
        </div>
        <NarratorCard />
        <ReferenceCard />
        <TermCard />
        <ContextMenu />
        <TabBar v-if="!app.setup && !fetching" />
        <div
          id="tab-panel"
          ref="content"
          class="content"
          role="tabpanel"
          tabindex="-1"
          :aria-labelledby="'tab-' + tabs.active"
          data-robotframework-id="tab-panel"
        >
          <component
            :is="screen"
            v-if="app.loaded && !app.setup && !fetching && (app.status.content || route.name === 'settings')"
            :key="tabs.active"
          />
        </div>
      </div>
    </template>
  </main>
</template>

<style scoped>
.shell {
  display: grid;
  grid-template-columns: 15.5rem 1fr;
  height: 100vh;
  overflow: hidden;
}
/* the side menu folded to its icons (nav.ts): the screens take its width */
.shell.rail {
  grid-template-columns: 3rem 1fr;
}
.side {
  background: var(--surface);
  border-inline-end: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  padding: 1rem 0.75rem;
  gap: 1.25rem;
}
.brand {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.25rem 0.5rem;
  color: var(--accent);
}
.brand h1 {
  font-size: 1.15rem;
  line-height: 1.3;
  color: var(--text);
}
.brand .logo {
  width: 2.2rem;
  height: 2.2rem;
  flex: none;
}
nav {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
}
nav a {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.6rem 0.75rem;
  border-radius: 8px;
  color: var(--text);
}
nav a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
nav a.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
nav .pi {
  font-size: 1.05rem;
  width: 1.3rem;
  text-align: center;
}
.rail .side {
  padding-inline: 0.4rem;
}
.rail .brand {
  justify-content: center;
  padding-inline: 0;
}
.rail .brand h1,
.rail .brand .logo,
.rail nav a span {
  display: none;
}
.rail nav a {
  justify-content: center;
  padding-inline: 0;
}
.side {
  min-width: 0;
  overflow-x: hidden;
  overflow-y: auto;
}
/* the side menu's toggle, at its header's end: the menu folded, the toggle alone stands at its head */
.nav-toggle {
  margin-inline-start: auto;
  flex: none;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 2.2rem;
  height: 2.2rem;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: none;
  color: var(--muted);
  font: inherit;
  cursor: pointer;
}
.rail .nav-toggle {
  margin-inline-start: 0;
}
.nav-toggle:hover,
.nav-toggle:focus-visible {
  background: var(--surface-2);
  color: var(--text);
}
.nav-toggle .pi {
  font-size: 1.05rem;
}
.main {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}
/* it and the tabs' bar end on a whole pixel at every size of the interface: with a part of one a line of the text
   scrolled under what stays at the page's top was drawn above it */
.top {
  container: top / inline-size;
  min-height: round(up, 3.5rem + 1px, 1px);
  display: flex;
  align-items: center;
  gap: 0.35rem;
  padding: 0.5rem 1rem;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}
.quick {
  position: relative;
  flex: 1;
  max-width: 34rem;
  margin-inline: 0.5rem;
}
/* the two at the bar's end, on every page */
.update,
.report {
  flex: none;
}
.update {
  margin-inline-start: auto;
}
/* too narrow for their words beside the search: their icons alone, the second's only in a small window with a large interface */
@container top (max-width: 52rem) {
  .update span {
    display: none;
  }
}
@container top (max-width: 28rem) {
  .report span {
    display: none;
  }
}
.quick .pi {
  position: absolute;
  inset-inline-start: 0.8rem;
  top: 50%;
  transform: translateY(-50%);
  color: var(--muted);
}
.quick :deep(input) {
  width: 100%;
  padding-inline-start: 2.4rem;
  border-radius: 999px;
}
.notice {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  margin: 0.75rem 1.5rem 0;
  padding: 0.35rem 0.9rem;
  border: 1px solid color-mix(in srgb, var(--bad) 35%, transparent);
  border-radius: 6px;
  background: color-mix(in srgb, var(--bad) 10%, var(--surface));
  color: var(--bad);
}
.notice span {
  flex: 1;
}
.notice .btn {
  color: inherit;
}
.welcome {
  margin: 4rem auto;
  max-width: 34rem;
  padding: 2rem;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.8rem;
}
.welcome p {
  margin: 0;
}
.welcome .app-name {
  font-size: 1.2rem;
  font-weight: 600;
}
.welcome .pi {
  font-size: 2.6rem;
  color: var(--accent);
}
.content {
  flex: 1;
  overflow: auto;
  min-height: 0;
}
/* it takes the focus after a click on a tab (TabBar.vue), for the keys: nothing to show of it */
.content:focus {
  outline: none;
}
/* a phone held sideways (phoneSize.ts): the bar and the tabs share one line, and the page has the height of the other */
.low .main:has(> .tabbar) {
  display: grid;
  grid-template: repeat(4, auto) minmax(0, 1fr) / minmax(0, 9fr) minmax(0, 11fr);
}
.low .main:has(> .tabbar) > * {
  grid-column: 1 / -1;
}
.low .main > .tabbar {
  grid-area: 1 / 2;
  padding-inline: 0.5rem;
}
.low .main:has(> .tabbar) > .top {
  grid-area: 1 / 1;
  min-height: 0;
  padding: 0.2rem 0.5rem;
}
.low .main:has(> .tabbar) > .content {
  grid-row: 5;
}
.low .quick {
  margin-inline: 0;
}
.low .theme {
  display: none;
}
/* a phone: the search has the place of the theme's button, which Settings has too */
@media (max-width: 36rem) {
  .theme {
    display: none;
  }
  .quick {
    margin-inline: 0;
  }
}
</style>
