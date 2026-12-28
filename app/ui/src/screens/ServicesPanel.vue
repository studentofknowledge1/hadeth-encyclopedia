<script setup lang="ts">
import { computed, nextTick, ref, shallowRef, watch } from "vue";
import { otherWording, wordedOtherwise, type Cited } from "../copy";
import { pieces } from "../markup";
import { get, orNull, type Schemas } from "../api";
import { latest } from "../latest";
import { noteText } from "../matnDiff";
import { narratorNames } from "../names";
import { open } from "../router";
import { tabState } from "../tabs";
import { takhreejOf } from "../takhreej";
import { ar } from "../prefs";
import { subjectWay } from "../subjects";
import { guarded } from "../store";
import type { CriticRun } from "../sayings";
import { AYAH, explanation, GHARIB, indexKinds, PASSAGE_ROLES, PLACE, peopleTags, READING, readings, type Read } from "../vocabulary";
import CommentaryLine from "./CommentaryLine.vue";
import CompoundMatn from "./CompoundMatn.vue";
import NarratorName from "./NarratorName.vue";
import PieceText from "./PieceText.vue";
import CopyMenu from "./CopyMenu.vue";
import CriticSayings from "./CriticSayings.vue";
import ReferenceLink from "./ReferenceLink.vue";
import TakhreejBooks from "./TakhreejBooks.vue";
import PillBar from "./PillBar.vue";
import ListPager from "./ListPager.vue";
import { PAGE_SIZE } from "../pager";
import { closeRefCard, enterRef, leaveRef, placeText, type Place } from "../refCard";

type ServiceKind = Schemas["HadithService"];
type TextNode = Schemas["ServiceText"];

const props = withDefaults(defineProps<{
  hadith: number;
  content: string | null;
  /** the hadith as it is copied, and its opening words («انسخ» over its takhreej) */
  cited?: Cited | null;
  opening?: string | null;
}>(), { cited: null, opening: null });

/** The service types of `hadith_service` that hold service-book texts, by the kind of service. */
const TYPES: Record<string, string> = {
  medicine: "3",
  asbab: "7",
  proverbs: "4",
  mudraj: "2",
  mutawatir: "5",
  biography: "17",
  fiqh: "1",
  mukhtalaf: "11,12,13,14",
};
/** Long lists (the shawahed, the compared texts, the links) are read a page at a time (pager.ts): the cards of a
 *  list of hadith are read for the page shown. */
const PAGE = PAGE_SIZE;

interface Link {
  id: number;
  label: string;
  to?: string;
  book?: string;
  number?: string;
  part?: number | null;
  page?: number | null;
  /** «التخريج» and «مقارنة متون»: the book and the chapter it is in («كتاب الإيمان، باب ما جاء أن الأعمال بالنية»). */
  chapter?: string;
  /** «الربط الموضوعي»: the topic after those over it, from the tree's root. */
  way?: { id: number; title: string }[];
}
interface Section {
  title: string;
  texts: TextNode[];
  links: Link[];
  /** All the hadith of a list whose cards come a page at a time (`links` holds those of the page shown). */
  ids?: number[];
  /** The cards in the order of `ids` (the compared texts, the closest first; the witnesses, a hadith under each man it
   *  is from), not by book. */
  inOrder?: boolean;
  /** «الشواهد»: the man each hadith of `ids` is from, beside it. */
  men?: { id: number; name: string }[];
  /** «الشرح»: the texts of `ids` are commentaries, under the title of their book, each opened in its place. */
  commentaries?: boolean;
  /** «التخريج» and «مقارنة متون»: each hadith of `ids` with the chapter it is in, and its part and page. */
  chapters?: boolean;
  /** «التخريج»: how many of `ids`, the first of them, have the hadith's words; the others are worded otherwise. */
  sameWords?: number;
  /** «متن مجمع»: the merged texts, each with its additions' sources in its markup (compound.ts). */
  compounds?: string[];
  /** The chains of narrators of the hadith, from the one who wrote it down to the Companion. */
  chains?: { id: number; chain: { id: number; name: string }[] }[];
  /** The judgments on the hadith by scholar, drawn as «أقوال العلماء» of the narrator screen are. */
  judgments?: CriticRun[];
  /** Where the takhreej and ilal books speak of the hadith («التخريج», after its hadith in the other books). */
  books?: Schemas["SayRef"][];
  /** «مقارنة متون»: how each compared hadith's text stands to this one's («بمعناه مطولا.»), each note of its pairs once. */
  notes?: Map<number, string[]>;
}

const kinds = ref<ServiceKind[]>([]);
const active = ref("");
/** The service the reader picked last in this tab: shown again when the tab is, and on the next hadith that has it. */
const picked = tabState("services.kind", "", true);
/** The commentaries open under their lines, and the page of the list, as the step of the tab was left. */
const openTexts = tabState<number[]>("services.open", []);
const linksPage = tabState("services.page", 1);
function openText(id: number, asked: boolean): void {
  openTexts.value = [...openTexts.value.filter((x) => x !== id), ...(asked ? [id] : [])];
}
/** The section shown: replaced whole, but for the next page of its links. */
const section = shallowRef<Section | null>(null);
const busy = ref(false);
const pills = computed(() => kinds.value.map((k) => ({ value: k.code, label: k.name, id: "services-" + k.code })));

/** The cards of some hadith: by book, as the route gives them, or `inOrder`, in the order of `ids`; with their chapters
 *  (`chapters`) when the list shows them. */
async function cards(ids: number[], { inOrder = false, chapters = false }: Pick<Section, "inOrder" | "chapters"> = {}): Promise<Link[]> {
  if (ids.length === 0) return [];
  const asked = { ids: [...new Set(ids)].join(",") };
  const [nodes, over] = await Promise.all([get("/v1/nodes/cards", asked), chapters ? get("/v1/nodes/chapters", asked) : []]);
  const chapterOf = new Map(over.map((c) => [c.id, [c.section, c.chapter].filter(Boolean).join("، ")]));
  const links = nodes.map((n) => ({
    id: n.id, label: (n.tarf ?? "").trim(), book: n.book_title ?? "", number: n.number?.trim() ?? "", part: n.part, page: n.page, chapter: chapterOf.get(n.id) ?? "",
  }));
  if (!inOrder) return links;
  const of = new Map(links.map((l) => [l.id, l]));
  return ids.flatMap((id) => of.get(id) ?? []);
}

/** A list of hadith: its first page of cards, the others read when their page is turned to. */
async function hadithList(title: string, ids: number[], how: Pick<Section, "inOrder" | "chapters">): Promise<Section> {
  const all = [...new Set(ids)];
  return { title, texts: [], links: await cards(all.slice(0, PAGE), how), ids: all, ...how };
}

/** The links of the text under some tags (`<غريب ربط="12">`), each once, with the words it links. */
function linksUnder(tags: string[]): { tag: string; id: number; text: string }[] {
  const found = new Map<string, { tag: string; id: number; text: string }>();
  let last = "";
  for (const p of pieces(props.content)) {
    if (p.link === undefined || p.tag === undefined || !tags.includes(p.tag)) {
      last = "";
      continue;
    }
    const key = `${p.tag} ${p.link}`;
    const seen = found.get(key);
    if (seen === undefined) found.set(key, { tag: p.tag, id: p.link, text: p.text });
    else if (last === key) seen.text += p.text;
    last = key;
  }
  return [...found.values()];
}

/** The texts the reads find, side by side, in their order. */
async function textsFor(reads: Read[]): Promise<TextNode[]> {
  return (await Promise.all(reads.map((read) => read()))).flat();
}

const chains = (): Promise<Schemas["Chain"][]> => get("/v1/hadith/{id}/isnads", { id: props.hadith });
const nameOf = (names: Map<number, string>, id: number): string => names.get(id) || "#" + ar(id);

/** Which services first: the verdict and the chain are what a student looks for. */
const ORDER = ["grade", "isnad", "sharh", "takhreej", "shawahed", "matn_comparison", "mukhtalaf", "fiqh", "asbab"];
function ranked(list: ServiceKind[]): ServiceKind[] {
  const at = (k: ServiceKind): number => {
    const i = ORDER.indexOf(k.code);
    return i < 0 ? ORDER.length : i;
  };
  return [...list].sort((a, b) => at(a) - at(b));
}

async function load(kind: ServiceKind): Promise<Section> {
  const h = props.hadith;
  const title = kind.name;
  if (kind.code in TYPES) return { title, texts: await get("/v1/hadith/{id}/service-texts", { id: h, types: TYPES[kind.code] ?? "" }), links: [] };
  switch (kind.code) {
    case "takhreej": {
      // the hadith in the other books, then what the takhreej and ilal books say of it
      const [all, books] = await Promise.all([
        takhreejOf(h),
        get("/v1/hadith/{id}/takhreej-books", { id: h }),
      ]);
      // those worded otherwise after the others, under a heading
      const others = all.filter((n) => n.id !== h).sort((a, b) => a.id - b.id);
      const same = others.filter((n) => !wordedOtherwise(n));
      const ids = [...same, ...others.filter(wordedOtherwise)].map((n) => n.id);
      return { ...(await hadithList(title, ids, { inOrder: true, chapters: true })), sameWords: same.length, books };
    }
    case "sharh": {
      // the hadith's own commentaries and those of its takhreej, by book, in the order given: lines to look
      // through, each opening its text; an only one is open already
      const ids = await get("/v1/hadith/{id}/commentaries", { id: h });
      if (ids.length > 1) return { title, texts: [], links: await cards(ids.slice(0, PAGE), { inOrder: true }), ids, inOrder: true, commentaries: true };
      const only = ids.length === 0 ? [] : await get("/v1/nodes/texts", { ids: ids.join(",") });
      return { title, texts: only.map((t) => ({ ...t, links: [], roles: [] })), links: [] };
    }
    case "shawahed": {
      // each man the witnesses are from with his hadiths, in the order given; one of two men is under each
      const from = await get("/v1/hadith/{id}/witnesses", { id: h });
      const names = await narratorNames(from.map((w) => w.narrator_id));
      const men = from.flatMap((w) => w.hadith_ids.map(() => ({ id: w.narrator_id, name: nameOf(names, w.narrator_id) })));
      const ids = from.flatMap((w) => w.hadith_ids);
      return { title, texts: [], links: await cards(ids.slice(0, PAGE), { inOrder: true }), ids, inOrder: true, men };
    }
    case "matn_comparison": {
      // each compared hadith once, with the note of each of its pairs (a hadith compared twice can have two:
      // «بمعناه مختصرا.» and «بنحوه.»); a blank note says nothing
      const notes = new Map<number, string[]>();
      const rank = new Map<number, number>();
      for (const r of await get("/v1/matn-comparisons/{master}", { master: h })) {
        if (r.slave === null) continue;
        const list = notes.get(r.slave) ?? [];
        const note = noteText(r.note);
        if (note !== "" && !list.includes(note)) list.push(note);
        notes.set(r.slave, list);
        if (!rank.has(r.slave)) rank.set(r.slave, r.sort ?? Number.MAX_SAFE_INTEGER);
      }
      // the closest texts first: by its first pair's `sort` («بمثله.» 18,
      // «بنحوه.» 30 … «بمعناه مطولا.» 50); the same rank by id, so each page holds the same hadith whenever it is read
      const ids = [...notes.keys()].sort((a, b) => (rank.get(a) ?? 0) - (rank.get(b) ?? 0) || a - b);
      return { ...(await hadithList(title, ids, { inOrder: true, chapters: true })), notes };
    }
    case "compound_matn": {
      const ids = await get("/v1/hadith/{id}/compound-matns", { id: h });
      const matns = await Promise.all(ids.map((id) => orNull(get("/v1/compound-matns/{id}", { id }))));
      return { title, texts: [], links: [], compounds: matns.flatMap((m) => (m?.text ? [m.text] : [])) };
    }
    case "grade": {
      // each scholar with his judgments, each with where it is said (the book, part and
      // page, opening it at the passage)
      const groups = await get("/v1/hadith/{id}/judgments/by-scholar", { id: h });
      const judgments = groups.map((g, i): CriticRun => ({
        key: `${g.scholar_id ?? "-"}-${i}`,
        group: { critic_ids: [], names: g.scholar_name ? [g.scholar_name] : [], narrator_ids: [g.scholar_id], inferred: null, sayings: [] },
        sayings: g.judgments.map((j) => ({ say_ids: j.judgment_ids, text: j.text, sort: null, refs: j.refs })),
      }));
      return { title, texts: [], links: [], judgments };
    }
    case "isnad": {
      const list = await chains();
      const names = await narratorNames(list.flatMap((c) => c.narrators));
      const out = list.map((c) => ({ id: c.id, chain: [...c.narrators].reverse().map((id) => ({ id, name: nameOf(names, id) })) }));
      return { title, texts: [], links: [], chains: out };
    }
    case "subjects": {
      const linked = await get("/v1/nodes/{id}/subjects", { id: h });
      const ways = await Promise.all(linked.map((x) => subjectWay(x.id)));
      return {
        title,
        texts: [],
        links: linked.map((x, i) => ({ id: x.id, label: x.title, way: ways[i]?.length ? ways[i] : [x] })),
      };
    }
    case "gharib":
    case "countries":
    case "tafsir": {
      const tag = kind.code === "gharib" ? GHARIB : kind.code === "countries" ? PLACE : AYAH;
      return { title, texts: await textsFor(linksUnder([tag]).flatMap((l): Read[] => {
        const read = explanation(l.tag, l.id);
        return read === undefined ? [] : [read];
      })), links: [] };
    }
    case "qiraat":
      return { title, texts: await textsFor(linksUnder([READING, AYAH]).map((l) => readings(l.id))), links: [] };
    case "proper_names": {
      // the names of people are items of the index of notable people (index_item), not narrators: each opens there
      const all = await indexKinds();
      const kindOf = new Map(all.map((k) => [k.tag, k.id]));
      const links = linksUnder(peopleTags(all)).map((l) => ({
        id: l.id,
        label: l.text.trim(),
        to: `/reference/indexes/${kindOf.get(l.tag) ?? ""}/${l.id}`,
      }));
      return { title, texts: [], links };
    }
    default:
      return { title, texts: [], links: [] };
  }
}

/** The roles of the hadith in a text («الربط بالمخالف»: الأصل، المخالف، الناسخ، المنسوخ), each once, as its passages
 *  have them in the text's markup. */
function rolesOf(t: TextNode): { tag: string; label: string; main: boolean }[] {
  const tags = [...new Set(t.roles.map((r) => r.role))];
  return tags.flatMap((tag) => {
    const role = PASSAGE_ROLES[tag];
    return role === undefined ? [] : [{ tag, ...role }];
  });
}

const panel = ref<HTMLElement | null>(null);
/** What is shown belongs to the hadith and the service chosen last. */
const shows = latest();

async function choose(kind: ServiceKind, page = 1): Promise<void> {
  const ticket = shows();
  active.value = kind.code;
  busy.value = true;
  const loaded = await guarded(() => load(kind));
  if (!ticket()) return;
  section.value = loaded ?? null;
  if (page > 1 && page <= Math.ceil(linkTotal.value / PAGE)) await turnLinks(page);
  else linksPage.value = 1;
  busy.value = false;
}

/** The cards of another page of the section's links are being read. */
const paging = ref(false);
const linkTotal = computed(() => section.value?.ids?.length ?? section.value?.links.length ?? 0);
/** The links of the page shown: a list of hadith holds them already, other links are all there. */
/** A hadith of a list (the takhreej, the shawahed, the compared texts…) read whole in the large card, as a search's
 * hit is (refCard.ts); an index item (`to`) has none. */
const placeOf = (l: Link): Place | null =>
  l.to === undefined ? { node: l.id, links: [], book: l.book || null, ...placed(l), number: l.number || null, large: true } : null;
/** «الشواهد», «التخريج» and «مقارنة متون» give the part and page with the number; the other lists
 *  the number alone. */
const withPlace = computed(() => section.value?.men !== undefined || section.value?.chapters === true);
const placed = (l: Link): Pick<Place, "part" | "page"> => (withPlace.value ? { part: l.part ?? null, page: l.page ?? null } : { part: null, page: null });
/** The book of a page's commentaries, over the first of its own on the page. */
function bookOver(i: number): string | undefined {
  const links = shownLinks.value;
  return section.value?.commentaries && links[i]?.book !== links[i - 1]?.book ? links[i]?.book : undefined;
}
/** The heading of the takhreej's places worded otherwise, over the first of them on the page. */
function wordingOver(i: number): string | undefined {
  const s = section.value;
  if (s?.sameWords === undefined || s.ids === undefined) return undefined;
  const at = (linksPage.value - 1) * PAGE + i;
  return at === s.sameWords || (i === 0 && at > s.sameWords) ? otherWording(s.ids.length - s.sameWords) : undefined;
}
/** The man a page's hadith is from, over the first of his on the page. */
function manOver(i: number): { id: number; name: string } | undefined {
  const men = section.value?.men;
  const at = (linksPage.value - 1) * PAGE + i;
  return i === 0 || men?.[at]?.id !== men?.[at - 1]?.id ? men?.[at] : undefined;
}
function hover(l: Link, e: Event, now = false): void {
  const p = placeOf(l);
  if (p !== null) enterRef(p, e.currentTarget as Element, now);
}
function openLink(l: Link): void {
  closeRefCard();
  open(l.to ?? `/node/${l.id}`);
}

const shownLinks = computed(() => {
  const s = section.value;
  if (s === null) return [];
  return s.ids !== undefined ? s.links : s.links.slice((linksPage.value - 1) * PAGE, linksPage.value * PAGE);
});
async function turnLinks(page: number): Promise<void> {
  const s = section.value;
  if (s === null || paging.value) return;
  if (s.ids === undefined) {
    linksPage.value = page;
    return;
  }
  const ticket = shows.peek();
  paging.value = true;
  linksPage.value = page;
  const next = await guarded(() => cards((s.ids ?? []).slice((page - 1) * PAGE, page * PAGE), s));
  paging.value = false;
  if (!ticket() || next === undefined) return;
  section.value = { ...s, links: next };
}

async function pick(code: string): Promise<void> {
  const k = kinds.value.find((x) => x.code === code);
  if (k === undefined) return;
  picked.value = code;
  // the panel keeps its height until the service is read: a page cut short would move the pill just clicked
  const el = panel.value;
  if (el !== null) el.style.minHeight = `${el.offsetHeight}px`;
  await choose(k);
  await nextTick();
  if (el !== null && !busy.value) el.style.minHeight = "";
}
/** Shows a service asked from outside the panel (the line of soundness asks «الحكم على الحديث»), once the hadith's
 * services are read; resolves when it is drawn. */
async function show(code: string): Promise<void> {
  await reading;
  await pick(code);
  await nextTick();
}
/** Resolves once the service shown is drawn, as the step of the tab was left. */
const drawn = async (): Promise<void> => {
  await reading;
  await firstRead;
  await nextTick();
};
defineExpose({ show, drawn });
/** The reading of the hadith's services under way, or done; and that of the service shown first. */
let reading: Promise<void> = Promise.resolve();
let firstRead: Promise<void> = Promise.resolve();

async function readKinds(h: number): Promise<void> {
  const ticket = shows();
  section.value = null;
  active.value = "";
  busy.value = true;
  const found = await guarded(() => get("/v1/hadith/{id}/services", { id: h }));
  if (!ticket()) return;
  kinds.value = ranked(found ?? []);
  busy.value = false;
  const first = kinds.value.find((k) => k.code === picked.value) ?? kinds.value[0];
  if (first !== undefined) firstRead = choose(first, linksPage.value);
}
watch(() => props.hadith, (h) => void (reading = readKinds(h)), { immediate: true });
</script>

<template>
  <section
    ref="panel"
    class="services card"
    data-robotframework-id="services-panel"
  >
    <h3>الخدمات</h3>
    <p
      v-if="kinds.length === 0 && !busy"
      class="muted none"
    >
      لا خدمات لهذا الحديث.
    </p>
    <PillBar
      v-else-if="kinds.length"
      :model-value="active"
      :items="pills"
      data-robotframework-id="services-kinds"
      @update:model-value="pick"
    />
    <p
      v-if="busy"
      class="muted"
      data-robotframework-id="services-loading"
    >
      <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
    </p>
    <div
      v-if="section && !busy"
      class="body"
      data-robotframework-id="services-content"
    >
      <p
        v-if="section.texts.length === 0 && section.links.length === 0 && !section.chains?.length && !section.judgments?.length && !section.books?.length && !section.compounds?.length"
        class="muted"
        data-robotframework-id="services-empty"
      >
        لا توجد نتائج لهذه الخدمة.
      </p>
      <div
        v-if="section.books"
        class="tools"
      >
        <button
          type="button"
          class="btn btn-outlined btn-small tree-link"
          data-robotframework-id="services-takhreej-tree"
          @click="open(`/takhreej/${hadith}`)"
        >
          <i class="pi pi-sitemap" />
          شجرة المتون: قارن ألفاظ الروايات
        </button>
        <CopyMenu
          :cited="cited"
          :hadith="hadith"
          :opening="opening"
          first="takhreej"
          ids="services-copy"
        />
      </div>
      <button
        v-if="section.chains?.length"
        type="button"
        class="btn btn-outlined btn-small tree-link"
        data-robotframework-id="services-chain-tree"
        @click="open(`/chains/${hadith}`)"
      >
        <i class="pi pi-share-alt" />
        شجرة الأسانيد: طرق الحديث في جميع كتب الموسوعة
      </button>
      <ol
        v-if="section.chains?.length"
        class="chains"
      >
        <li
          v-for="c in section.chains"
          :key="c.id"
          data-robotframework-id="services-item"
        >
          <template
            v-for="(n, i) in c.chain"
            :key="i"
          >
            <i
              v-if="i > 0"
              class="pi pi-arrow-left sep"
            />
            <NarratorName
              :id="n.id"
              :name="n.name"
              class="who"
              data-robotframework-id="services-chain-narrator"
            />
          </template>
        </li>
      </ol>
      <CriticSayings
        v-if="section.judgments?.length"
        :runs="section.judgments"
        rf="judgment"
      />
      <article
        v-for="(c, i) in section.compounds"
        :key="i"
        class="note"
        data-robotframework-id="services-text"
      >
        <CompoundMatn :content="c" />
      </article>
      <article
        v-for="(t, i) in section.texts"
        :key="`${t.id}-${i}`"
        class="note"
        data-robotframework-id="services-text"
      >
        <ReferenceLink
          v-if="t.book_id > 0"
          class="text-ref"
          :node="t.id"
          :links="t.links"
          :book="t.book_title"
          :part="t.part"
          :page="t.page"
          data-robotframework-id="services-text-ref"
        />
        <span
          v-for="r in rolesOf(t)"
          :key="r.tag"
          :class="['role', r.main ? 'main' : 'other']"
          :data-role="r.tag"
          :title="`هذا الحديث في هذا النص: ${r.label}`"
          data-robotframework-id="services-text-role"
        >{{ r.label }}</span>
        <PieceText
          :content="t.content"
          :passages="t.links"
        />
      </article>
      <p
        v-if="section.notes && [...section.notes.values()].some((n) => n.length > 0)"
        class="muted cmp-intro"
        data-robotframework-id="services-comparison-intro"
      >
        وصف كل متن بالنسبة إلى متن هذا الحديث (التطابق والاختلاف):
      </p>
      <ul
        v-if="section.links.length"
        class="links"
      >
        <li
          v-for="(l, i) in shownLinks"
          :key="section.commentaries ? l.id : i"
        >
          <h4
            v-if="bookOver(i)"
            class="over"
            data-robotframework-id="services-commentary-book"
          >
            {{ bookOver(i) }}
          </h4>
          <h4
            v-if="manOver(i)"
            class="over"
            data-robotframework-id="services-witness-from"
          >
            <NarratorName
              :id="manOver(i)?.id"
              :name="manOver(i)?.name ?? ''"
              data-robotframework-id="services-witness-narrator"
            />
          </h4>
          <h4
            v-if="wordingOver(i)"
            class="over"
            data-robotframework-id="services-takhreej-otherwise"
          >
            {{ wordingOver(i) }}
          </h4>
          <CommentaryLine
            v-if="section.commentaries"
            :node="l.id"
            :book="l.book ?? ''"
            :part="l.part ?? null"
            :page="l.page ?? null"
            :opening="l.label"
            :open="openTexts.includes(l.id)"
            @update:open="(asked: boolean) => openText(l.id, asked)"
          />
          <span
            v-else-if="l.way"
            class="way"
            data-robotframework-id="services-item"
          ><template
            v-for="(t, j) in l.way"
            :key="t.id"
          ><span
            v-if="j > 0"
            class="sep"
          > › </span><a
            :href="`#/subjects/${t.id}`"
            title="افتح هذا الموضوع في شجرة المواضيع"
            :data-id="t.id"
            data-robotframework-id="services-topic"
            @click.prevent="open(`/subjects/${t.id}`)"
          >{{ t.title }}</a></template></span>
          <a
            v-else
            :href="'#' + (l.to ?? `/node/${l.id}`)"
            class="ref"
            data-robotframework-id="services-link"
            @mouseenter="hover(l, $event)"
            @mouseleave="leaveRef"
            @focus="hover(l, $event, true)"
            @blur="leaveRef"
            @click.prevent="openLink(l)"
          >
            <span
              v-if="l.book"
              class="chip"
            >{{ l.book }}</span>
            <span
              v-if="withPlace"
              class="muted num place"
              :data-robotframework-id="section.men ? 'services-witness-place' : 'services-place'"
            >{{ placeText({ book: null, ...placed(l), number: l.number || null }) }}</span>
            <span
              v-else-if="l.number"
              class="muted num"
            >{{ ar(l.number) }}</span>
            <span
              class="t"
              data-digits="book"
            >{{ l.label }}</span>
            <span
              v-if="l.chapter"
              class="muted chapter"
              data-digits="book"
              data-robotframework-id="services-chapter"
            >{{ l.chapter }}</span>
            <span
              v-if="section.notes && l.id === hadith"
              class="chip self"
              data-robotframework-id="services-comparison-self"
            >هذا الحديث</span>
            <span
              v-if="section.notes?.get(l.id)?.length"
              class="cmp-notes"
            >
              <span
                v-for="n in section.notes.get(l.id)"
                :key="n"
                class="cmp-note"
                data-robotframework-id="services-comparison-note"
              >{{ n }}</span>
            </span>
          </a>
        </li>
      </ul>
      <ListPager
        :page="linksPage"
        :total="linkTotal"
        :busy="paging"
        :label="`صفحات ${section.title}`"
        data-robotframework-id="services-pager"
        @update:page="turnLinks"
      />
      <template v-if="section.books?.length">
        <h4
          class="sub"
          data-robotframework-id="services-takhreej-books"
        >
          في كتب التخريج والعلل
        </h4>
        <TakhreejBooks :refs="section.books" />
      </template>
    </div>
  </section>
</template>

<style scoped>
.services {
  padding: 1rem 1.25rem 1.25rem;
}
.services h3 {
  font-size: 1.05rem;
  margin-bottom: 0.5rem;
}
.body {
  position: relative;
  padding-top: 0.75rem;
  min-height: 4rem;
}
.note {
  padding: 0.75rem 0;
  border-bottom: 1px solid var(--border);
}
/* a commentary is read line after line: a line as wide as a large window loses the reader on his way to the next */
.note :deep(.text) {
  max-width: 70rem;
}
/* a text's book, part and page (ReferenceLink.vue): the passage in its card on hover, the book there on a click */
.text-ref {
  font-size: 0.88rem;
}
/* the hadith's role in the text, after its reference: in the accent for the hadith discussed and the abrogating, in
   the warning colour for the other side, as the labels in the text (PieceText.vue) */
.role {
  display: inline-block;
  font-size: 0.8rem;
  line-height: 1.5;
  padding: 0 0.6em;
  margin-inline-start: 0.5rem;
  border-radius: 999px;
  border: 1px solid currentColor;
  font-weight: 600;
}
.role.main {
  color: var(--accent);
  background: var(--accent-soft);
}
.role.other {
  color: var(--warn);
}
.note:last-child {
  border-bottom: 0;
}
.tree-link {
  white-space: normal;
  margin-bottom: 0.6rem;
}
.tools {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.3rem 0.8rem;
  margin-bottom: 0.4rem;
}
.tools .tree-link {
  margin: 0;
}
.sub {
  font-size: 0.95rem;
  color: var(--muted);
  margin: 1rem 0 0.25rem;
}
.sub:first-child {
  margin-top: 0;
}
.chains {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}
.chains li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.35rem;
  padding: 0.6rem 0.8rem;
  background: var(--surface-2);
  border-radius: 8px;
}
.who {
  padding: 0.15rem 0.7rem;
  border-radius: 999px;
  background: var(--surface);
  border: 1px solid var(--border);
  color: var(--text);
}
.who:hover {
  border-color: var(--accent);
  color: var(--accent);
  text-decoration: none;
}
.sep {
  color: var(--muted);
  font-size: 0.8rem;
}
.links {
  margin: 0;
  padding: 0;
  list-style: none;
  display: flex;
  flex-direction: column;
}
.links li {
  padding: 0.45rem 0.25rem;
  border-bottom: 1px solid var(--border);
}
/* «الربط الموضوعي»: each topic of the way a link; the hadith's own, the last, is the one that stands out */
.way {
  line-height: 1.9;
}
.way a:last-child {
  font-weight: 600;
}
.ref {
  display: flex;
  align-items: center;
  gap: 0.7rem;
}
/* «الشواهد»: the man the hadiths under it are from; «الشرح»: the book of the commentaries under it */
.over {
  margin: 0.6rem 0 0.5rem;
  font-size: 1.05rem;
  color: var(--accent);
}
/* the book's name keeps its line in a small window; a very long one goes on to a second */
.ref > .chip:first-child {
  flex: none;
  max-width: 40%;
}
/* «١/٣٩ برقم ٧٥ / ١»: on one line, so that the part and page and a number of two parts are told apart */
.place {
  white-space: nowrap;
}
.ref .t {
  font-family: var(--text-font);
  font-size: 1.1rem;
}
/* «التخريج» and «مقارنة متون»: the chapter of each narration, at the end of its line */
.chapter {
  margin-inline-start: auto;
  max-width: 55%;
  font-size: 0.88rem;
  text-align: end;
}
/* a chapter is there: the notes stand after it, at the edge */
.chapter ~ .cmp-notes {
  margin-inline-start: 0;
}
/* «مقارنة متون»: how the compared text stands to this one, after its opening words, in green */
.cmp-intro {
  font-size: 0.88rem;
  margin: 0 0 0.35rem;
}
.cmp-notes {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  margin-inline-start: auto;
}
.cmp-note {
  font-size: 0.85rem;
  padding: 0.05rem 0.6rem;
  border-radius: 999px;
  color: var(--good);
  border: 1px solid currentColor;
}
.links li:last-child {
  border-bottom: 0;
}
</style>
