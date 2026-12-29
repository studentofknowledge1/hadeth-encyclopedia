<script setup lang="ts">
// شجرة الأسانيد: the chains of a hadith, or of all its narrations across the books (its takhreej), as one tree from
// the Companion (on the right) down to the compilers (on the left). Branches as thick as the chains they carry; the
// madār marked; each narrator coloured by Ibn Hajar's grade; a click shows the narrator, a book at an end opens its
// hadith. Layout and choices in ../chaintree.ts.
import { computed, nextTick, onBeforeUnmount, ref, shallowRef, watch } from "vue";
import { get, orNull, type Schemas } from "../api";
import {
  allOpen,
  below,
  type ChainTree,
  childrenOf,
  initiallyOpen,
  lineUp,
  madars,
  place,
  shownName,
  type TreeEnd,
  type TreeNarrator,
} from "../chaintree";
import { low, narrow } from "../phoneSize";
import { ar, num, prefs } from "../prefs";
import { go, open as openIn, route } from "../router";
import { hadithName } from "../sections";
import { nameTab, tabState } from "../tabs";
import { latest } from "../latest";
import { guarded } from "../store";
import { gradeLabel, NO_VERDICT, type Verdict, verdictText } from "../grade";
import GradeDot from "./GradeDot.vue";
import ReferenceLink from "./ReferenceLink.vue";
import TreeLegend from "./TreeLegend.vue";

type NodeRecord = Schemas["Node"];

/** Column (a link of the chain), the pill in it, a row (an end), the margin: CSS px before the zoom. */
const COL = 250;
const PILL = 200;
const ROW = 44;
const PAD = 48;
/** Room left of the last column for the books at the ends (two links of a book and a number). */
const ENDS = 300;

const hadith = computed(() => Number(route.value.params[0]));
const scope = computed(() => (route.value.params[1] === "hadith" ? "hadith" : "takhreej"));

/** The answer is replaced whole, never changed in place: not made deeply reactive (2,135 nodes for hadith 148001). */
const tree = shallowRef<ChainTree | null>(null);
const head = ref<NodeRecord | null>(null);
const open = ref(new Set<number>());
const hover = ref<number | null>(null);
const selected = ref<number | null>(null);
const zoom = ref(1);
/** The scale the tree is drawn at: its own zoom times the interface's size (Settings, Ctrl+=), so its names grow with
 *  the rest of the interface; the zoom shown is its own. */
const scale = computed(() => (zoom.value * prefs.uiScale) / 100);
const busy = ref(false);
const viewport = ref<HTMLElement | null>(null);

/** How the reader left the tree, kept by the tab and found again when it is shown again (another tab shown meanwhile
 * draws the screen afresh): the branches open (all of them after «افتح الكل»), the zoom and the scroll of the
 * viewport, for the tree it was left at (`at`: another hadith or scope starts from the madār). */
interface Kept { at: string; open: number[]; zoom: number; left: number; top: number }
const leftAs = tabState<Kept | null>("chains.left", null);
const here = (): string => `${hadith.value}/${scope.value}`;
/** Kept as the reader changes it, not while a tree is being read and drawn. */
function keep(): void {
  const v = viewport.value;
  // not while the screen is left for another tab's address
  if (busy.value || !tree.value || !v || !Number.isFinite(hadith.value)) return;
  leftAs.value = { at: here(), open: [...open.value], zoom: zoom.value, left: v.scrollLeft, top: v.scrollTop };
}
let keeping = 0;
/** The scroll kept once a frame however many scroll events it brings. */
function scrolled(): void {
  if (keeping === 0) keeping = requestAnimationFrame(() => ((keeping = 0), keep()));
}
onBeforeUnmount(() => cancelAnimationFrame(keeping));

const people = computed(() => new Map((tree.value?.narrators ?? []).map((n) => [n.id, n])));
const gradeOf = (who: TreeNarrator | undefined): Verdict => who?.grade ?? NO_VERDICT;
const kids = computed(() => (tree.value ? childrenOf(tree.value) : []));
const endOf = computed(() => new Map((tree.value?.ends ?? []).map((e) => [e.hadith, e])));
const madar = computed(() => (tree.value ? madars(tree.value) : new Set<number>()));
const layout = computed(() => (tree.value ? place(tree.value, open.value) : { placed: [], rows: 0, depth: 0 }));
const width = computed(() => layout.value.depth * COL - (COL - PILL) + PAD * 2 + ENDS);
const height = computed(() => Math.max(1, layout.value.rows) * ROW + PAD * 2);
const counts = computed(() => [
  { id: "chains", n: tree.value?.chains ?? 0, of: "سندًا" },
  { id: "hadiths", n: tree.value?.hadiths ?? 0, of: "حديثًا" },
  { id: "books", n: new Set((tree.value?.ends ?? []).map((e) => e.book)).size, of: "كتابًا" },
]);
const SCOPES = [
  { scope: "takhreej", label: "كل الكتب", says: "طرق الحديث في جميع كتب الموسوعة" },
  { scope: "hadith", label: "هذا الحديث", says: "أسانيد هذا الحديث" },
] as const;

/** What the pointer lights: the chain up to the Companion and the branch under the narrator. The pills and branches
 * are not drawn again for it: the classes of the few lit ones are set on them (see `light`), and the canvas's class
 * dims the rest, so a pointer crossing a pill costs no redraw of the 2,135 others. */
const lit = computed(() => {
  const t = tree.value;
  if (!t || hover.value === null) return null;
  return new Set([...lineUp(t, hover.value), ...below(t, hover.value, kids.value)]);
});
const canvas = ref<HTMLElement | null>(null);
/** The pill and the branch of each node drawn, found again only when the drawing changes. */
let drawn = new Map<number, Element[]>();
let shownLit: Element[] = [];
function light(): void {
  for (const el of shownLit) el.classList.remove("lit");
  shownLit = [];
  const set = lit.value;
  canvas.value?.classList.toggle("lighting", set !== null);
  for (const i of set ?? []) {
    for (const el of drawn.get(i) ?? []) {
      el.classList.add("lit");
      shownLit.push(el);
    }
  }
}
watch(
  [canvas, () => layout.value],
  () => {
    drawn = new Map();
    for (const el of canvas.value?.querySelectorAll<HTMLElement | SVGElement>("[data-i]") ?? []) {
      const i = Number(el.dataset.i);
      drawn.set(i, [...(drawn.get(i) ?? []), el]);
    }
    light();
  },
  { flush: "post" },
);
watch(lit, light, { flush: "post" });
// the branches opened or closed and the zoom, kept once drawn (the zoom moves the scroll too)
watch([open, zoom], () => void nextTick(keep));
onBeforeUnmount(() => {
  drawn = new Map();
  shownLit = [];
});

const left = (depth: number) => width.value - PAD - depth * COL - PILL;
const top = (row: number) => PAD + row * ROW + ROW / 2;

const where = computed(() => new Map(layout.value.placed.map((p) => [p.i, p])));

const CUT_LABEL = { mursal: "مرسل", muallaq: "معلق" } as const;
/** How long the stub of a mursal first narrator is: the link that would lead to the Prophet ﷺ. */
const STUB = 24;

/** A branch: from the left of the teacher's pill to the right of the student's, as thick as the chains it carries;
 * dashed where the data marks the link cut (مرسل، معلق), with its tag in the middle. */
const edges = computed(() => {
  const t = tree.value;
  if (!t) return [];
  return layout.value.placed.flatMap((p) => {
    const node = t.nodes[p.i];
    if (!node) return [];
    const up = node.parent;
    const from = up === null ? undefined : where.value.get(up);
    const [x2, y2] = [left(p.depth) + PILL, top(p.row)];
    const cut = node.cut ?? null;
    const tag = cut && {
      label: CUT_LABEL[cut.kind],
      title: `${CUT_LABEL[cut.kind]}: ${num(cut.chains)} من ${num(node.chains)} سند`,
    };
    if (!from) {
      // a chain's first narrator: no branch, but a stub when his link to the Prophet ﷺ is cut
      if (!cut || !tag) return [];
      return [{ key: `s${p.i}`, i: p.i, d: `M${x2 + STUB} ${y2} L${x2} ${y2}`, w: 2, own: node.own, cut: cut.kind, tag, mid: [x2 + STUB / 2, y2] }];
    }
    const [x1, y1] = [left(from.depth), top(from.row)];
    const bend = (x1 - x2) / 2;
    return [
      {
        key: `${p.i}`,
        i: p.i,
        d: `M${x1} ${y1} C${x1 - bend} ${y1} ${x2 + bend} ${y2} ${x2} ${y2}`,
        w: 1.4 + 7 * Math.sqrt(node.chains / Math.max(1, t.chains)),
        own: node.own,
        cut: cut?.kind ?? null,
        tag,
        mid: [(x1 + x2) / 2, (y1 + y2) / 2],
      },
    ];
  });
});
const cutTags = computed(() => edges.value.filter((e) => e.tag));

const pills = computed(() => {
  const t = tree.value;
  if (!t) return [];
  return layout.value.placed.map((p) => {
    const node = t.nodes[p.i];
    const who = people.value.get(node?.narrator ?? -1);
    const ends = (node?.ends ?? []).flatMap((h) => endOf.value.get(h) ?? []);
    return {
      ...p,
      node,
      who,
      name: shownName(who),
      grade: gradeOf(who),
      madar: madar.value.has(p.i),
      ends,
      x: left(p.depth),
      y: top(p.row),
    };
  });
});

const card = computed(() => {
  const t = tree.value;
  if (!t || selected.value === null) return null;
  const node = t.nodes[selected.value];
  if (!node) return null;
  const who = people.value.get(node.narrator);
  const students = t.nodes.filter((n) => n.parent === selected.value).length;
  return {
    i: selected.value,
    node,
    who,
    grade: gradeOf(who),
    students,
    ends: node.ends.flatMap((h) => endOf.value.get(h) ?? []),
    madar: madar.value.has(selected.value),
    open: open.value.has(selected.value),
  };
});

const loads = latest();

async function load(): Promise<void> {
  if (!Number.isFinite(hadith.value)) return;
  const ticket = loads();
  // read before the tree is drawn again: the drawing scrolls the viewport
  const kept = leftAs.value?.at === here() ? leftAs.value : null;
  busy.value = true;
  selected.value = null;
  hover.value = null;
  const [t, n] = await Promise.all([
    guarded(() => get("/v1/hadith/{id}/chain-tree", { id: hadith.value, scope: scope.value })),
    guarded(() => orNull(get("/v1/nodes/{id}", { id: hadith.value }))),
  ]);
  if (!ticket()) return;
  tree.value = t ?? null;
  head.value = n ?? null;
  if (n) for (const path of [`/chains/${n.id}`, `/chains/${n.id}/${scope.value}`]) nameTab(path, `شجرة الأسانيد: ${hadithName(n)}`);
  if (t && kept) {
    open.value = new Set(kept.open);
    zoom.value = kept.zoom;
    busy.value = false;
    await nextTick();
    const v = viewport.value;
    if (v) {
      v.scrollLeft = kept.left;
      v.scrollTop = kept.top;
    }
    return;
  }
  open.value = t ? initiallyOpen(t) : new Set();
  busy.value = false;
  await nextTick();
  firstZoom();
  await nextTick();
  toStart();
  keep();
}

/** The right side (the Companion) in view, the root's row in the middle. */
function toStart(): void {
  const v = viewport.value;
  const root = layout.value.placed[0];
  if (!v) return;
  v.scrollLeft = v.scrollWidth;
  if (root) v.scrollTop = top(root.row) * scale.value - v.clientHeight / 2;
}

function fit(): void {
  const v = viewport.value;
  if (!v) return;
  const ui = prefs.uiScale / 100;
  const z = Math.min(1, (v.clientWidth - 8) / (width.value * ui), (v.clientHeight - 8) / (height.value * ui));
  zoom.value = Math.max(0.45, Math.round(z * 20) / 20);
}

/** At first: the whole tree when it fits at 85% or more, else full size from the Companion (the names stay readable). */
function firstZoom(): void {
  fit();
  if (zoom.value < 0.85) zoom.value = 1;
}

function zoomBy(step: number): void {
  zoom.value = Math.min(1.6, Math.max(0.3, Math.round((zoom.value + step) * 20) / 20));
}

function toggle(i: number): void {
  const next = new Set(open.value);
  if (next.has(i)) next.delete(i);
  else next.add(i);
  open.value = next;
}

/** The tree grows to the left and down: it is shown from its start again, not where the small one had been. */
function openAll(): void {
  if (tree.value) open.value = allOpen(tree.value);
  void nextTick(toStart);
}
function openToMadar(): void {
  if (tree.value) open.value = initiallyOpen(tree.value);
  void nextTick(toStart);
}

function setScope(s: "hadith" | "takhreej"): void {
  if (s !== scope.value) go(`/chains/${hadith.value}/${s}`);
}

/** A book at the end of a chain as a reference (ReferenceLink.vue): its hadith in the card on hover, in a new tab on
 *  a click. */
function endRef(e: TreeEnd): { node: number; book: string; part: number | null; page: number | null; number: string | null } {
  return { node: e.hadith, book: e.title, part: e.part ?? null, page: e.page ?? null, number: e.number ?? null };
}
const headNumber = computed(() => (head.value?.hadith?.numbering_print1 ?? "").trim() || head.value?.hadith?.numbering_original || "");

/** The ctrl+wheel zooms; a drag on the empty ground moves the tree. */
function wheel(e: WheelEvent): void {
  if (!e.ctrlKey) return;
  e.preventDefault();
  zoomBy(e.deltaY < 0 ? 0.1 : -0.1);
}
let drag: { x: number; y: number; left: number; top: number } | null = null;
function down(e: PointerEvent): void {
  const v = viewport.value;
  if (!v || (e.target as HTMLElement).closest("button, a")) return;
  drag = { x: e.clientX, y: e.clientY, left: v.scrollLeft, top: v.scrollTop };
  v.setPointerCapture(e.pointerId);
}
function move(e: PointerEvent): void {
  const v = viewport.value;
  if (!v || !drag) return;
  v.scrollLeft = drag.left - (e.clientX - drag.x);
  v.scrollTop = drag.top - (e.clientY - drag.y);
}
function up(): void {
  drag = null;
}

function rank(who: TreeNarrator | undefined, key: "rank_ibn_hajar" | "rank_dhahabi"): string {
  return (who?.[key] ?? "").trim();
}

watch([hadith, scope], () => void load(), { immediate: true });
</script>

<template>
  <section
    class="page chains-page"
    data-robotframework-id="chain-tree-page"
  >
    <header class="bar">
      <div
        class="line"
        data-robotframework-id="chain-tree-bar"
      >
        <h2>شجرة الأسانيد</h2>
        <ReferenceLink
          v-if="head"
          class="source cut-end"
          :node="hadith"
          :book="head.book_title"
          :part="head.part_num"
          :page="head.page_num"
          :number="headNumber"
          data-robotframework-id="chain-tree-source"
        >
          {{ head.book_title }} {{ ar(headNumber) }}
          <span
            v-if="head.tarf"
            class="muted"
            data-digits="book"
          >— {{ head.tarf }}</span>
        </ReferenceLink>
        <span class="spacer" />
        <div
          class="scopes"
          role="group"
          aria-label="مدى الشجرة"
        >
          <button
            v-for="s in SCOPES"
            :key="s.scope"
            type="button"
            class="scope"
            :aria-pressed="scope === s.scope"
            :aria-label="s.says"
            :title="s.says"
            :data-robotframework-id="`chain-tree-scope-${s.scope}`"
            @click="setScope(s.scope)"
          >
            {{ s.label }}
          </button>
        </div>
        <template v-if="tree">
          <span class="counts muted">
            <span
              v-for="c in counts"
              :key="c.id"
              :data-robotframework-id="`chain-tree-${c.id}`"
              :data-value="c.n"
            >{{ num(c.n) }} {{ c.of }}</span>
          </span>
          <TreeLegend>
            <p
              class="counts-below muted"
              data-robotframework-id="chain-tree-counts-below"
            >
              {{ counts.map((c) => `${num(c.n)} ${c.of}`).join("، ") }}
            </p>
          </TreeLegend>
          <button
            type="button"
            class="btn btn-text btn-small"
            data-robotframework-id="chain-tree-to-madar"
            @click="openToMadar"
          >
            إلى المدار
          </button>
          <button
            type="button"
            class="btn btn-text btn-small"
            data-robotframework-id="chain-tree-open-all"
            @click="openAll"
          >
            افتح الكل
          </button>
          <button
            type="button"
            class="btn btn-icon btn-text"
            aria-label="تصغير"
            title="تصغير"
            data-robotframework-id="chain-tree-zoom-out"
            @click="zoomBy(-0.1)"
          >
            <i class="pi pi-search-minus" />
          </button>
          <span
            class="zoom num"
            data-robotframework-id="chain-tree-zoom"
            :data-zoom="zoom"
          >{{ ar(Math.round(zoom * 100)) }}٪</span>
          <button
            type="button"
            class="btn btn-icon btn-text"
            aria-label="تكبير"
            title="تكبير"
            data-robotframework-id="chain-tree-zoom-in"
            @click="zoomBy(0.1)"
          >
            <i class="pi pi-search-plus" />
          </button>
          <button
            type="button"
            class="btn btn-icon btn-text"
            aria-label="ملء النافذة"
            title="ملء النافذة"
            data-robotframework-id="chain-tree-fit"
            @click="fit"
          >
            <i class="pi pi-expand" />
          </button>
        </template>
      </div>
    </header>
    <p
      v-if="(narrow || low) && !prefs.treeNoteClosed"
      class="note muted"
      data-robotframework-id="chain-tree-note"
    >
      <span>شجرة الأسانيد أوضح على جهاز لوحي أو حاسوب. وعلى الهاتف اسحبها بإصبعك لترى بقيتها.</span>
      <button
        type="button"
        class="btn btn-icon btn-text btn-secondary"
        aria-label="أغلق التنبيه"
        title="أغلق التنبيه"
        data-robotframework-id="chain-tree-note-close"
        @click="prefs.treeNoteClosed = true"
      >
        <i class="pi pi-times" />
      </button>
    </p>

    <div class="stage">
      <div
        ref="viewport"
        class="viewport"
        dir="ltr"
        data-robotframework-id="chain-tree-viewport"
        @scroll.passive="scrolled"
        @wheel="wheel"
        @pointerdown="down"
        @pointermove="move"
        @pointerup="up"
        @pointercancel="up"
      >
        <p
          v-if="busy"
          class="empty"
        >
          <i class="pi pi-spin pi-spinner" />
        </p>
        <p
          v-else-if="tree && tree.nodes.length === 0"
          class="empty"
          dir="rtl"
          data-robotframework-id="chain-tree-empty"
        >
          <i class="pi pi-sitemap" />
          لا أسانيد مسجلة لهذا الحديث.
        </p>
        <div
          v-else-if="tree"
          class="sizer"
          :style="{ width: `${width * scale}px`, height: `${height * scale}px` }"
        >
          <div
            ref="canvas"
            class="canvas"
            :style="{ width: `${width}px`, height: `${height}px`, transform: `scale(${scale})` }"
          >
            <svg
              class="branches"
              :width="width"
              :height="height"
              :viewBox="`0 0 ${width} ${height}`"
              aria-hidden="true"
            >
              <path
                v-for="e in edges"
                :key="e.key"
                :d="e.d"
                :pathLength="e.cut ? undefined : 1"
                :stroke-width="e.w"
                :class="{ own: e.own, cut: e.cut }"
                :data-i="e.i"
              />
            </svg>
            <span
              v-for="e in cutTags"
              :key="'t' + e.key"
              class="cut-tag"
              :title="e.tag?.title"
              data-robotframework-id="chain-tree-cut"
              :data-kind="e.cut"
              :data-i="e.i"
              :style="{ left: `${e.mid[0]}px`, top: `${e.mid[1]}px` }"
            >{{ e.tag?.label }}</span>
            <div
              v-for="p in pills"
              :key="p.i"
              class="node"
              :data-i="p.i"
              :style="{ left: `${p.x}px`, top: `${p.y}px`, width: `${PILL}px` }"
              dir="rtl"
            >
              <span
                v-if="p.madar"
                class="madar-tag"
                data-robotframework-id="chain-tree-madar"
              >المدار</span>
              <button
                type="button"
                class="pill"
                :class="[p.grade.grade, { own: p.node?.own, madar: p.madar, chosen: selected === p.i }]"
                :data-card-of="p.node?.narrator"
                :data-no-card="selected === p.i ? '' : undefined"
                :aria-label="`${p.who?.name ?? p.name}، ${gradeLabel(p.grade)}، ${num(p.node?.chains ?? 0)} سند`"
                data-robotframework-id="chain-tree-node"
                :data-narrator="p.node?.narrator"
                :data-chains="p.node?.chains"
                @click="selected = p.i"
                @mouseenter="hover = p.i"
                @mouseleave="hover = null"
                @focus="hover = p.i"
                @blur="hover = null"
              >
                <GradeDot :verdict="p.grade" />
                <span class="name cut-end">{{ p.name }}</span>
                <span
                  v-if="(p.node?.chains ?? 0) > 1"
                  class="count num"
                >{{ num(p.node?.chains ?? 0) }}</span>
              </button>
              <button
                v-if="p.kids"
                type="button"
                class="fold"
                :aria-label="p.open ? 'أغلق الفرع' : `افتح الفرع (${num(p.kids)})`"
                :aria-expanded="p.open"
                data-robotframework-id="chain-tree-fold"
                @click="toggle(p.i)"
              >
                {{ p.open ? "−" : `+${num(p.kids)}` }}
              </button>
              <span
                v-if="!p.kids && p.ends.length"
                class="ends"
              >
                <ReferenceLink
                  v-for="e in p.ends.slice(0, 2)"
                  :key="e.hadith"
                  class="end"
                  v-bind="endRef(e)"
                  data-robotframework-id="chain-tree-end"
                  :data-hadith="e.hadith"
                >
                  <i class="pi pi-book" />{{ e.title }} {{ ar(e.number ?? "") }}
                </ReferenceLink>
                <span
                  v-if="p.ends.length > 2"
                  class="more muted"
                >+{{ num(p.ends.length - 2) }}</span>
              </span>
            </div>
          </div>
        </div>
      </div>

      <aside
        v-if="card"
        class="side-card"
        data-robotframework-id="chain-tree-card"
      >
        <header>
          <GradeDot :verdict="card.grade" />
          <h3>{{ card.who?.short_name || card.who?.name || "راوٍ" }}</h3>
          <button
            type="button"
            class="btn btn-icon btn-text btn-small"
            aria-label="إغلاق"
            @click="selected = null"
          >
            <i class="pi pi-times" />
          </button>
        </header>
        <p
          v-if="card.who?.name && card.who.name !== card.who.short_name"
          class="full"
        >
          {{ card.who.name }}
        </p>
        <p
          v-if="card.madar"
          class="chip madar-chip"
        >
          مدار الحديث: عليه تلتقي الأسانيد ومنه تتفرع
        </p>
        <dl>
          <dt>الدرجة</dt>
          <dd data-robotframework-id="chain-tree-card-grade">
            {{ verdictText(card.grade) }}
          </dd>
          <template v-if="rank(card.who, 'rank_ibn_hajar')">
            <dt>ابن حجر</dt>
            <dd
              data-robotframework-id="chain-tree-card-ibn-hajar"
              data-digits="book"
            >
              {{ rank(card.who, "rank_ibn_hajar") }}
            </dd>
          </template>
          <template v-if="rank(card.who, 'rank_dhahabi')">
            <dt>الذهبي</dt>
            <dd
              data-robotframework-id="chain-tree-card-dhahabi"
              data-digits="book"
            >
              {{ rank(card.who, "rank_dhahabi") }}
            </dd>
          </template>
          <template v-if="card.who?.tabaqa">
            <dt>الطبقة</dt>
            <dd>{{ ar(card.who.tabaqa) }}</dd>
          </template>
          <template v-if="card.who?.death_year">
            <dt>الوفاة</dt>
            <dd>{{ ar(card.who.death_year) }}</dd>
          </template>
          <dt>الأسانيد</dt>
          <dd data-robotframework-id="chain-tree-card-chains">
            {{ num(card.node.chains) }} من {{ num(tree?.chains ?? 0) }}
          </dd>
          <template v-if="card.students">
            <dt>رواه عنه</dt>
            <dd>{{ num(card.students) }}</dd>
          </template>
        </dl>
        <ul
          v-if="card.ends.length"
          class="card-ends"
        >
          <li
            v-for="e in card.ends"
            :key="e.hadith"
          >
            <ReferenceLink
              v-bind="endRef(e)"
              data-robotframework-id="chain-tree-card-end"
            />
          </li>
        </ul>
        <div class="actions">
          <button
            v-if="card.node.narrator > 1"
            type="button"
            class="btn btn-small"
            data-robotframework-id="chain-tree-card-narrator"
            @click="openIn(`/narrator/${card.node.narrator}`)"
          >
            <i class="pi pi-user" />
            ترجمة الراوي
          </button>
          <button
            v-if="card.students"
            type="button"
            class="btn btn-outlined btn-small"
            @click="toggle(card.i)"
          >
            {{ card.open ? 'أغلق الفرع' : 'افتح الفرع' }}
          </button>
        </div>
      </aside>
    </div>
  </section>
</template>

<style scoped>
/* the tree has the whole screen under one line */
.chains-page {
  display: flex;
  flex-direction: column;
  height: 100%;
  max-width: none;
  padding: 0;
}
/* nothing round it scrolls: beside a container query (the line's) a page that may scroll is reckoned some px lower at
   every fold of the side menu, and the tree lost them */
:global(.content:has(> .chains-page)) {
  overflow: hidden;
}
.bar {
  container: tree-bar / inline-size;
  flex: none;
  padding: 0.2rem 0.75rem;
  border-bottom: 1px solid var(--border);
}
/* one line at every size: the opening words give way first, then the counts go into «الألوان», and in a line narrower
   than all the rest needs (a large interface in a small window) everything in it, in em, is smaller */
.line {
  display: flex;
  align-items: center;
  gap: 0.4em;
  min-height: 2.1em;
  font-size: min(1rem, 2.15cqi);
  white-space: nowrap;
}
.line > * {
  flex: none;
}
.line h2 {
  font-size: 1.1em;
}
.line .source {
  flex: 0 1 auto;
  min-width: 5em;
  color: var(--accent);
  unicode-bidi: normal;
  font-family: var(--text-font);
  font-size: 1.05em;
}
.line .spacer {
  flex: 1 0 0;
}
.line .btn,
.line :deep(.tree-legend > .btn) {
  padding: 0.3em 0.5em;
  font-size: 0.9em;
}
.line .btn-icon {
  width: 2.2em;
  height: 2.2em;
  padding: 0;
}
.scopes {
  display: inline-flex;
  border: 1px solid var(--border);
  border-radius: 999px;
  overflow: hidden;
}
.scope {
  font: inherit;
  font-size: 0.9em;
  padding: 0.2em 0.8em;
  border: none;
  background: var(--surface);
  color: var(--text-2);
  cursor: pointer;
}
.scope[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
}
.counts {
  display: inline-flex;
  gap: 0.8em;
  font-size: 0.82em;
}
.counts-below {
  display: none;
  margin: 0 0 0.6rem;
}
@container tree-bar (max-width: 62rem) {
  .counts {
    display: none;
  }
  .counts-below {
    display: block;
  }
}
.zoom {
  min-width: 2.8em;
  text-align: center;
  color: var(--muted);
}
/* on a phone, until it is closed */
.note {
  flex: none;
  display: flex;
  align-items: center;
  gap: 0.4rem;
  margin: 0;
  padding: 0.1rem 0.75rem;
  border-bottom: 1px solid var(--border);
  background: var(--surface-2);
  font-size: 0.82rem;
  line-height: 1.5;
}
.note span {
  flex: 1;
}
.note .btn {
  flex: none;
}
.low .note .btn {
  height: 2rem;
}
.stage {
  flex: 1;
  min-height: 0;
  display: flex;
}
.viewport {
  flex: 1;
  overflow: auto;
  position: relative;
  background:
    radial-gradient(circle at 85% 30%, var(--accent-soft) 0%, transparent 55%),
    var(--reader-bg);
  cursor: grab;
  touch-action: none;
}
.viewport:active {
  cursor: grabbing;
}
.sizer {
  position: relative;
  margin-inline-start: auto;
}
/* the tree is drawn in its own px (COL, ROW…) and scaled as a whole by its transform (its zoom times the interface's
   size): its sizes are in --tree-rem, a rem of its own, so the interface's size does not count twice in it */
.canvas {
  --tree-rem: 16px;
  position: absolute;
  top: 0;
  right: 0;
  transform-origin: top right;
  font-size: var(--tree-rem);
}
.canvas :deep(.gdot) {
  width: calc(0.95 * var(--tree-rem));
  height: calc(0.95 * var(--tree-rem));
  font-size: calc(0.65 * var(--tree-rem));
}
.canvas :deep(a.reflink > .pi) {
  font-size: calc(0.75 * var(--tree-rem));
  margin-inline-end: calc(0.2 * var(--tree-rem));
}
.branches {
  position: absolute;
  inset: 0;
  overflow: visible;
}
.branches path {
  fill: none;
  stroke: var(--tree-ray);
  stroke-linecap: round;
  stroke-opacity: 0.55;
  stroke-dasharray: 1;
  stroke-dashoffset: 1;
  animation: draw 0.7s ease-out forwards;
  transition:
    stroke-opacity 0.15s,
    stroke 0.15s;
}
/* a link the data marks cut: dashed, drawn at once (the drawing animation is a dash of its own) */
.branches path.cut {
  stroke: var(--warn);
  stroke-opacity: 0.95;
  stroke-dasharray: 5 4;
  stroke-dashoffset: 0;
  animation: none;
}
.cut-tag {
  position: absolute;
  transform: translate(-50%, -135%);
  padding: 0 calc(0.35 * var(--tree-rem));
  border-radius: 999px;
  background: var(--surface);
  border: 1px solid var(--warn);
  color: var(--warn);
  font-size: calc(0.68 * var(--tree-rem));
  line-height: 1.4;
  white-space: nowrap;
  cursor: help;
}
.lighting .cut-tag:not(.lit) {
  opacity: 0.35;
}
.branches path.own {
  stroke: var(--accent);
  stroke-opacity: 0.85;
}
.branches path.lit {
  stroke: var(--tree-glow);
  stroke-opacity: 1;
}
.lighting .branches path:not(.lit) {
  stroke-opacity: 0.12;
}
@keyframes draw {
  to {
    stroke-dashoffset: 0;
  }
}
@media (prefers-reduced-motion: reduce) {
  .branches path {
    animation: none;
    stroke-dashoffset: 0;
  }
}
.node {
  position: absolute;
  transform: translateY(-50%);
  transition: opacity 0.15s;
}
.lighting .node:not(.lit) {
  opacity: 0.35;
}
.pill {
  display: flex;
  align-items: center;
  gap: calc(0.4 * var(--tree-rem));
  width: 100%;
  padding: calc(0.28 * var(--tree-rem)) calc(0.6 * var(--tree-rem));
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface);
  color: var(--text);
  font-family: var(--text-font);
  font-size: 15px;
  line-height: 1.5;
  cursor: pointer;
  box-shadow: var(--shadow);
  transition:
    border-color 0.15s,
    box-shadow 0.15s;
}
.pill:hover,
.node.lit .pill {
  border-color: var(--tree-glow);
  box-shadow: 0 0 0 1px var(--tree-glow), 0 0 1.2em -0.3em var(--tree-glow);
}
.pill.own {
  border-color: var(--accent);
}
.pill.chosen {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.pill.madar {
  border: 2px solid var(--tree-glow);
  box-shadow:
    0 0 0 3px var(--accent-soft),
    0 0 1.6em -0.2em var(--tree-glow);
  font-weight: 700;
}
.name {
  flex: 1;
  text-align: start;
}
.count {
  font-family: var(--ui-font);
  font-size: calc(0.72 * var(--tree-rem));
  padding: 0 calc(0.4 * var(--tree-rem));
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
}
.madar-tag {
  position: absolute;
  bottom: 100%;
  inset-inline-start: calc(0.8 * var(--tree-rem));
  font-size: calc(0.72 * var(--tree-rem));
  color: var(--tree-glow);
  font-weight: 700;
}
.fold {
  position: absolute;
  inset-inline-end: calc(-1.65 * var(--tree-rem));
  top: 50%;
  transform: translateY(-50%);
  min-width: calc(1.5 * var(--tree-rem));
  height: calc(1.5 * var(--tree-rem));
  padding: 0 calc(0.3 * var(--tree-rem));
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface-2);
  color: var(--text-2);
  font: inherit;
  font-size: calc(0.75 * var(--tree-rem));
  line-height: 1;
  cursor: pointer;
}
.fold:hover {
  border-color: var(--accent);
  color: var(--accent);
}
.ends {
  position: absolute;
  inset-inline-start: calc(100% + calc(0.5 * var(--tree-rem)));
  top: 50%;
  transform: translateY(-50%);
  display: flex;
  gap: calc(0.3 * var(--tree-rem));
  white-space: nowrap;
}
.end {
  display: inline-flex;
  align-items: center;
  gap: calc(0.3 * var(--tree-rem));
  font-size: calc(0.78 * var(--tree-rem));
  padding: calc(0.1 * var(--tree-rem)) calc(0.6 * var(--tree-rem));
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface-2);
  color: var(--accent);
  text-decoration: none;
  unicode-bidi: normal;
}
.end:hover,
.end:focus-visible {
  border-color: var(--accent);
  color: var(--accent);
}
.side-card {
  width: min(20rem, 45%);
  flex: none;
  background: var(--surface);
  border-inline-start: 1px solid var(--border);
  padding: 1rem 1.1rem;
  overflow: auto;
}
.side-card header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
.side-card h3 {
  flex: 1;
  font-family: var(--text-font);
  font-size: 1.35rem;
}
.full {
  font-family: var(--text-font);
  color: var(--text-2);
  margin: 0.3rem 0 0.6rem;
}
.madar-chip {
  white-space: normal;
  margin: 0 0 0.6rem;
}
dl {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 0.35rem 0.8rem;
  margin: 0.4rem 0 0.8rem;
}
dt {
  color: var(--muted);
  font-size: 0.85rem;
}
dd {
  margin: 0;
  font-family: var(--text-font);
}
.card-ends {
  list-style: none;
  padding: 0;
  margin: 0 0 0.8rem;
  display: grid;
  gap: 0.25rem;
}
.actions {
  display: flex;
  gap: 0.5rem;
  flex-wrap: wrap;
}
/* a phone: the line's words were too small to read; it goes on in more lines */
@media (max-width: 36rem) {
  .line {
    flex-wrap: wrap;
    font-size: 0.85rem;
  }
}
</style>
