<script setup lang="ts">
// A narration in the tree of the texts (TakhreejScreen.vue): its book with the author, the part, the page and the
// number, then its matn, the words the text compared with has not underlined, as «متفق» does (CounterpartList.vue). A
// long matn is cut to the part where the two meet, whole at a click. Where the chain of a narration already drawn ends,
// only its reference.
import { computed, inject, onBeforeUnmount, onMounted, ref } from "vue";
import { matnOf } from "../copy";
import { ALIKE, compare, partOf, runsOf, wordsOf } from "../matnDiff";
import { plainText } from "../markup";
import { authorBeside, type Row } from "../matntree";
import { placeText, refHandlers, type Place } from "../refCard";
import { MATNS } from "./matnContext";

const props = defineProps<{ row: Row }>();
const c = inject(MATNS)!;

const id = computed(() => props.row.hadith);
const n = computed(() => c.narrations.value.get(id.value));
const place = computed((): Place => ({
  node: id.value, links: [], book: n.value?.title ?? null, part: n.value?.part ?? null, page: n.value?.page ?? null,
  number: n.value?.number ?? null, large: true,
}));
const author = computed(() => (n.value === undefined ? null : authorBeside(n.value)));

const el = ref<HTMLElement | null>(null);
let unwatch: (() => void) | undefined;
onMounted(() => {
  if (el.value !== null) unwatch = c.watchRow(el.value);
});
onBeforeUnmount(() => unwatch?.());

const near = computed(() => c.near.has(props.row.key));
const content = computed(() => (near.value && !props.row.again ? c.texts.value.get(id.value) : undefined));
const matn = computed(() => (content.value === undefined ? null : matnOf(content.value)));
const words = computed(() => (matn.value === null ? null : wordsOf(matn.value)));
/** The book's text of a narration whose matn the data does not tag, mostly for its book gives none («بمثله»). */
const untagged = computed(() => (content.value === undefined || matn.value !== null ? null : wordsOf(plainText(content.value ?? ""))));

const isBase = computed(() => c.base.value === id.value);
const compared = computed(() => (isBase.value || words.value === null || c.baseWords.value === null ? null : compare(words.value, c.baseWords.value)));
/** Whether what differs is marked: not where that is nearly all of it. A short text whose words are most of them in the
 *  other («إنما الأعمال بالنية») is marked, however long the other is. */
const alike = computed(() => {
  const all = compared.value;
  if (all === null) return false;
  const spoken = words.value?.filter((w) => w.key !== "").length ?? 0;
  return all.share >= ALIKE || all.a.filter((i) => i >= 0).length * 2 >= spoken;
});
const part = computed(() => {
  const ws = words.value;
  if (ws === null) return null;
  if (isBase.value && c.basePart.value !== null) return c.basePart.value;
  const to = c.basePart.value;
  return partOf(ws, (i) => {
    const at = compared.value?.a[i] ?? -1;
    return at >= 0 && (to === null || (at >= to.from && at < to.to));
  });
});
/** What is read: the matn, or the book's text (its beginning, when long). */
const read = computed(() => words.value ?? untagged.value ?? []);
const drawn = computed(() => part.value ?? partOf(read.value, () => false));
const long = computed(() => drawn.value.to - drawn.value.from < read.value.length);
const unfolded = computed(() => c.whole.value || c.unfolded.value.includes(id.value));
const runs = computed(() => runsOf(read.value, alike.value ? (compared.value?.a ?? null) : null, unfolded.value ? undefined : drawn.value));

/** About the height of a text not drawn yet, for the scroll: a word is 9 characters with its marks, some 0.6 of a text
 *  are its matn, 16 words are a line. */
const guess = computed(() => {
  const all = ((c.texts.value.get(id.value)?.length ?? 900) / 9) * 0.6;
  return `${3 + 2.5 * Math.ceil(Math.min(all, c.whole.value ? 800 : 80) / 16)}rem`;
});
</script>

<template>
  <article
    ref="el"
    class="mrow"
    :class="{ again: row.again, base: isBase && !row.again, opened: !row.again && c.opened(id) }"
    :data-key="row.key"
    :data-hadith="id"
    :data-robotframework-id="row.again ? 'takhreej-again' : 'takhreej-text'"
    :style="near || row.again ? undefined : { minHeight: guess }"
  >
    <p class="head">
      <a
        class="where"
        :href="'#/node/' + id"
        data-robotframework-id="takhreej-member"
        data-cell
        tabindex="-1"
        v-bind="refHandlers(place)"
        @click.prevent="c.open(id)"
      ><b>{{ n?.title }}</b><span
        v-if="author"
        class="author"
        data-robotframework-id="takhreej-author"
      >{{ ` ${author}` }}</span> <span class="num">{{ placeText({ ...place, book: null }) }}</span></a>
      <template v-if="row.again">
        <button
          type="button"
          class="link"
          title="له أكثر من إسناد، ومتنه عند أولها"
          data-robotframework-id="takhreej-to-text"
          @click="c.toText(id)"
        >
          متنه أعلاه
        </button>
      </template>
      <template v-else>
        <span
          v-if="id === c.own.value"
          class="chip"
          data-robotframework-id="takhreej-own"
        >هذا الحديث</span>
        <span
          v-if="c.notes.value.get(id)"
          class="note"
          title="وصف هذا المتن بالنسبة إلى المتن الذي تُقارن به المتون"
          data-robotframework-id="takhreej-note"
        >{{ c.notes.value.get(id) }}</span>
        <span
          v-if="isBase && id !== c.own.value"
          class="chip"
        >تُقارن به المتون</span>
        <button
          v-if="!isBase && near && words !== null"
          type="button"
          class="link with"
          title="قارن المتون كلها بهذا المتن"
          data-robotframework-id="takhreej-compare-with"
          @click="c.compareWith(id)"
        >
          قارن به
        </button>
      </template>
    </p>
    <template v-if="near && !row.again">
      <p
        v-if="words !== null"
        class="matn"
        data-digits="book"
        data-robotframework-id="takhreej-matn"
      >
        <span><template
          v-for="(p, k) in runs"
          :key="k"
        ><span
          v-if="p.differs"
          class="differs"
          data-robotframework-id="takhreej-differs"
        >{{ p.text }}</span><template v-else>{{ p.text }}</template></template></span>
      </p>
      <template v-else-if="untagged !== null">
        <p
          class="muted hint"
          data-robotframework-id="takhreej-untagged"
        >
          لم يُميَّز المتن في هذا النص، فهذا نصه كما في الكتاب:
        </p>
        <p
          class="matn muted"
          data-digits="book"
        >
          {{ runs.map((r) => r.text).join("") }}
        </p>
      </template>
      <p
        v-if="compared !== null && !alike"
        class="muted hint"
        data-robotframework-id="takhreej-unlike"
      >
        أكثر ألفاظه ليست في المتن الذي يُقارن به، فلم يوضع تحتها خط.
      </p>
      <button
        v-if="long && !c.whole.value"
        type="button"
        class="link"
        :aria-expanded="unfolded"
        data-robotframework-id="takhreej-whole"
        @click="c.unfold(id)"
      >
        {{ `${unfolded ? "اختصر" : "اقرأ"} ${words === null ? "النص" : "المتن"}${unfolded ? "" : " كاملًا"}` }}
      </button>
    </template>
  </article>
</template>

<style scoped>
.mrow {
  flex: 1;
  min-width: 0;
  padding: 0.3rem 0.6rem 0.75rem;
  border-bottom: 1px solid var(--border);
  /* those out of sight are not laid out again (a resize, the interface's size) */
  content-visibility: auto;
  contain-intrinsic-size: auto 7rem;
}
.mrow.again {
  padding-block: 0.3rem;
  contain-intrinsic-size: auto 2.5rem;
}
.mrow.base {
  background: var(--accent-soft);
  border-radius: 6px;
  border-bottom-color: transparent;
}
.mrow p {
  margin: 0;
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0 0.7rem;
  min-height: 1.9rem;
  font-size: 0.95rem;
}
.where {
  unicode-bidi: isolate;
}
.author {
  color: var(--muted);
}
.again .where,
.again .where b {
  color: var(--muted);
  font-weight: 400;
}
.where .num {
  color: var(--text-2);
}
.note {
  font-size: 0.82rem;
  padding: 0 0.6rem;
  border-radius: 999px;
  color: var(--good);
  border: 1px solid currentColor;
}
.matn {
  font-family: var(--text-font);
  font-size: 1.3rem;
  line-height: 1.95;
}
.matn.muted {
  font-size: 1.1rem;
}
.hint {
  font-size: 0.85rem;
}
.differs {
  text-decoration: underline dotted var(--warn);
  text-decoration-thickness: 1.5px;
  text-underline-offset: 0.4em;
}
.link {
  padding: 0;
  border: 0;
  background: none;
  color: var(--accent);
  font: inherit;
  font-size: 0.85rem;
  cursor: pointer;
}
.link:hover {
  text-decoration: underline;
}
.with {
  margin-inline-start: auto;
}
</style>
