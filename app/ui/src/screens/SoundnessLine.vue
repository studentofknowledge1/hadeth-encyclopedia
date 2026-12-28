<script setup lang="ts">
// One quiet line under a hadith: what our books say of its soundness, and what that rests on (../soundness.ts). It is
// in صحيح البخاري or صحيح مسلم; its origin is there; a scholar's ruling, his words whole in «» with their source; a
// ruling on another route of it, said as such. Never a verdict of ours: no colour, no mark, and the scholars who
// differ stand together. The rest of what is said is a click away («الحكم على الحديث», the event `sayings`), and the
// line says when there is criticism in it that it does not show.
//
// Three places: under the text in the reader; under a hit of the search (`place="hit"`: nothing when nothing is said, as
// a denial repeated down a page reads as doubt); and beside a hit's book (`place="book"`), two words when the book is
// one of the two, where the line would only repeat its name.
import { computed, ref, watch } from "vue";
import { latest } from "../latest";
import { ar } from "../prefs";
import { placeText } from "../refCard";
import { criticismIn, moreSayings, onlySayings, soundnessOf, type Soundness } from "../soundness";
import type { Schemas } from "../api";
import NarratorName from "./NarratorName.vue";
import ReferenceLink from "./ReferenceLink.vue";
import TermText from "./TermText.vue";

const props = withDefaults(defineProps<{
  hadith: number;
  /** The title of the book it is in (the reader's line names it when it is one of the two). */
  book?: string;
  place?: "text" | "hit" | "book";
}>(), { book: "", place: "text" });
const emit = defineEmits<{
  /** All that is said of a hadith: of this one, or of another route of it. */
  sayings: [hadith: number];
}>();

const said = ref<Soundness | null>(null);
/** The rulings on other routes, all shown. */
const all = ref(false);

const asks = latest();
watch(
  () => props.hadith,
  async (id) => {
    const ticket = asks();
    said.value = null;
    all.value = false;
    const s = await soundnessOf(id);
    if (ticket()) said.value = s;
  },
  { immediate: true },
);

type Ruling = Schemas["Ruling"];
const rulings = computed<Ruling[]>(() => (said.value === null ? [] : [...said.value.rulings, ...(all.value ? said.value.more : [])]));
const none = computed(() => {
  const s = said.value;
  return s !== null && !s.in_sahih && s.origins.length === 0 && s.rulings.length === 0 && s.others === 0;
});
const shown = computed(() => {
  const s = said.value;
  if (s === null) return false;
  if (props.place === "book") return s.in_sahih;
  return props.place === "text" || (!s.in_sahih && !none.value);
});

/** The sayings not shown: how many, and whether there is criticism among them. */
const rest = computed(() => {
  const s = said.value;
  if (s === null) return "";
  const count = s.rulings.length > 0 ? `و${moreSayings(s.others)}` : onlySayings(s.others, s.others_by);
  return s.objection === null ? count : `${count}، ${criticismIn(s.others, s.origins.length > 0, s.others_all_object)}`;
});
/** The other route on which there is criticism, when the ruling shown is on another route too. */
const criticised = computed(() => (said.value?.others === 0 ? said.value.objection : null));

const LONG_TITLE = 28;

/** The dot between the line's parts: before each but the first. */
const dot = (first: boolean): string => (first ? "" : " · ");

/** «صحيح مسلم ٢١٣٢»: a hadith by its book and its number. */
function hadithIn(p: Schemas["SayRef"]): string {
  return [p.book_title ?? "", p.hadith_number ? ar(p.hadith_number.trim()) : ""].filter(Boolean).join(" ");
}
/** A source as the line cites it: the long titles by their first words («الاستذكار الجامع… ٨/٢٧١»; the card has them whole). */
function sourceIn(p: Schemas["SayRef"]): string {
  const title = (p.book_title ?? "").trim();
  const cut = title.length > LONG_TITLE ? title.slice(0, title.lastIndexOf(" ", LONG_TITLE)) + "…" : title;
  return placeText({ book: cut, part: p.part, page: p.page, number: p.hadith_number?.trim() ?? null });
}
/** What an origin is called: the first as «أصله», one of a text of the two itself as «وهو». */
function originWords(i: number): string {
  const s = said.value;
  const whole = s?.origins[i]?.whole === true;
  if (s?.in_sahih) return whole ? "وهو في" : "وهو بلفظ قريب في";
  if (i > 0) return s?.origins[i - 1]?.whole === whole ? "و" : whole ? "وبلفظه في" : "وبلفظ قريب في";
  return whole ? "أصله في" : "أصله بلفظ قريب في";
}
/** A ruling's source is given unless he says it right after this very text, or after the route named before it. */
const hasSource = (r: Ruling): boolean => r.source.node_id !== (r.route?.node_id ?? props.hadith);
</script>

<template>
  <span
    v-if="shown && place === 'book'"
    class="muted"
    data-robotframework-id="soundness-book"
  >أحد الصحيحين</span>
  <p
    v-else-if="shown && said"
    class="sound"
    :data-robotframework-id="`soundness-${place}`"
  >
    <template v-if="said.in_sahih">
      في {{ book }}، أحد الصحيحين
    </template>
    <template v-if="said.origins.length > 0">
      {{ dot(!said.in_sahih) }}<span data-robotframework-id="soundness-origin"><template
        v-for="(o, i) in said.origins"
        :key="o.place.node_id"
      >{{ i > 0 ? " " : "" }}{{ originWords(i) }}{{ originWords(i) === "و" ? "" : " " }}<ReferenceLink
        :node="o.place.node_id"
        :book="o.place.book_title"
        :part="o.place.part"
        :page="o.place.page"
        :number="o.place.hadith_number"
        data-robotframework-id="soundness-origin-ref"
      >{{ hadithIn(o.place) }}</ReferenceLink></template></span>
    </template>
    <template
      v-for="(r, i) in rulings"
      :key="`r${i}`"
    >
      {{ dot(i === 0 && !said.in_sahih && said.origins.length === 0) }}<span data-robotframework-id="soundness-ruling"><template v-if="r.route">على رواية أخرى، في <ReferenceLink
        :node="r.route.node_id"
        :book="r.route.book_title"
        :part="r.route.part"
        :page="r.route.page"
        :number="r.route.hadith_number"
        data-robotframework-id="soundness-route-ref"
      >{{ hadithIn(r.route) }}</ReferenceLink>، </template><NarratorName
        :id="r.scholar_id"
        :name="r.scholar_name"
        speaker
        class="scholar"
        data-robotframework-id="soundness-scholar"
      />: <q data-digits="book"><TermText :text="r.text" /></q><template v-if="hasSource(r)">{{ " (" }}<ReferenceLink
        class="source"
        :node="r.source.node_id"
        :links="r.source.link_ids"
        :book="r.source.book_title"
        :part="r.source.part"
        :page="r.source.page"
        :number="r.source.hadith_number"
        data-robotframework-id="soundness-source"
      >{{ sourceIn(r.source) }}</ReferenceLink>)</template></span>
    </template>
    <template v-if="said.more.length > 0 && !all">
      {{ dot(false) }}<button
        type="button"
        class="link"
        data-robotframework-id="soundness-more"
        @click="all = true"
      >
        و{{ moreSayings(said.more.length) }} على رواياته
      </button>
    </template>
    <template v-if="said.others > 0">
      {{ dot(!said.in_sahih && said.origins.length === 0 && said.rulings.length === 0) }}<button
        type="button"
        class="link"
        title="كل ما قيل فيه: الحكم على الحديث"
        data-robotframework-id="soundness-sayings"
        @click="emit('sayings', hadith)"
      >
        {{ rest }}
      </button>
    </template>
    <template v-if="criticised">
      {{ dot(false) }}<button
        type="button"
        class="link"
        title="كل ما قيل في تلك الرواية: الحكم على الحديث"
        data-robotframework-id="soundness-criticised"
        @click="emit('sayings', criticised.node_id)"
      >
        ونقد على رواية {{ hadithIn(criticised) }}
      </button>
    </template>
    <span
      v-if="none"
      data-robotframework-id="soundness-none"
    >لا حكم عليه في كتبنا</span>
  </p>
</template>

<style scoped>
.sound {
  margin: 0;
  color: var(--muted);
  font-size: 0.9rem;
  line-height: 1.9;
}
.sound :deep(a.reflink),
.sound :deep(a.scholar) {
  color: var(--text-2);
  text-decoration: underline;
  text-decoration-color: var(--border);
  text-underline-offset: 0.25em;
}
.sound :deep(a.scholar:hover),
.sound :deep(a.scholar:focus-visible),
.sound :deep(a.reflink:hover),
.sound :deep(a.reflink:focus-visible) {
  color: var(--accent);
}
.sound :deep(a.reflink.source) {
  color: var(--muted);
  text-decoration: none;
}
q {
  color: var(--text-2);
  quotes: "«" "»";
}
.link {
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
  cursor: pointer;
  text-decoration: underline;
  text-decoration-color: var(--border);
  text-underline-offset: 0.25em;
}
.link:hover,
.link:focus-visible {
  color: var(--accent);
}
</style>
