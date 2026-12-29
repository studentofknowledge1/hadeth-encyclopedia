<script setup lang="ts">
// The card of a term (../termCard.ts): its name and what a book says it is, with the place in the book. Defined by several
// texts, it asks which first: a line for each, its book, part and page over the first words of what it says. The arrow down
// goes from the term into the card, where the arrows go from a choice to the next. In the top layer, over the card of the
// narrator or the reference the term is in, which stays open under it.
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { cardStyle, closesWithPage } from "../cards";
import { card, closeCard, leave } from "../narratorCard";
import { raise } from "../popover";
import { prefs } from "../prefs";
import { closeRefCard, leaveRef, placePath, placeText, refCard } from "../refCard";
import { open } from "../router";
import { onceItMoves, pointerAtRest } from "../still";
import { closeTermCard, type Definition, leaveTerm, stayTerm, termCard } from "../termCard";
import { termPath } from "../terms";

const el = ref<HTMLElement | null>(null);
const WIDTH = 480;
const TALLEST = 420;

/** On the side with more room, unless all of it fits under the term: a definition can be of 2,600 letters. */
const style = computed(() => cardStyle(termCard.at, { width: Math.round((WIDTH * prefs.uiScale) / 100), tallest: TALLEST, enough: TALLEST }));

/** The texts to choose from are of one book, or of several. */
const books = computed(() => new Set(termCard.definitions?.map((d) => d.place.book)).size);

/** Each term opened is put over what is shown (once the card is drawn). */
watch(
  () => termCard.term,
  async (term) => {
    if (term === null) return;
    await nextTick();
    raise(el.value);
  },
);

/** The pointer leaving the card leaves the ones under it too, unless it goes back over them. */
function left(e: MouseEvent): void {
  const to = e.relatedTarget instanceof Element ? e.relatedTarget : null;
  if (to?.closest(".ctx")) return;
  // the card changed its size under a pointer at rest: what it is on is known when it moves
  if (onceItMoves(() => el.value !== null && !el.value.matches(":hover") && goneTo(null))) return;
  goneTo(to);
}
function goneTo(to: Element | null): void {
  leaveTerm();
  if (card.id !== null && !to?.closest(".ncard")) leave();
  if (refCard.place !== null && !to?.closest(".rcard, .ncard")) leaveRef();
}

const stops = (): HTMLElement[] => [...(el.value?.querySelectorAll<HTMLElement>("button, .body[tabindex]") ?? [])];

/** Shows a definition, or the choices again (null); the keyboard, when it is in the card, goes on in what is shown. */
async function choose(d: Definition | null): Promise<void> {
  const typing = el.value?.contains(document.activeElement) ?? false;
  const from = termCard.chosen;
  pointerAtRest();
  termCard.chosen = d;
  await nextTick();
  stayTerm();
  if (typing) stops()[d === null && from !== null ? (termCard.definitions?.indexOf(from) ?? 0) : 0]?.focus();
}

/** The keyboard on the term: the arrow down goes into the card; in it, the arrows go through the choices. */
let opener: HTMLElement | null = null;
function onArrow(e: KeyboardEvent): void {
  if (termCard.term === null || (e.key !== "ArrowDown" && e.key !== "ArrowUp") || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
  const on = document.activeElement;
  if (!(on instanceof HTMLElement)) return;
  const all = stops();
  if (e.key === "ArrowDown" && on.matches(`.term-link[href="#${termPath(termCard.term)}"]`)) {
    opener = on;
    all[0]?.focus();
  } else if (on.matches(".tcard .choice")) {
    const next = all.indexOf(on) + (e.key === "ArrowDown" ? 1 : -1);
    if (next < 0) opener?.focus();
    else all[next]?.focus();
  } else return;
  e.preventDefault();
}
document.addEventListener("keydown", onArrow);
onBeforeUnmount(() => document.removeEventListener("keydown", onArrow));

/** Closed while the keyboard is in it, the keyboard is on the term again. */
closesWithPage(el, () => {
  if (el.value?.contains(document.activeElement)) opener?.focus();
  closeTermCard();
});

function focusLeft(e: FocusEvent): void {
  if (!(e.relatedTarget instanceof Element && el.value?.contains(e.relatedTarget))) leaveTerm(e);
}

function go(path: string): void {
  closeTermCard();
  closeCard();
  closeRefCard();
  open(path);
}
</script>

<template>
  <div
    v-if="termCard.term !== null"
    ref="el"
    class="tcard card"
    popover="manual"
    role="dialog"
    aria-label="معنى المصطلح"
    data-robotframework-id="term-card"
    :data-term="termCard.term"
    :style="style"
    dir="rtl"
    @mouseenter="stayTerm"
    @mouseleave="left"
    @focusin="stayTerm"
    @focusout="focusLeft"
  >
    <header>
      <i class="pi pi-info-circle" />
      <strong data-robotframework-id="term-card-name">{{ termCard.name }}</strong>
      <button
        v-if="termCard.chosen !== null && (termCard.definitions?.length ?? 0) > 1"
        type="button"
        class="back btn btn-secondary btn-text"
        data-robotframework-id="term-card-back"
        @click="choose(null)"
      >
        <i class="pi pi-arrow-right" /> التعريفات الأخرى
      </button>
    </header>
    <p
      v-if="termCard.failed"
      class="muted"
      data-robotframework-id="term-card-failed"
    >
      تعذّرت قراءة التعريف.
    </p>
    <p
      v-else-if="termCard.definitions === null"
      class="muted"
    >
      <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
    </p>
    <template v-else-if="termCard.chosen !== null">
      <a
        :href="'#' + placePath(termCard.chosen.place)"
        class="reflink"
        title="افتح الكتاب على هذا الموضع"
        data-robotframework-id="term-card-ref"
        @click.prevent="go(placePath(termCard.chosen.place))"
      ><i class="pi pi-book" /> {{ placeText(termCard.chosen.place) }}</a>
      <div
        class="body"
        tabindex="0"
        data-digits="book"
        data-robotframework-id="term-card-text"
      >
        <p
          v-for="(text, i) in termCard.chosen.texts"
          :key="i"
        >
          {{ text }}
        </p>
      </div>
    </template>
    <template v-else>
      <p
        class="ask"
        data-robotframework-id="term-card-ask"
      >
        {{ books > 1 ? "عرّفه أكثر من كتاب، فاختر:" : "عرّفه الكتاب في أكثر من موضع، فاختر:" }}
      </p>
      <ul class="body">
        <li
          v-for="d in termCard.definitions"
          :key="d.place.node"
        >
          <button
            type="button"
            class="choice"
            data-robotframework-id="term-card-choice"
            :data-node="d.place.node"
            @click="choose(d)"
          >
            <span class="book">{{ placeText(d.place) }}</span>
            <span
              class="words"
              data-digits="book"
            >{{ d.texts[0] }}</span>
          </button>
        </li>
      </ul>
    </template>
    <a
      :href="'#' + termPath(termCard.term)"
      class="open"
      data-robotframework-id="term-card-open"
      @click.prevent="go(termPath(termCard.term))"
    >مدخله في «المصطلحات» ›</a>
  </div>
</template>

<style scoped>
/* shown (in the top layer) as a column; hidden before it is raised, as a popover is */
.tcard:popover-open {
  display: flex;
}
.tcard {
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
.tcard > p {
  margin: 0;
}
header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  color: var(--accent);
}
header strong {
  font-family: var(--text-font);
  font-size: 1.2rem;
}
.back {
  margin-inline-start: auto;
  display: inline-flex;
  align-items: center;
  gap: 0.3rem;
  padding: 0.1rem 0.4rem;
  font-size: 0.85rem;
}
.reflink {
  align-self: flex-start;
  font-size: 0.88rem;
}
.body {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  margin: 0;
  /* the scrollbar's side (the left) a little wider: it is drawn over the content */
  padding: 0;
  padding-inline-end: 0.75rem;
}
div.body {
  font-family: var(--text-font);
  font-size: 1.15rem;
  line-height: 1.9;
  white-space: pre-line;
}
/* several of one text, one under another */
div.body p {
  margin: 0;
}
div.body p + p {
  margin-top: 0.4rem;
  padding-top: 0.4rem;
  border-top: 1px solid var(--border);
}
ul.body {
  list-style: none;
}
.choice {
  display: block;
  width: 100%;
  padding: 0.35rem 0.5rem;
  border: 0;
  border-radius: 6px;
  background: none;
  color: inherit;
  font: inherit;
  text-align: start;
  cursor: pointer;
}
.choice:hover,
.choice:focus-visible {
  background: var(--accent-soft);
}
.book {
  display: block;
  color: var(--accent);
}
/* the first words, on one line */
.words {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-family: var(--text-font);
  font-size: 1.05rem;
}
.open {
  align-self: flex-start;
  font-size: 0.88rem;
}
</style>
