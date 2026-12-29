<script setup lang="ts">
// بطاقة الراوي: the card a narrator's name opens when the pointer rests on it (../narratorCard.ts). His name, Ibn
// Hajar's grade with its dot and words, al-Dhahabi's, his tabaqa and death; opened from a text of صحيح البخاري or صحيح
// مسلم, what a scholar says of a weak one there, with its place, right under his grade; a link to his whole entry. In the top layer
// (popover="manual", ../popover.ts raise), so a name in a reference's passage (ReferenceCard.vue) shows his card over
// that card; the pointer leaving this card leaves that one too, unless it goes back over it.
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { verdictText } from "../grade";
import { card, closeCard, leave, stay } from "../narratorCard";
import { raise } from "../popover";
import { leaveRef, refCard } from "../refCard";
import { ar, num, prefs } from "../prefs";
import { open } from "../router";
import type { Searched } from "../marks";
import GradeDot from "./GradeDot.vue";
import TermText from "./TermText.vue";
import ReferenceLink from "./ReferenceLink.vue";

const el = ref<HTMLElement | null>(null);
const WIDTH = 352;

/** Under the name, or above it when there is no room below; beside a row of a list that opens beside it (`beside`,
 *  where there is room), so that the next rows stay in sight; inside the window; as much wider as the interface is larger
 *  (Settings): its words are in rem. No higher than the room there: it scrolls. */
const style = computed(() => {
  const a = card.at;
  const width = Math.min(Math.round((WIDTH * prefs.uiScale) / 100), window.innerWidth - 16);
  const under = window.innerHeight - a.bottom - 14;
  const over = a.top - 14;
  const below = under > 246 || under >= over;
  const beside = card.beside ? [a.left - width - 10, a.right + 10].find((x) => x >= 8 && x + width <= window.innerWidth - 8) : undefined;
  if (beside !== undefined) {
    const down = window.innerHeight - a.top - 8;
    const up = a.bottom - 8;
    return {
      width: `${width}px`,
      left: `${beside}px`,
      ...(down > 246 || down >= up ? { top: `${a.top}px`, maxHeight: `${down}px` } : { bottom: `${window.innerHeight - a.bottom}px`, maxHeight: `${up}px` }),
    };
  }
  const right = Math.min(window.innerWidth - 8, Math.max(width + 8, a.right));
  return {
    width: `${width}px`,
    left: `${right - width}px`,
    maxHeight: `${below ? under : over}px`,
    ...(below ? { top: `${a.bottom + 6}px` } : { bottom: `${window.innerHeight - a.top + 6}px` }),
  };
});

/** Each narrator opened is put over what is shown (once the card is drawn). */
watch(
  () => card.id,
  async (id) => {
    if (id === null) return;
    await nextTick();
    raise(el.value);
  },
);

/** Left for the card of a term in his grade, it stays (that card leaves it in turn). */
function left(e: MouseEvent): void {
  if (e.relatedTarget instanceof Element && e.relatedTarget.closest(".tcard")) return;
  leave();
  if (refCard.place !== null && !(e.relatedTarget instanceof Element && e.relatedTarget.closest(".rcard"))) leaveRef();
}

/** Escape closes it wherever the keyboard is. */
function onKey(e: KeyboardEvent): void {
  if (e.key === "Escape" && card.id !== null) closeCard();
}
document.addEventListener("keydown", onKey);
onBeforeUnmount(() => document.removeEventListener("keydown", onKey));
/** So does the window changing its size: the card is placed for the one it opened in. */
window.addEventListener("resize", closeCard);
onBeforeUnmount(() => window.removeEventListener("resize", closeCard));

/** What scholars say of him in the book he is read in («روى له مسلم مقرونا بغيره»): there a red dot is a question. */
const said = computed(() => (card.narrator?.sahih_words ?? []).filter((w) => w.book_id === card.textOf));
/** The words are marked where they stand: by the data's passage, else as they are written. */
const wordsOf = (w: { text: string; source: { link_ids: number[] } }): Searched | null =>
  w.source.link_ids.length > 0 ? null : { label: w.text, words: { mode: "exact", combine: "phrase", text: w.text } };

function openEntry(): void {
  const id = card.id;
  closeCard();
  if (id !== null) open(`/narrator/${id}`);
}
</script>

<template>
  <div
    v-if="card.id !== null"
    ref="el"
    class="ncard card"
    popover="manual"
    role="dialog"
    aria-label="بطاقة الراوي"
    data-robotframework-id="narrator-card"
    :data-narrator="card.id"
    :style="style"
    dir="rtl"
    @mouseenter="stay"
    @mouseleave="left"
  >
    <p
      v-if="card.failed"
      class="muted"
    >
      تعذّرت قراءة الراوي.
    </p>
    <p
      v-else-if="!card.narrator"
      class="muted"
    >
      <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
    </p>
    <template v-else>
      <header>
        <GradeDot :verdict="card.narrator.grade" />
        <strong data-robotframework-id="narrator-card-name">{{ card.narrator.short_name || card.narrator.name }}</strong>
      </header>
      <p
        v-if="card.narrator.name && card.narrator.name !== card.narrator.short_name"
        class="full"
      >
        {{ card.narrator.name }}
      </p>
      <p
        class="grade"
        data-robotframework-id="narrator-card-grade"
      >
        {{ verdictText(card.narrator.grade) }}
      </p>
      <blockquote
        v-for="w in said"
        :key="w.source.node_id"
        data-robotframework-id="narrator-card-sahih"
      >
        <span data-digits="book">«{{ w.text }}»</span>
        <footer>
          {{ w.scholar }}،
          <ReferenceLink
            :node="w.source.node_id"
            :links="w.source.link_ids"
            :book="w.source.book_title"
            :part="w.source.part"
            :page="w.source.page"
            :searched="wordsOf(w)"
            data-robotframework-id="narrator-card-sahih-ref"
            @click="closeCard"
          />
        </footer>
      </blockquote>
      <dl>
        <template v-if="card.narrator.rank_ibn_hajar">
          <dt>ابن حجر</dt>
          <dd
            data-robotframework-id="narrator-card-ibn-hajar"
            data-digits="book"
          >
            <TermText :text="card.narrator.rank_ibn_hajar" />
          </dd>
        </template>
        <template v-if="card.narrator.rank_dhahabi">
          <dt>الذهبي</dt>
          <dd
            data-robotframework-id="narrator-card-dhahabi"
            data-digits="book"
          >
            <TermText :text="card.narrator.rank_dhahabi" />
          </dd>
        </template>
        <template v-if="card.narrator.tabaqa">
          <dt>الطبقة</dt>
          <dd>{{ ar(card.narrator.tabaqa) }}</dd>
        </template>
        <template v-if="card.narrator.death_year">
          <dt>الوفاة</dt>
          <dd>{{ ar(card.narrator.death_year) }}</dd>
        </template>
        <template v-if="card.narrator.hadiths_count">
          <dt>أحاديثه</dt>
          <dd>{{ num(card.narrator.hadiths_count) }}</dd>
        </template>
      </dl>
      <a
        :href="`#/narrator/${card.id}`"
        class="open"
        data-robotframework-id="narrator-card-open"
        @click.prevent="openEntry"
      >ترجمته كاملة ›</a>
    </template>
  </div>
</template>

<style scoped>
.ncard {
  position: fixed;
  /* the top layer's own place and look (inset 0, margin auto, a border, the system's colours) undone */
  inset: auto;
  margin: 0;
  overflow-y: auto;
  color: var(--text);
  padding: 0.75rem 1rem;
  box-shadow: 0 6px 24px rgb(0 0 0 / 18%);
  font-size: 0.92rem;
  line-height: 1.6;
}
header {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}
header strong {
  font-family: var(--text-font);
  font-size: 1.2rem;
}
.full {
  margin: 0.15rem 0 0;
  color: var(--muted);
  font-size: 0.85rem;
}
.grade {
  margin: 0.4rem 0;
  font-weight: 600;
}
dl {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: 0.15rem 0.8rem;
  margin: 0 0 0.5rem;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
}
/* a scholar's words on him in the book he is read in, and their place */
blockquote {
  margin: 0 0 0.6rem;
  padding-inline-start: 0.7rem;
  border-inline-start: 2px solid var(--border);
}
blockquote > span {
  font-family: var(--text-font);
  font-size: 1.05rem;
}
blockquote footer {
  font-size: 0.85rem;
  color: var(--muted);
}
.open {
  font-size: 0.88rem;
}
</style>
