<script setup lang="ts">
// The reference's card (../refCard.ts): opened over the page by a reference (ReferenceLink.vue), it shows the book,
// the part and page, and the passage in its text, marked and brought into view, to be read without leaving the tab; a
// link opens the book there in a new tab, as the reference's click does. It is in the top layer (popover="manual",
// ../popover.ts raise), so a reference inside a word's explanation (itself a popover) shows its card over it; a
// narrator's card opened from a name in the passage comes over it in turn, and the pointer going into that card keeps
// this one (NarratorCard.vue leaves it as the pointer leaves).
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { named } from "../keys";
import { closeRefCard, leaveRef, placePath, placeText, refCard, stayRef } from "../refCard";
import { raise } from "../popover";
import { open } from "../router";
import { prefs } from "../prefs";
import { openAt } from "../searched";
import { soundnessOf } from "../soundness";
import PieceText from "./PieceText.vue";
import { citedMatn, citedText, NO_MATN, toClipboardWhenRead, withRulings, type Cited } from "../copy";

const el = ref<HTMLElement | null>(null);
const body = ref<HTMLElement | null>(null);
const WIDTH = 560;
/** A whole text read in place (a search's hit): as wide as a reader's line, as tall as most of the window; half of it
 *  where the window holds few lines (a small one, or a large interface), so that the results are still seen. */
const LARGE_WIDTH = 880;
const LARGE_HEIGHT = 0.72;
const FEW_LINES = 640;
const HALF = 0.5;
/** The least room under the reference for a large card there, before the side with more room is taken. */
const LARGE_ROOM = 360;
const GAP = 6;

const large = computed(() => refCard.place?.large === true);

/** Under the reference, or above it when there is more room there; inside the window, as tall as the room allows.
 *  Never over the reference: the pointer resting on it must still click it (a large card over a hit took the click).
 *  As much wider as the interface is larger (Settings): its words are in rem. */
const style = computed(() => {
  const a = refCard.at;
  const ui = prefs.uiScale / 100;
  const width = Math.min(Math.round((large.value ? LARGE_WIDTH : WIDTH) * ui), window.innerWidth - 16);
  const tallest = large.value ? Math.round(window.innerHeight * (window.innerHeight / ui < FEW_LINES ? HALF : LARGE_HEIGHT)) : 460;
  const roomBelow = window.innerHeight - a.bottom - GAP - 8;
  const roomAbove = a.top - GAP - 8;
  const below = roomBelow >= (large.value ? Math.min(LARGE_ROOM, tallest) : 320) || roomBelow >= roomAbove;
  const right = Math.min(window.innerWidth - 8, Math.max(width + 8, a.right));
  return {
    width: `${width}px`,
    left: `${right - width}px`,
    maxHeight: `${Math.min(tallest, below ? roomBelow : roomAbove)}px`,
    ...(below ? { top: `${a.bottom + GAP}px` } : { bottom: `${window.innerHeight - a.top + GAP}px` }),
  };
});

/** Each reference opened is put over what is shown (once the card is drawn). */
watch(
  () => refCard.place,
  async (p) => {
    if (p === null) return;
    await nextTick();
    raise(el.value);
  },
);

/** The pointer leaving the card for the narrator's card it opened keeps it (that card leaves it in turn), and for the
 *  menu of a right click in it. */
function left(e: MouseEvent): void {
  if (!(e.relatedTarget instanceof Element && e.relatedTarget.closest(".ncard, .ctx"))) leaveRef();
}

/** The text read, or its matn alone (a hadith's), copied with its reference as the reader's buttons give it (copy.ts);
 *  «نُسخ» said a moment. */
const copied = ref<"text" | "matn" | null>(null);
const cited = computed<Cited | null>(() => {
  const p = refCard.place;
  return p === null || refCard.content === null ? null : { content: refCard.content, book: p.book, number: p.number, part: p.part, page: p.page };
});
const matn = computed(() => (cited.value === null ? null : citedMatn(cited.value)));
let copiedFor: ReturnType<typeof setTimeout> | undefined;
async function copy(what: "text" | "matn" = "text"): Promise<void> {
  const node = refCard.place?.node;
  if (cited.value === null || node === undefined) return;
  const text = what === "matn" ? matn.value : citedText(cited.value);
  if (text === null || !(await toClipboardWhenRead(soundnessOf(node).then((s) => withRulings(text, s))))) return;
  copied.value = what;
  clearTimeout(copiedFor);
  copiedFor = setTimeout(() => (copied.value = null), 1800);
}
watch(() => refCard.place, () => (copied.value = null));

/** Ctrl+C with nothing selected, outside a box: the card's text copied, the keyboard's way to its button. */
const copyKey = (e: KeyboardEvent): boolean =>
  !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) &&
  (e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && (e.key.toLowerCase() === "c" || e.code === "KeyC") && (window.getSelection()?.isCollapsed ?? true);

/** Escape closes it wherever the keyboard is, as the page's scroll and another screen do. */
function onKey(e: KeyboardEvent): void {
  if (refCard.place === null) return;
  if (e.key === "Escape") closeRefCard();
  else if (copyKey(e)) {
    e.preventDefault();
    void copy();
  }
}
document.addEventListener("keydown", onKey);
onBeforeUnmount(() => document.removeEventListener("keydown", onKey));

/** The room kept over a passage too long for the card's text: a few pixels, its first line not on the edge. */
const OVER_LONG = 8;

/** The first passage marked, brought to a third of the card's text; a longer one shown whole, its end at the text's
 *  end, and one longer than the text from its start (a scholar's saying on a topic of the sciences can be). */
watch(
  () => refCard.content,
  async () => {
    await nextTick();
    const b = body.value;
    // the passage of a reference; for a search's hit the first word searched
    const mark = b?.querySelector<HTMLElement>(".passage") ?? b?.querySelector<HTMLElement>("mark") ?? null;
    if (b && mark) {
      const over = Math.max(OVER_LONG, Math.min(b.clientHeight / 3, b.clientHeight - mark.offsetHeight));
      b.scrollTop = Math.max(0, mark.offsetTop - over);
    } else if (b) b.scrollTop = 0;
  },
);

/** The page scrolled under the card leaves it behind: it closes (a scroll of its own text is its own). */
function onScroll(e: Event): void {
  if (refCard.place !== null && !el.value?.contains(e.target as Node)) closeRefCard();
}
document.addEventListener("scroll", onScroll, { capture: true, passive: true });
onBeforeUnmount(() => document.removeEventListener("scroll", onScroll, { capture: true }));
/** So does the window changing its size: the card is placed for the one it opened in. */
window.addEventListener("resize", closeRefCard);
onBeforeUnmount(() => window.removeEventListener("resize", closeRefCard));

function openBook(): void {
  const p = refCard.place;
  closeRefCard();
  if (p === null) return;
  // a search's hit opens with its words marked, as a click on the hit does
  open(placePath(p));
  if (p.searched) openAt(p.searched);
}
</script>

<template>
  <div
    v-if="refCard.place !== null"
    ref="el"
    class="rcard card"
    :class="{ large }"
    popover="manual"
    role="dialog"
    aria-label="الموضع في الكتاب"
    data-robotframework-id="reference-card"
    :data-node="refCard.place.node"
    :style="style"
    dir="rtl"
    @mouseenter="stayRef"
    @mouseleave="left"
  >
    <header>
      <i class="pi pi-book" />
      <strong data-robotframework-id="reference-card-title">{{ placeText(refCard.place) }}</strong>
      <button
        type="button"
        class="copy btn btn-secondary btn-text"
        :title="`انسخ النص كله مع مرجعه (${named('Ctrl+C')})`"
        aria-label="انسخ النص كله مع مرجعه"
        :disabled="refCard.content === null"
        data-robotframework-id="reference-card-copy"
        @click="copy('text')"
      >
        <i :class="copied === 'text' ? 'pi pi-check' : 'pi pi-copy'" />
        <span
          v-if="copied === 'text'"
          role="status"
        >نُسخ</span>
      </button>
      <button
        v-if="refCard.place.number"
        type="button"
        class="copy matn btn btn-secondary btn-text"
        :title="cited !== null && matn === null ? NO_MATN : 'انسخ المتن مع مرجعه'"
        aria-label="انسخ المتن مع مرجعه"
        :disabled="matn === null"
        data-robotframework-id="reference-card-copy-matn"
        @click="copy('matn')"
      >
        <i :class="copied === 'matn' ? 'pi pi-check' : 'pi pi-copy'" />
        <span :role="copied === 'matn' ? 'status' : undefined">{{ copied === "matn" ? "نُسخ" : "المتن" }}</span>
      </button>
    </header>
    <div
      ref="body"
      class="body"
      :data-text-of="refCard.textOf"
      data-robotframework-id="reference-card-text"
    >
      <p
        v-if="refCard.failed"
        class="muted"
      >
        تعذّرت قراءة النص.
      </p>
      <p
        v-else-if="refCard.busy"
        class="muted"
      >
        <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
      </p>
      <PieceText
        v-else
        :content="refCard.content"
        :passages="refCard.place.links"
        :marks="refCard.marks"
      />
    </div>
    <a
      :href="'#' + placePath(refCard.place)"
      class="open"
      data-robotframework-id="reference-card-open"
      @click.prevent="openBook"
    >افتح الكتاب على هذا الموضع ›</a>
  </div>
</template>

<style scoped>
/* shown (in the top layer) as a column; hidden before it is raised, as a popover is */
.rcard:popover-open {
  display: flex;
}
.rcard {
  position: fixed;
  /* the top layer's own place and look (inset 0, margin auto, a border, the system's colours) undone */
  inset: auto;
  margin: 0;
  overflow: visible;
  color: var(--text);
  flex-direction: column;
  gap: 0.4rem;
  padding: 0.75rem 1rem;
  box-shadow: 0 6px 24px rgb(0 0 0 / 18%);
  font-size: 0.92rem;
  line-height: 1.6;
}
header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding-bottom: 0.35rem;
  border-bottom: 1px solid var(--border);
  color: var(--accent);
}
header .pi {
  font-size: 0.85rem;
}
.copy {
  margin-inline-start: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.1rem 0.4rem;
  font-size: 0.85rem;
}
.copy.matn {
  margin-inline-start: 0;
}
.body {
  position: relative;
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  /* the scrollbar's side (the left) a little wider: it is drawn over the content */
  padding-inline: 0.3rem 0.75rem;
}
.body :deep(.text) {
  font-size: 1.12rem;
  line-height: 2;
}
/* a whole text read in place: the reader's size, nearly */
.large .body :deep(.text) {
  font-size: 1.35rem;
  line-height: 2.1;
}
.large header {
  font-size: 1rem;
}
.open {
  align-self: flex-start;
  font-size: 0.88rem;
}
</style>
