<script setup lang="ts">
import { ref, watch } from "vue";
import { get } from "../api";
import { open } from "../router";
import { countedParts, TEXTS } from "../counted";
import { ar } from "../prefs";
import { readMarks, type Searched } from "../marks";
import { excerpt, type Part, pastMatn } from "../snippet";
import { latest } from "../latest";
import { guarded } from "../store";
import { openAt } from "../searched";
import ListPager from "./ListPager.vue";
import { TEXT_PAGE_SIZE } from "../pager";
import { closeRefCard, enterRef, leaveRef, type Place } from "../refCard";
import { useOpened } from "../listState";
import { sayingsOf } from "../soundness";
import SoundnessLine from "./SoundnessLine.vue";
import { followResults } from "../results";
import { pathOf, setStateOf, tabs } from "../tabs";


/** A list of texts by their numbers: book, number, heading, the beginning of the text and, as under a hit of the search, what
 *  our books say of its soundness; twenty a page (pager.ts).
 *  `searched`: what found them, marked in each, the words round it shown instead of the beginning. `oneBook`: the texts are of one book, whose title and total the page shows already (neither is repeated). */
const props = defineProps<{ ids: number[]; searched?: Searched | null; empty?: string; oneBook?: boolean }>();
const PAGE = TEXT_PAGE_SIZE;

interface Row {
  id: number;
  book: string;
  number: string;
  part: number | null;
  page: number | null;
  head: string;
  parts: Part[];
  /** as in hitRows.ts */
  past: boolean;
}

const rows = ref<Row[]>([]);
/** The page shown, from 1; a screen that comes back to its list as it was gives the page it was at. */
const page = defineModel<number>("page", { default: 1 });
const list = ref<HTMLElement | null>(null);
const busy = ref(false);
/** The last page could not be read (not the same as a list with nothing in it). */
const failed = ref(false);
/** A page belongs to the ids it was read for: a new list makes a page still coming stale. */
const pages = latest();

/** A page of the texts; `fresh` starts the list again (new ids) from its first page. */
async function turn(to: number, fresh = false): Promise<void> {
  if (busy.value && !fresh) return;
  const ticket = pages();
  if (fresh) rows.value = [];
  page.value = to;
  const ids = props.ids;
  const next = ids.slice((to - 1) * PAGE, to * PAGE);
  failed.value = false;
  if (next.length === 0) {
    busy.value = false;
    return;
  }
  busy.value = true;
  const searched = props.searched ?? null;
  const read = await guarded(() => Promise.all([get("/v1/nodes/texts", { ids: next.join(",") }), readMarks(searched, next)]));
  if (!ticket()) return;
  busy.value = false;
  if (read === undefined) {
    failed.value = true;
    return;
  }
  const [nodes, marksOf] = read;
  const by = new Map(nodes.map((n) => [n.id, n]));
  rows.value = [
    ...next.flatMap((id) => {
      const n = by.get(id);
      const content = n?.content ?? null;
      const marks = marksOf(id, content);
      return n === undefined
        ? []
        : [
            {
              id,
              book: n.book_title ?? "",
              number: n.number?.trim() ?? "",
              part: n.part || null,
              page: n.page || null,
              head: (n.tarf ?? "").trim(),
              parts: excerpt(content, marks, searched === null ? 0 : 8, searched === null ? 28 : 20),
              past: pastMatn(content, marks),
            },
          ];
    }),
  ];
}

watch(() => props.ids, (_, before) => void turn(before === undefined ? page.value : 1, true), { immediate: true });

/** The text opened last from a list of texts of the step, marked when the person comes back (listState.ts). */
const opened = useOpened<number>("nodes.opened");
function openText(id: number): void {
  closeRefCard();
  opened.note(id);
  const from = tabs.list.find((t) => t.id === tabs.active);
  const ids = props.ids;
  open("/node/" + id);
  if (props.searched) openAt(props.searched);
  if (from === undefined) return;
  // the text's tab follows the list: the next and previous from inside it (results.ts)
  followResults({
    ids: Object.fromEntries(ids.map((x, i) => [i, x])),
    total: ids.length,
    size: Math.max(ids.length, 1),
    from: from.id,
    place: pathOf(from),
    seen: (_, n) => setStateOf(from.id, "nodes.opened", n),
  });
}

/** A text opened at all that is said of it («الحكم على الحديث»). */
function openSayings(id: number): void {
  sayingsOf.value = id;
  openText(id);
}

/** A text read whole in the large card, as a search's hit is (refCard.ts), the words the list marks marked in it. */
const placeOf = (r: Row): Place => ({
  node: r.id,
  links: [],
  book: r.book || null,
  part: r.part,
  page: r.page,
  number: r.number || null,
  large: true,
  searched: props.searched ?? null,
});
</script>

<template>
  <div class="nodes">
    <p
      v-if="ids.length === 0"
      class="empty"
    >
      {{ empty ?? "لا نصوص." }}
    </p>
    <template v-else>
      <p
        v-if="!oneBook"
        class="muted total"
      >
        <b
          class="num"
          data-robotframework-id="nodes-total"
          :data-value="ids.length"
        >{{ countedParts(ids.length, TEXTS)[0] }}</b> {{ countedParts(ids.length, TEXTS)[1] }}
      </p>
      <ol
        ref="list"
        data-robotframework-id="nodes-list"
      >
        <li
          v-for="r in rows"
          :key="r.id"
        >
          <div class="hit card">
            <a
              class="hit-text"
              :class="{ opened: opened.is(r.id) }"
              :href="'#/node/' + r.id"
              data-robotframework-id="nodes-item"
              @mouseenter="enterRef(placeOf(r), $event.currentTarget as Element)"
              @mouseleave="leaveRef"
              @focus="enterRef(placeOf(r), $event.currentTarget as Element, true)"
              @blur="leaveRef"
              @click.prevent="openText(r.id)"
            >
              <span class="meta">
                <span
                  v-if="!oneBook"
                  class="chip"
                >{{ r.book }}</span>
                <span
                  v-if="r.number"
                  class="muted num"
                >حديث {{ ar(r.number) }}</span>
                <SoundnessLine
                  v-if="!r.past && !oneBook"
                  :hadith="r.id"
                  place="book"
                />
              </span>
              <span
                v-if="r.head"
                class="head"
                data-digits="book"
              >{{ r.head }}</span>
              <span
                class="snippet"
                data-digits="book"
              ><template
                v-for="(p, i) in r.parts"
                :key="i"
              ><mark v-if="p.hit">{{ p.text }}</mark><template v-else>{{ p.text }}</template></template></span>
            </a>
            <SoundnessLine
              v-if="!r.past"
              class="soundness"
              :hadith="r.id"
              place="hit"
              @sayings="openSayings"
            />
          </div>
        </li>
      </ol>
      <p
        v-if="failed"
        class="muted"
      >
        تعذّرت قراءة هذه النصوص.
      </p>
      <ListPager
        :page="page"
        :total="ids.length"
        :size="PAGE"
        :busy="busy"
        :top="list"
        label="صفحات النصوص"
        data-robotframework-id="nodes-pager"
        @update:page="(p: number) => turn(p)"
      />
    </template>
  </div>
</template>

<style scoped>
.nodes ol {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.55rem;
}
.total {
  margin: 0 0 0.5rem;
}
.hit:hover {
  border-color: var(--accent);
}
.hit-text {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  padding: 0.7rem 1rem;
  border-radius: var(--radius);
  color: var(--text);
}
.hit-text:hover {
  text-decoration: none;
}
.hit:has(> .opened) {
  outline: 2px solid var(--opened);
  outline-offset: -2px;
}
.hit-text.opened:not(:focus-visible) {
  outline-color: transparent;
}
.soundness {
  padding: 0 1rem 0.5rem;
  margin-top: -0.35rem;
}
.meta {
  display: flex;
  flex-wrap: wrap;
  gap: 0.2rem 0.7rem;
  align-items: center;
  font-size: 0.9rem;
}
.head {
  font-family: var(--text-font);
  font-weight: 700;
  font-size: 1.15rem;
}
.snippet {
  font-family: var(--text-font);
  font-size: 1.15rem;
  line-height: 1.9;
  color: var(--text-2);
}
mark {
  background: var(--mark);
  color: inherit;
  border-radius: 4px;
}
</style>
