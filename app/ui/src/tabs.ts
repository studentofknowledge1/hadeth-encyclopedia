// The tabs, as a browser's: the first (home) always there and never closed, and a tab per place opened from a link
// that jumps to other content. Each tab keeps its own back and forward history; only the active one is shown. As in a
// browser, both are bounded: a history keeps its last MAX_STEPS steps, and opening a tab past MAX_TABS closes the one
// shown least recently.
import { reactive, ref, watch, type Ref } from "vue";

export interface Tab {
  id: number;
  /** the tab's history: the paths it showed, and where in them it stands */
  stack: string[];
  at: number;
  /** the scroll of the content at each step of its history, kept when the step is left */
  scroll: number[];
  /** what the screens chose at each step of its history (a service's pill, a narrator's sub-tab, a filter), by key, as
   * a browser keeps a page's form: a tab's screen is built anew when the tab is shown again and finds them here, a
   * step back finds them too, and a new step starts with none */
  view: Record<string, unknown>[];
  /** the steps dropped from the start of its history, so a step counts on when the history is full */
  dropped: number;
  /** when it was last shown (`tabs.clock`), to close the one shown least recently */
  used: number;
}

export const HOME = 0;
/** The steps a tab's history keeps: a new step past them drops the oldest. */
export const MAX_STEPS = 100;
/** The tabs open at most, home included: opening one more closes the one shown least recently (never home). */
export const MAX_TABS = 20;

export const tabs = reactive({
  list: [] as Tab[],
  active: HOME,
  next: 1,
  clock: 0,
  /** the names the screens gave their places (a narrator's name, a book and its hadith number), by path */
  titles: {} as Record<string, string>,
});

const norm = (path: string): string => {
  const p = path.replace(/^#/, "");
  // المواضيع was a section of المعاجم والفهارس until 0.8.2: its old address leads to it
  return (p.startsWith("/") ? p : `/${p}`).replace(/^\/reference\/subjects(?=\/|$)/, "/subjects");
};

const newTab = (id: number, path: string): Tab => ({
  id, stack: [path], at: 0, scroll: [0], view: [{}], dropped: 0, used: ++tabs.clock,
});

/** Shows a tab, noting when. */
function show(id: number): void {
  tabs.active = id;
  const tab = tabs.list.find((t) => t.id === id);
  if (tab) tab.used = ++tabs.clock;
}

/** Forgets the names of the places no tab's history holds any more. */
function forgetNames(): void {
  const held = new Set(tabs.list.flatMap((t) => t.stack));
  for (const path of Object.keys(tabs.titles)) if (!held.has(path)) delete tabs.titles[path];
}

/** Starts over with the home tab alone, on the given path. */
export function resetTabs(path: string): void {
  tabs.list = [newTab(HOME, norm(path))];
  tabs.active = HOME;
  tabs.next = 1;
}

export const pathOf = (tab: Tab): string => tab.stack[tab.at] ?? "/books";

export function activeTab(): Tab {
  const tab = tabs.list.find((t) => t.id === tabs.active) ?? tabs.list[0];
  if (tab === undefined) {
    resetTabs("/books");
    return tabs.list[0] as Tab;
  }
  return tab;
}

export const activePath = (): string => pathOf(activeTab());

/** Shows another place in the active tab, a new step of its history (the forward steps are dropped, and the oldest
 * past MAX_STEPS); the same place is no step. */
export function goIn(path: string): void {
  const tab = activeTab();
  const p = norm(path);
  if (pathOf(tab) === p) return;
  tab.stack.splice(tab.at + 1);
  tab.scroll.splice(tab.at + 1);
  tab.view.splice(tab.at + 1);
  tab.stack.push(p);
  tab.scroll.push(0);
  tab.view.push({});
  const over = tab.stack.length - MAX_STEPS;
  if (over > 0) {
    tab.stack.splice(0, over);
    tab.scroll.splice(0, over);
    tab.view.splice(0, over);
    tab.dropped += over;
  }
  tab.at = tab.stack.length - 1;
  forgetNames();
}

/** Names the place the active tab shows without a step in its history. */
export function replaceIn(path: string): void {
  const tab = activeTab();
  tab.stack[tab.at] = norm(path);
}

/** The key of a step's own name among its choices (`view`). */
export const STEP_TITLE = "title";

/** Names a step of a tab, known by its choices, after what its screen shows now (the words searched in it), without a
 * new step; the step may be shown or not. */
export function nameStep(step: Record<string, unknown>, path: string, title?: string): void {
  for (const tab of tabs.list) {
    const at = tab.view.indexOf(step);
    if (at < 0) continue;
    tab.stack[at] = norm(path);
    (tab.view[at] as Record<string, unknown>)[STEP_TITLE] = title;
    forgetNames();
    return;
  }
}

/** The name the screen of a tab gave the step or the place it shows, if any. */
export const givenTitle = (tab: Tab): string | undefined =>
  (tab.view[tab.at]?.[STEP_TITLE] as string | undefined) ?? tabs.titles[pathOf(tab)];

/** The tab showing a place already. بحث نصي is named after its search (`/search/<words>`): any search is that screen,
 * the one used last first. */
function showing(p: string): Tab | undefined {
  if (p !== "/search") return tabs.list.find((t) => pathOf(t) === p);
  return tabs.list
    .filter((t) => pathOf(t) === p || pathOf(t).startsWith(`${p}/`))
    .reduce<Tab | undefined>((o, t) => (o === undefined || t.used > o.used ? t : o), undefined);
}

/** Opens a place in a new tab and shows it, as a link to `_blank`; a tab showing that place already is shown instead.
 * With MAX_TABS open, the one shown least recently (never home) is closed first. */
export function openTab(path: string): number {
  const p = norm(path);
  const open = showing(p);
  if (open) {
    show(open.id);
    return open.id;
  }
  if (tabs.list.length >= MAX_TABS) {
    const oldest = tabs.list.reduce<Tab | undefined>(
      (o, t) => (t.id !== HOME && (o === undefined || t.used < o.used) ? t : o),
      undefined,
    );
    if (oldest) closeTab(oldest.id);
  }
  const id = tabs.next++;
  tabs.list.push(newTab(id, p));
  tabs.active = id;
  return id;
}

/** A screen of the side list: a tab showing that very screen is shown; else the active tab goes to it. */
export function goSection(path: string): void {
  const p = norm(path);
  const open = showing(p);
  if (open) show(open.id);
  else goIn(p);
}

export function showTab(id: number): void {
  if (tabs.list.some((t) => t.id === id)) show(id);
}

/** Closes a tab; when it was the one shown, its neighbour shows (the next, else the one before). Home stays. */
export function closeTab(id: number): void {
  if (id === HOME) return;
  const i = tabs.list.findIndex((t) => t.id === id);
  if (i < 0) return;
  tabs.list.splice(i, 1);
  if (tabs.active === id) show((tabs.list[i] ?? tabs.list[i - 1])?.id ?? HOME);
  forgetNames();
}

/** Closes every tab but home, which shows. */
export function closeAll(): void {
  tabs.list.splice(1);
  show(HOME);
  forgetNames();
}

export const canBack = (): boolean => activeTab().at > 0;
export const canForward = (): boolean => {
  const tab = activeTab();
  return tab.at < tab.stack.length - 1;
};

/** A step back or forward in the active tab's own history. */
export function step(by: -1 | 1): void {
  const tab = activeTab();
  const at = tab.at + by;
  if (at >= 0 && at < tab.stack.length) tab.at = at;
}

/** Keeps the scroll of the step the active tab shows, to come back to it. */
export function keepScroll(top: number): void {
  const tab = activeTab();
  tab.scroll[tab.at] = top;
}

export const scrollOf = (tab: Tab): number => tab.scroll[tab.at] ?? 0;

/** Names a place, as its screen knows it (the tabs showing it carry that name). */
export function nameTab(path: string, title: string): void {
  if (title.trim() !== "") tabs.titles[norm(path)] = title.trim();
}

/** A choice a screen keeps in the step of the tab it shows (`key` names it, the screen's name first): it starts as
 * that step last left it, else `initial`, and each change is kept. Called in a screen's setup, it belongs to the tab
 * active then, and follows that tab's steps (a screen kept from one step to the next reads the new step's). */
export function tabState<T>(key: string, initial: T, carry = false): Ref<T> {
  const tab = activeTab();
  const kept = (): Record<string, unknown> => (tab.view[tab.at] ??= {});
  // `carry`: a step without the choice takes the one of the steps before it (the contents tree's branches, the
  // service read, from one hadith to the next)
  const read = (): T => {
    for (let at = tab.at; at >= (carry ? 0 : tab.at); at--) {
      const v = tab.view[at];
      if (v !== undefined && key in v) return v[key] as T;
    }
    return initial;
  };
  const r = ref(read()) as Ref<T>;
  // kept at once: a choice made just before the screen goes (an item opened in a new tab unmounts it) would be lost
  // with its watcher's pending run
  watch(r, (v) => (kept()[key] = v), { deep: true, flush: "sync" });
  watch(
    () => [tab.dropped + tab.at, tab.stack.length],
    () => (r.value = read()),
  );
  return r;
}

/** Sets a choice kept in the step another tab shows (a list's item opened last, told from the tab of the hit). */
export function setStateOf(id: number, key: string, value: unknown): void {
  const tab = tabs.list.find((t) => t.id === id);
  if (tab) (tab.view[tab.at] ??= {})[key] = value;
}
