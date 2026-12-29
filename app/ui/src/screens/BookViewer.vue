<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, useTemplateRef, watch } from "vue";

import { go, open, replace, route } from "../router";
import { hadithName } from "../sections";
import { activeTab, nameTab, tabState } from "../tabs";
import { latest } from "../latest";
import { guarded, ofUser } from "../store";
import { mark, openedAt, searchedIn, toOpenAt } from "../searched";
import { type Mark, readMarks } from "../marks";
import { markToOpenAt } from "../snippet";
import { ar, latin, prefs } from "../prefs";
import { lineAt, useLine } from "../readingLine";
import { contentsAsked, contentsShown, foldContents, showContents, startReading } from "../contents";
import { anchorInView, holdStill } from "../still";
import { foldsAtWork, worked } from "../work";
import { keepPlace, LINE, pageIn, pageKept, placeIn, READS, type Reads } from "../readingPlace";
import type { Cited } from "../copy";
import ChoiceBar from "./ChoiceBar.vue";
import PieceText from "./PieceText.vue";
import CommentDialog from "./CommentDialog.vue";
import CopyMenu from "./CopyMenu.vue";
import ModalDialog from "./ModalDialog.vue";
import ServicesPanel from "./ServicesPanel.vue";
import SoundnessLine from "./SoundnessLine.vue";
import { sayingsOf } from "../soundness";
import ListPager from "./ListPager.vue";
import ResultBar from "./ResultBar.vue";
import BookSearch from "./BookSearch.vue";
import { bookSearchOf, searchBook } from "../bookSearch";
import { pageOf, usePager } from "../pager";
import { printPage } from "../phone";
import TreeLevel from "./TreeLevel.vue";
import { openPath, type Branch } from "../tree";
import { get, orNull, type Schemas } from "../api";
import { hadithKinds } from "../vocabulary";

type Heading = Schemas["Heading"];
type NodeRecord = Schemas["Node"];

/** The tab this screen is of. */
const tab = activeTab().id;

/** `#/book/12` opens a book at its first paragraph; `#/node/345` opens a node in its book; `#/node/345/49003698` (links
 * joined by commas) opens it with those passages marked and the first in view (a scholar's saying opened from its
 * reference, NarratorsScreen.vue). */
const book = ref(0);
const bookTitle = ref("");
/** The book's contents, drawn by TreeLevel (light: a book has hundreds of headings at a level). */
const nodes = ref<Branch<Heading>[]>([]);
const chosen = ref<number | null>(null);
/** The text shown and its trail: replaced whole, never changed in place (not deeply reactive). */
const current = shallowRef<NodeRecord | null>(null);
/** The words of the text shown that the last search matched (marks.ts). */
const marks = shallowRef<Mark[]>([]);
const markings = latest();
/** What the text was found by, whose words are marked in it. */
const ownTab = activeTab();
const searched = computed(() => searchedIn(ownTab));
watch([current, searched], async ([n, found]) => {
  const ticket = markings();
  scrolled = false;
  marks.value = [];
  if (n === null || found === null) return;
  const marksOf = await readMarks(found, [n.id]);
  if (!ticket()) return;
  marks.value = marksOf(n.id, n.content ?? null);
  await nextTick();
  if (ticket()) land();
});
/** The person has scrolled the text since it was shown: it stays where they are. */
let scrolled = false;

/** Where most of the words marked stand together is brought into view as the text opens, when it is out of it, about a
 *  quarter of the view of text over it (a common word of them may stand alone near the top): once, by a result or a
 *  reference that opened the text for its words (searched.ts). */
function land(): void {
  const box = reader.value;
  const root = text.value?.$el as HTMLElement | undefined;
  if (box === null || root === undefined || !toOpenAt(ownTab) || Number(route.value.params[0]) !== current.value?.id) return;
  openedAt(ownTab);
  inServices.value = null;
  const first = root.querySelectorAll("mark")[markToOpenAt(current.value?.content ?? "", marks.value)] ?? root.querySelector("mark");
  if (first === null || scrolled || passages.value.length > 0) return;
  lines.put(line.value);
  const view = box.getBoundingClientRect();
  const word = first.getBoundingClientRect();
  if (word.top >= view.top && word.bottom <= view.bottom) return;
  // a text looked up, though it be the one the book is read at: the place kept there stays (readingPlace.ts)
  reads.value = null;
  // from its first letter on: 0 is the head of the page, over the text
  line.value = Math.max(1, lineAt(root, word.top - view.height / 4) ?? 1);
  lines.put(line.value);
}
// a hit of the search in the book that is the text shown already
watch(() => toOpenAt(ownTab), (asked) => {
  scrolled = false;
  if (asked && marks.value.length > 0) land();
});
const trail = shallowRef<Heading[]>([]);
/** The book that is open: the one of the text shown (the contents tree may still be loading). */
const bookId = (): number => current.value?.book_id ?? book.value;
const aboutOpen = ref(false);
const about = ref<{ card: string | null; summary: string | null; editions: string[] }>({ card: null, summary: null, editions: [] });

/** The place this step of the tab moves, if any, and the line it stands at (readingPlace.ts, readingLine.ts). */
const reads = tabState<Reads | null>(READS, null);
const line = tabState(LINE, 0);
const reader = ref<HTMLElement | null>(null);
const text = useTemplateRef("text");
const lines = useLine({ box: reader, text: () => (text.value?.$el as HTMLElement | undefined) ?? null, line, moved, past });
/** Where the person is past the text, in its services: how far these are scrolled; null in the text. */
const inServices = tabState<number | null>("viewer.under", null);
function past(is: boolean): void {
  const panel = services.value?.$el as HTMLElement | undefined;
  inServices.value = is && panel !== undefined && reader.value !== null ? Math.round(reader.value.getBoundingClientRect().top - panel.getBoundingClientRect().top) : null;
}
/** Back at the place in the services, which are read after the text and grow as they are: until they are all there, or the
 *  person moves the page. */
async function backInServices(ticket: () => boolean): Promise<void> {
  const place = inServices.value;
  if (place === null) return;
  const moves = new AbortController();
  for (const by of ["wheel", "pointerdown", "keydown"]) {
    window.addEventListener(by, () => moves.abort(), { capture: true, passive: true, signal: moves.signal });
  }
  let drawn = false;
  void services.value?.drawn().then(() => (drawn = true));
  const until = Date.now() + WAIT_SERVICES;
  // a commentary open, and the grades of the text over them, come a little later
  for (let still = 0; still < STILL && Date.now() < until && !moves.signal.aborted; ) {
    await nextFrame();
    const box = reader.value;
    const panel = services.value?.$el as HTMLElement | undefined;
    if (!ticket() || box === null) break;
    if (panel === undefined) continue;
    const by = panel.getBoundingClientRect().top - box.getBoundingClientRect().top + place;
    const top = box.scrollTop;
    if (Math.abs(by) >= 1) box.scrollTop += by;
    still = drawn && Math.abs(box.scrollTop - top) < 1 && Math.abs(by) < 1 ? still + 1 : 0;
  }
  moves.abort();
  if (ticket()) lines.put(null);
}
/** How long the services are waited for, and for how many frames the page is still before the place is left to the person. */
const WAIT_SERVICES = 8000;
const STILL = 40;
/** The text gone on to from the one shown, until it is shown. */
let goingTo = 0;

const bookHere = () => ({ id: bookId(), title: current.value?.book_title ?? bookTitle.value });

function moved(): void {
  scrolled = true;
  keepHere();
}

/** Keeps the text shown and its line as the place this step moves. */
function keepHere(): void {
  const n = current.value;
  if (n === null || reads.value?.book !== n.book_id) return;
  keepPlace(bookHere(), reads.value.slot, {
    id: n.id, number: n.hadith?.numbering_print1?.trim() ?? "", title: (n.tarf ?? "").trim(), line: line.value, ...pageKept(n),
  });
}

/** Going on in the book (the next, the previous, the contents, a number): the new step moves the place this one moves;
 *  from a text only looked up, the book's second place, or its place when it has none. */
function readOn(id: number): void {
  const on: Reads = reads.value ?? { book: bookId(), slot: placeIn(bookHere()) === undefined ? "place" : "also" };
  if (id === current.value?.id) return;
  goingTo = id;
  go(`/node/${id}`);
  // a copy: the same object again would be no change, and the new step would keep none
  reads.value = { ...on };
}

const abouts = latest();

/** The card of the book (author, publisher, edition) and its description. */
async function showAbout(): Promise<void> {
  const ticket = abouts();
  aboutOpen.value = true;
  about.value = { card: null, summary: null, editions: [] };
  const id = bookId();
  const [b, summary, editions] = await Promise.all([
    guarded(() => orNull(get("/v1/books/{id}", { id }))),
    guarded(() => orNull(get("/v1/books/{id}/summary", { id }))),
    guarded(() => orNull(get("/v1/books/{id}/editions", { id }))),
  ]);
  if (!ticket() || bookId() !== id) return;
  const printed = [editions?.print1_edition, editions?.print2_edition];
  about.value = { card: b?.card_info ?? null, summary: summary?.summary ?? null, editions: printed.filter((e): e is string => !!e) };
}
/** What a heading holds: the headings and texts directly under it, to go on from it. */
const under = shallowRef<Heading[]>([]);
/** A heading may hold thousands (3,885 under one heading of the largest book): read a page at a time (pager.ts),
 *  from the first for each heading. */
const underPager = usePager(undefined, [under]);

function toTree(h: Heading): Branch<Heading> {
  return { item: { ...h, is_leaf: h.is_leaf !== false }, label: (h.tarf ?? "").trim() || `#${ar(h.id)}`, open: false };
}

async function children(parent: number): Promise<Branch<Heading>[]> {
  const rows = (await guarded(() => get("/v1/books/{book}/nodes/{node}/headings", { book: book.value, node: parent }))) ?? [];
  return rows.map(toTree);
}

/** The branches the reader opened in this tab's contents tree, in the order opened: opened again when the tab is
 * shown again (its screen is built anew), after the path to the text. */
const opened = tabState<number[]>("viewer.opened", [], true);

async function toggle(b: Branch<Heading>): Promise<void> {
  b.children ??= await children(b.item.id);
  b.open = !b.open;
  const id = b.item.id;
  opened.value = b.open ? [...opened.value.filter((x) => x !== id), id] : opened.value.filter((x) => x !== id);
}

/** Opens again the branches kept in `opened` that this tree holds (a parent is opened before its children). */
async function reopen(): Promise<void> {
  const find = (level: Branch<Heading>[], id: number): Branch<Heading> | undefined => {
    for (const b of level) {
      if (b.item.id === id) return b;
      const inner = b.open && b.children ? find(b.children, id) : undefined;
      if (inner) return inner;
    }
    return undefined;
  };
  for (const id of opened.value) {
    const b = find(nodes.value, id);
    if (b === undefined || b.open) continue;
    b.children ??= await children(id);
    b.open = true;
  }
}

const nextFrame = (): Promise<void> =>
  new Promise((resolve) => (typeof requestAnimationFrame === "function" ? requestAnimationFrame(() => resolve()) : setTimeout(resolve, 0)));

/** Resolves after the browser has painted what was changed so far. */
function nextPaint(): Promise<void> {
  return new Promise((resolve) => {
    if (typeof requestAnimationFrame === "function") {
      requestAnimationFrame(() => setTimeout(resolve, 0));
    } else {
      setTimeout(resolve, 0);
    }
  });
}

/** The text shown is the one the route names last: each step of an earlier one stops once another is asked. */
const shows = latest();

async function show(id: number): Promise<void> {
  const ticket = shows();
  lines.leave();
  const wentOn = goingTo === id;
  goingTo = 0;
  const asked = ["", route.value.name, ...route.value.params].join("/");
  const n = await guarded(() => orNull(get("/v1/nodes/{id}", { id })));
  if (!ticket() || n === undefined || n === null) return;
  // the text is shown as soon as the node is read and painted before the tree (hundreds of nodes) is built
  current.value = n;
  nameTab(`/node/${n.id}`, hadithName(n));
  // the place with its passages is named the same
  if (asked !== `/node/${n.id}`) nameTab(asked, hadithName(n));
  under.value = [];
  if (!n.is_paragraph) void loadUnder(n);
  void loadNotes(n.id);
  bookTitle.value = n.book_title ?? bookTitle.value;
  // a book only opened has no place yet; one that has a place is at the text its tab shows (Back too)
  if (wentOn || placeIn(bookHere()) !== undefined) keepHere();
  await nextTick();
  if (!ticket()) return;
  // a text starts at its top, or at the line it was left at, or in the services under it
  if (toOpenAt(ownTab) || sayingsOf.value === n.id) inServices.value = null;
  const inText = inServices.value === null;
  if (inText) lines.put(passages.value.length > 0 ? 0 : line.value);
  else void backInServices(ticket);
  await nextPaint();
  if (!ticket()) return;
  if (inText) revealPassage();
  const opening = n.book_id !== book.value ? openBook(n.book_id, true) : Promise.resolve();
  const [, ancestors] = await Promise.all([
    opening,
    guarded(() => get("/v1/nodes/{id}/ancestors", { id })),
  ]);
  if (!ticket()) return;
  trail.value = ancestors ?? [];
  chosen.value = id;
  // open the path to the node in the tree: each level shows the page of its row on the path (TreeLevel), and the
  // node's row is brought into the contents' view
  await openPath(nodes.value, trail.value.map((h) => h.id), (b) => children(b.item.id));
  if (!ticket()) return;
  await reopen();
  // after a paint: the rows of a level out of view are laid out only once drawn (content-visibility), and a row
  // brought into view takes its own height, so it is looked at once more
  for (let pass = 0; pass < 2; pass++) {
    await nextPaint();
    if (!ticket()) return;
    revealChosen();
  }
  // the page may have moved while the contents were built (the tab's scroll put back)
  if (inText) revealPassage();
}

const contents = ref<HTMLElement | null>(null);
const page = ref<HTMLElement | null>(null);

/** The passages the route asks to mark in the text shown (`#/node/{id}/{link,link}`). */
const passages = computed<number[]>(() => {
  const r = route.value;
  if (r.name !== "node" || Number(r.params[0]) !== current.value?.id) return [];
  return (r.params[1] ?? "").split(",").map(Number).filter((l) => Number.isInteger(l) && l > 0);
});

/** Brings the first passage marked into the middle of the view. */
function revealPassage(): void {
  page.value?.querySelector<HTMLElement>(".passage")?.scrollIntoView({ block: "center" });
}
watch(passages, () => void nextPaint().then(revealPassage));

/** Scrolls the contents (only them, not the window) to the row of the text shown when it is out of their view. */
function revealChosen(): void {
  const box = contents.value;
  const row = box?.querySelector<HTMLElement>(".row.chosen");
  if (!box || !row) return;
  const b = box.getBoundingClientRect();
  const r = row.getBoundingClientRect();
  if (r.top < b.top || r.bottom > b.bottom) box.scrollTop += r.top - b.top - (box.clientHeight - r.height) / 2;
}

/** The contents (or the hits of the search in the book, in their place) beside the text (contents.ts): folded once the
 *  person works in the text (work.ts), but by their own button there. */
const treeOpen = computed(() => contentsShown(tab));
const column = ref<HTMLElement | null>(null);
const treeButton = ref<HTMLElement | null>(null);
onBeforeUnmount(
  foldsAtWork({
    over: (on) => column.value?.contains(on) === true && treeButton.value?.contains(on) !== true,
    open: () => treeOpen.value,
    asked: () => contentsAsked(tab),
    fold: () => foldContents(tab),
  }),
);
/** «إخفاء الفهرس», «إظهار الفهرس»: the line at the top of the text stays there. */
function toggleTree(): void {
  void holdStill(anchorInView(), () => (treeOpen.value ? foldContents(tab) : showContents(tab)));
}
// a row is brought into view only when the contents are drawn: those shown again are at the text shown
watch(treeOpen, async (now) => {
  if (!now) return;
  for (let pass = 0; pass < 2; pass++) {
    await nextPaint();
    revealChosen();
  }
});

async function loadUnder(n: NodeRecord): Promise<void> {
  const rows = (await guarded(() => get("/v1/books/{book}/nodes/{node}/headings", { book: n.book_id, node: n.id }))) ?? [];
  if (current.value?.id === n.id) {
    under.value = rows;
  }
}

async function openBook(id: number, keepCurrent = false): Promise<void> {
  book.value = id;
  const [b, roots] = await Promise.all([guarded(() => orNull(get("/v1/books/{id}", { id }))), children(0)]);
  if (book.value !== id) return;
  bookTitle.value = b?.title ?? "";
  nodes.value = roots;
  if (!keepCurrent) {
    current.value = null;
    trail.value = [];
  }
}

/** `#/book/N` is the book at its first text: the route then names that text (`#/node/…`, the same history entry),
 * so that the address always names what is shown; a book without one shows its contents. */
async function load(): Promise<void> {
  const r = route.value;
  const id = Number(r.params[0]);
  if (!Number.isFinite(id)) return;
  if (r.name === "book") {
    startReading(tab);
    const ticket = shows();
    const roots = (await guarded(() => get("/v1/books/{book}/nodes/{node}/children", { book: id, node: 0 }))) ?? [];
    if (!ticket()) return;
    const paragraph = roots[0]?.paragraph;
    if (paragraph) replace(`/node/${paragraph}`);
    else await openBook(id);
  } else {
    await show(id);
  }
}

/** A text picked in the contents is a place of its own: the route names it, and Back returns to the one before. */
function select(b: Branch<Heading>): void {
  readOn(b.item.id);
}

function link(_tag: string, narrator: number): void {
  open(`/narrator/${narrator}`);
}

const jump = ref("");
const inBook = ref(bookSearchOf(activeTab().id)?.text ?? "");

/** The words of the box searched in this book, the hits shown beside the text (BookSearch.vue): the reader stays. */
const searching = computed(() => {
  const s = bookSearchOf(tab);
  return s !== undefined && s.open && s.book === bookId();
});
function searchHere(): void {
  const q = inBook.value.trim();
  if (q !== "") searchBook(tab, bookId(), q);
}
// the hits shown again (the result bar's «النتائج») are shown with the panel they are in
watch(searching, (now) => {
  if (now) showContents(tab);
});
const JUMPS = [
  { value: "hadith", label: "حديث" },
  { value: "page", label: "صفحة" },
] as const;
const jumpKind = ref<"hadith" | "page">("hadith");
const jumpPart = ref("");
const missing = ref(false);
const notes = ref<{ id: number; text: string }[]>([]);
const commenting = ref(false);

async function loadNotes(id = current.value?.id): Promise<void> {
  if (id === undefined) return;
  const found = await ofUser(() => get("/v1/user/comments", { node: id }));
  // a text put in a category without a comment is said to be in it
  const named = found.every((c) => c.body.trim() !== "") ? [] : await ofUser(() => get("/v1/user/categories"));
  if (current.value?.id !== id) return;
  notes.value = found.map((c) => ({ id: c.id, text: c.body.trim() !== "" ? c.body : `في تصنيف «${named.find((n) => n.id === c.category_id)?.name ?? ""}»` }));
}

/** To a hadith by its printed number, or to a page of a part, in the book that is open. */
async function jumpTo(): Promise<void> {
  missing.value = false;
  const token = latin(jump.value);
  if (!/^\d+$/.test(token)) return;
  let ids: number[] = [];
  if (jumpKind.value === "hadith") {
    ids = (await guarded(() => get("/v1/hadith/numbered", { kind: 2, token, book: bookId() }))) ?? [];
  } else {
    const part = /^\d+$/.test(latin(jumpPart.value)) ? latin(jumpPart.value) : "0";
    ids = (await guarded(() => get("/v1/books/{book}/pages/{page}/nodes", { book: bookId(), page: Number(token), part: Number(part) }))) ?? [];
  }
  if (ids[0] === undefined) missing.value = true;
  else readOn(ids[0]);
}
function printText(): void {
  printPage();
}

/** The part and the page of the text shown, in the bar over it and, printed, beside the book's name. */
const printedPage = computed(() => {
  const n = current.value;
  const { part, page: at } = n === null ? { part: null, page: null } : pageIn(n);
  return at ? `${part ? `جزء ${ar(part)} · ` : ""}صفحة ${ar(at)}` : "";
});

/** The text shown with what its reference is made of. */
const cited = computed<Cited | null>(() => {
  const n = current.value;
  return n === null ? null : { content: n.content, book: n.book_title, number: n.hadith?.numbering_print1, part: n.part_num, page: n.page_num };
});
function bigger(step: number): void {
  prefs.textSize = Math.min(56, Math.max(18, prefs.textSize + step));
}

/** The wheel over the bar scrolls the text under it: the pointer may rest on «التالي» from one hadith to the next. */
function wheeled(e: WheelEvent): void {
  if (!e.ctrlKey) reader.value?.scrollBy(0, e.deltaY);
}

const SCROLLS = ["PageDown", "PageUp", "ArrowDown", "ArrowUp", "Home", "End"];
/** A key that scrolls is the text's too when the focus is on the bar over it, or on nothing (after a click on a tab). */
function keysToText(e: KeyboardEvent): void {
  const t = e.target as Element | null;
  if (SCROLLS.includes(e.key) && (t === document.body || t?.id === "tab-panel" || t?.closest(".bar") != null))
    reader.value?.focus({ preventScroll: true });
}

/** Left arrow goes to the next paragraph and right arrow to the previous one (the page is right-to-left). */
function onKey(e: KeyboardEvent): void {
  // an arrow that moved a choice (a row of choices, a list) is not the text's too
  if (e.defaultPrevented) return;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable)) return;
  // the arrows of the contents tree move in the tree; a dialog open keeps the page where it is
  if (t?.closest("[role=tree]") || aboutOpen.value || commenting.value) return;
  if (e.altKey || e.ctrlKey || e.metaKey) return;
  keysToText(e);
  const n = current.value;
  if (n === null) return;
  const to = e.key === "ArrowLeft" ? n.next_paragraph : e.key === "ArrowRight" ? n.prev_paragraph : null;
  if (!to) return;
  readOn(to);
  if (reader.value) worked(reader.value);
}
onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));

const hadith = computed(() => (current.value?.hadith && current.value.is_paragraph ? current.value.id : null));

/** What kind of hadith it is: «حديث مرفوع للنبي صلى الله عليه وسلم · سنة قولية». */
const kindOf = computed(() => (hadith.value === null ? "" : hadithKinds(current.value?.content ?? null).join(" · ")));

const services = useTemplateRef("services");
/** All that is said of the hadith («الحكم على الحديث»), from its line of soundness: here, or in the search's results. */
async function showSayings(): Promise<void> {
  await services.value?.show("grade");
  services.value?.$el.scrollIntoView({ block: "start" });
}
/** The same from the line of soundness: of this hadith, or of another route of it, in its own tab. */
function openSayings(id: number): void {
  if (id === hadith.value) return void showSayings();
  sayingsOf.value = id;
  open(`/node/${id}`);
}
watch(hadith, async (id) => {
  if (id === null || sayingsOf.value !== id) return;
  sayingsOf.value = null;
  await nextPaint();
  await showSayings();
});

watch(() => `${route.value.name}/${route.value.params[0] ?? ""}`, load);
onMounted(load);
</script>

<template>
  <section
    class="viewer"
    data-robotframework-id="viewer-screen"
  >
    <aside
      v-show="treeOpen"
      class="tree card"
    >
      <div class="titlebar">
        <h2
          class="book-title"
          data-robotframework-id="viewer-title"
        >
          {{ bookTitle }}
        </h2>
        <button
          type="button"
          class="btn btn-icon btn-secondary btn-text"
          aria-label="عن الكتاب"
          title="عن الكتاب"
          data-robotframework-id="viewer-about"
          @click="showAbout"
        >
          <i class="pi pi-info-circle" />
        </button>
      </div>
      <ModalDialog
        v-model:visible="aboutOpen"
        :header="bookTitle"
        width="40rem"
        data-robotframework-id="viewer-about-dialog"
      >
        <PieceText
          v-if="about.card"
          :content="about.card"
          class="about"
        />
        <p
          v-for="e in about.editions"
          :key="e"
          class="muted"
        >
          الطبعة: {{ e }}
        </p>
        <PieceText
          v-if="about.summary"
          :content="about.summary"
          class="about"
        />
      </ModalDialog>
      <form
        class="jump inbook"
        role="search"
        @submit.prevent="searchHere"
      >
        <input
          v-model="inBook"
          class="field"
          placeholder="ابحث في هذا الكتاب…"
          aria-label="ابحث في هذا الكتاب"
          data-robotframework-id="viewer-search"
        >
      </form>
      <BookSearch
        :book="bookId()"
        :current="current?.id ?? null"
        :typed="inBook"
      />
      <form
        v-show="!searching"
        class="jump"
        @submit.prevent="jumpTo"
      >
        <ChoiceBar
          v-model="jumpKind"
          :options="JUMPS"
          ids="viewer-jump"
          small
          aria-label="الانتقال إلى"
        />
        <div class="fields">
          <input
            v-if="jumpKind === 'page'"
            v-model="jumpPart"
            class="field part"
            inputmode="numeric"
            placeholder="جزء"
            aria-label="الجزء"
            data-robotframework-id="viewer-jump-part"
          >
          <input
            v-model="jump"
            class="field"
            inputmode="numeric"
            :placeholder="jumpKind === 'hadith' ? 'رقم الحديث' : 'رقم الصفحة'"
            :aria-label="jumpKind === 'hadith' ? 'اذهب إلى حديث رقم' : 'اذهب إلى صفحة'"
            data-robotframework-id="viewer-jump"
          >
          <button
            type="submit"
            class="btn btn-icon btn-secondary"
            aria-label="اذهب"
            title="اذهب"
            data-robotframework-id="viewer-jump-go"
          >
            <i class="pi pi-arrow-left" />
          </button>
        </div>
        <span
          v-if="missing"
          class="bad"
        >{{ jumpKind === "hadith" ? "لا حديث بهذا الرقم" : "لا صفحة بهذا الرقم" }}</span>
      </form>
      <div
        v-show="!searching"
        ref="contents"
        class="contents"
        data-robotframework-id="viewer-tree"
      >
        <TreeLevel
          :key="book"
          :items="nodes"
          :chosen="chosen"
          :depth="0"
          name="viewer-tree"
          one-line
          book
          @toggle="toggle"
          @pick="select"
        />
      </div>
    </aside>
    <div
      ref="column"
      class="column"
    >
      <div
        class="bar"
        @wheel.passive="wheeled"
      >
        <button
          ref="treeButton"
          type="button"
          class="btn btn-icon btn-small btn-secondary btn-text"
          :aria-label="treeOpen ? 'إخفاء الفهرس' : 'إظهار الفهرس'"
          :title="treeOpen ? 'إخفاء الفهرس' : 'إظهار الفهرس'"
          data-robotframework-id="viewer-toggle-tree"
          @click="toggleTree"
        >
          <i :class="treeOpen ? 'pi pi-angle-double-right' : 'pi pi-list'" />
        </button>
        <nav
          v-if="current"
          class="trail"
          aria-label="موضع الحديث"
          :title="trail.map((h) => ar(h.tarf ?? '')).join(' › ')"
          data-robotframework-id="viewer-trail"
        >
          <template
            v-for="(h, i) in trail"
            :key="h.id"
          >
            <i
              v-if="i > 0"
              class="pi pi-angle-left sep"
            />
            <a
              class="cut-end"
              :href="'#/node/' + h.id"
              :title="ar(h.tarf ?? '')"
              data-digits="book"
              @click.prevent="readOn(h.id)"
            >{{ h.tarf }}</a>
          </template>
        </nav>
        <template v-if="current">
          <span
            class="muted num"
            data-robotframework-id="viewer-page"
          >{{ printedPage }}</span>
          <button
            type="button"
            class="btn btn-small btn-secondary btn-outlined"
            title="النص السابق (→)"
            data-robotframework-id="viewer-previous"
            :disabled="!current.prev_paragraph"
            @click="current.prev_paragraph && readOn(current.prev_paragraph)"
          >
            <i class="pi pi-arrow-right" />
            <span class="word">السابق</span>
          </button>
          <button
            type="button"
            class="btn btn-small btn-secondary btn-outlined"
            title="النص التالي (←)"
            data-robotframework-id="viewer-next"
            :disabled="!current.next_paragraph"
            @click="current.next_paragraph && readOn(current.next_paragraph)"
          >
            <span class="word">التالي</span>
            <i class="pi pi-arrow-left" />
          </button>
        </template>
      </div>
      <div
        ref="reader"
        class="reader"
        tabindex="-1"
        :data-text-of="current?.book_id"
      >
        <p
          v-if="!current"
          class="empty"
        >
          <i class="pi pi-book" />
          اختر بابًا أو حديثًا من الفهرس لقراءته.
        </p>
        <article
          v-if="current"
          ref="page"
          class="page card"
        >
          <ResultBar :node="current.id" />
          <header class="head">
            <span
              v-if="current.is_paragraph && current.hadith?.numbering_print1?.trim()"
              class="chip num"
              data-robotframework-id="viewer-number"
            >حديث {{ ar(current.hadith.numbering_print1.trim()) }}</span>
            <span class="muted where">{{ current.book_title }}<span
              v-if="printedPage"
              class="print-only"
            > · {{ printedPage }}</span></span>
            <span
              v-if="kindOf"
              class="muted where kind"
              data-robotframework-id="viewer-kind"
            >{{ kindOf }}</span>
            <span class="spacer" />
            <button
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="تصغير الخط"
              title="تصغير الخط"
              data-robotframework-id="viewer-smaller"
              @click="bigger(-2)"
            >
              <i class="pi pi-search-minus" />
            </button>
            <button
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="تكبير الخط"
              title="تكبير الخط"
              data-robotframework-id="viewer-bigger"
              @click="bigger(2)"
            >
              <i class="pi pi-search-plus" />
            </button>
            <button
              v-if="hadith !== null"
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="التخريج"
              title="التخريج: متون الحديث في كتب الموسوعة، شجرة تُقارن ألفاظها"
              data-robotframework-id="viewer-takhreej"
              @click="open(`/takhreej/${hadith}`)"
            >
              <i class="pi pi-sitemap" />
            </button>
            <button
              v-if="hadith !== null"
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="شجرة الأسانيد"
              title="شجرة الأسانيد: طرق الحديث في جميع كتب الموسوعة"
              data-robotframework-id="viewer-chain-tree"
              @click="open(`/chains/${hadith}`)"
            >
              <i class="pi pi-share-alt" />
            </button>
            <button
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="تعليق"
              title="أضف تعليقًا"
              data-robotframework-id="viewer-comment"
              @click="commenting = true"
            >
              <i class="pi pi-comment" />
            </button>
            <CopyMenu
              :cited="cited"
              :hadith="hadith"
              :opening="current.tarf"
              ids="viewer-copy"
            />
            <button
              type="button"
              class="btn btn-icon btn-secondary btn-text"
              aria-label="اطبع الحديث"
              title="اطبع الحديث"
              data-robotframework-id="viewer-print"
              @click="printText"
            >
              <i class="pi pi-print" />
            </button>
          </header>
          <p
            v-if="searched"
            class="marked"
          >
            <span class="muted">تظليل: «{{ searched.label }}»</span>
            <button
              type="button"
              class="x"
              aria-label="أزل التظليل"
              data-robotframework-id="viewer-unmark"
              @click="mark(null)"
            >
              <i class="pi pi-times" />
            </button>
          </p>
          <PieceText
            ref="text"
            :content="current.content"
            :marks="marks"
            :passages="passages"
            reader
            data-robotframework-id="viewer-content"
            @link="link"
          />
          <SoundnessLine
            v-if="hadith !== null"
            class="soundness"
            :hadith="hadith"
            :book="current.book_title ?? ''"
            @sayings="openSayings"
          />
          <ul
            v-if="under.length"
            class="under"
            data-robotframework-id="viewer-under"
          >
            <li
              v-for="h in pageOf(under, underPager)"
              :key="h.id"
            >
              <a
                :href="'#/node/' + h.id"
                @click.prevent="readOn(h.id)"
              >
                <i :class="['pi', h.is_leaf === false ? 'pi-folder' : 'pi-file']" />
                <span data-digits="book">{{ (h.tarf ?? '').trim() || '#' + ar(h.id) }}</span>
              </a>
            </li>
          </ul>
          <ListPager
            v-model:page="underPager.page.value"
            :total="under.length"
            label="صفحات ما تحت العنوان"
            data-robotframework-id="viewer-under-pager"
          />
        </article>
        <section
          v-if="notes.length"
          class="notes card"
          data-robotframework-id="viewer-notes"
        >
          <h3>تعليقاتك</h3>
          <p
            v-for="c in notes"
            :key="c.id"
          >
            {{ c.text }}
          </p>
        </section>
        <CommentDialog
          v-if="current"
          v-model:visible="commenting"
          :node="current.id"
          :title="current.tarf ?? ''"
          @saved="loadNotes"
        />
        <ServicesPanel
          v-if="hadith !== null && current"
          ref="services"
          :hadith="hadith"
          :content="current.content"
          :cited="cited"
          :opening="current.tarf"
        />
      </div>
    </div>
  </section>
</template>

<style scoped>
.viewer {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 1rem;
  padding: 0.5rem 1.25rem 1rem;
  height: 100%;
  /* the text takes all the width beside the contents, and theirs once folded; its lines end only on a very wide screen */
  --longest: 120rem;
}
/* the contents take the card's height left under its title and the jump: a height of their own (100vh less a guess)
   ran past the card's bottom, and the last rows of a book, the pager of its top level among them, could not be seen */
.tree {
  display: flex;
  flex-direction: column;
  width: min(24rem, 32vw);
  min-width: 17rem;
  padding: 0.75rem 0.5rem;
  overflow: hidden;
}
.titlebar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-inline-end: 0.5rem;
}
.book-title {
  font-size: 1.1rem;
  padding: 0 0.75rem 0.5rem;
}
:deep(.about) {
  font-family: var(--ui-font);
  font-size: 1.05rem;
  line-height: 1.9;
  text-align: start;
}
.jump {
  padding: 0 0.75rem 0.5rem;
}
.jump {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4rem;
}
.jump .fields {
  display: flex;
  flex: 1;
  gap: 0.4rem;
  min-width: 0;
}
.jump .fields input {
  flex: 1;
  min-width: 0;
}
.jump.inbook input {
  width: 100%;
}
.jump .part {
  flex: 0 0 5rem !important;
}
.bad {
  color: var(--bad);
  font-size: 0.85rem;
}
.notes {
  width: 100%;
  max-width: var(--longest);
  margin-inline: auto;
  padding: 0.8rem 1.25rem;
  background: var(--accent-soft);
}
.notes h3 {
  font-size: 1rem;
  margin-bottom: 0.3rem;
}
.notes p {
  margin: 0.2rem 0;
  white-space: pre-wrap;
}
.contents {
  flex: 1 1 auto;
  min-height: 0;
  overflow: auto;
}
.column {
  /* with the contents folded too: the left end stays where it is */
  grid-column: 2;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  min-width: 0;
  min-height: 0;
}
.reader {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding-inline: 0.25rem;
}
.reader:focus {
  outline: none;
}
/* over the scrolling box, not in it, and always one line: «التالي» stands at the same place for every text, short or
   long, with a scrollbar or without. What changes its width (the trail, the page) is before the two buttons */
.bar {
  flex: none;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  height: 2rem;
  padding-inline: 0.25rem;
  white-space: nowrap;
  font-size: 0.92rem;
  container: bar / inline-size;
}
/* the pair is never cut: in a narrow column (the contents open, a large interface) the trail is its last heading, then
   the page goes to the card, beside the book's name, and last the words of the two buttons go */
@container bar (max-width: 40rem) {
  .trail > :not(:last-child) {
    display: none;
  }
}
@container bar (max-width: 23rem) {
  .bar [data-robotframework-id="viewer-page"] {
    display: none;
  }
}
@container bar (max-width: 13.5rem) {
  .bar .word {
    display: none;
  }
  .bar .btn-outlined {
    padding-inline: 0.4rem;
  }
}
.trail {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 0.1rem;
  min-width: 0;
  overflow-x: clip;
  color: var(--muted);
}
/* an equal share of the line each, and what a short heading leaves goes to the long ones */
.trail a {
  color: var(--muted);
  flex: 1 1 0;
  min-width: 1rem;
  max-width: max-content;
}
.trail a:hover {
  color: var(--accent);
}
.sep {
  font-size: 0.75rem;
  margin-inline: 0.2rem;
}
.page {
  padding: 1rem 2rem 1.25rem;
  background: var(--reader-bg);
  width: 100%;
  max-width: var(--longest);
  margin-inline: auto;
}
.head {
  display: flex;
  /* a large interface in a small window: the buttons go on in a second row */
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  border-bottom: 1px solid var(--border);
  padding-bottom: 0.5rem;
  margin-bottom: 0.5rem;
  container: head / inline-size;
}
/* the column in which the bar has no room for the page */
@container head (max-width: 19rem) {
  .print-only {
    display: inline;
  }
}
.head .spacer {
  flex: 1;
}
.where {
  font-size: 0.9rem;
}
.kind::before {
  content: "· ";
}
.soundness {
  margin-top: 0.6rem;
}
.under {
  list-style: none;
  margin: 0.8rem 0 0;
  padding: 0;
  display: flex;
  flex-direction: column;
}
/* rows out of sight are not laid out: a forced layout (a dropdown opening, a resize) stays cheap */
.under li {
  content-visibility: auto;
  contain-intrinsic-size: auto 3rem;
}
.under a {
  display: flex;
  align-items: center;
  gap: 0.7rem;
  padding: 0.55rem 0.4rem;
  border-bottom: 1px solid var(--border);
  color: var(--text);
  font-family: var(--text-font);
  font-size: 1.2rem;
}
.under a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
.under .pi {
  color: var(--muted);
  font-size: 0.95rem;
}
.marked {
  margin: 0 0 0.3rem;
  font-size: 0.9rem;
}
.marked .x {
  all: unset;
  cursor: pointer;
  margin-inline-start: 0.4rem;
  font-size: 0.7rem;
  color: var(--muted);
}
.reader > :deep(.services) {
  width: 100%;
  max-width: var(--longest);
  margin-inline: auto;
}
/* a phone held sideways (phoneSize.ts): the height is the text's. The bar over it stays, for the next hadith, but no higher
   than its buttons; the tools are one line, which goes up with the text */
.low .viewer {
  padding: 0.2rem 0.5rem 0;
}
.low .column {
  gap: 0.2rem;
}
.low .page {
  padding: 0.3rem 1rem 1rem;
}
.low .head {
  gap: 0.1rem;
  padding-bottom: 0.1rem;
  margin-bottom: 0.2rem;
}
/* the book and the kind give way to the tools: a second line only beside the contents, or with a large interface */
.low .head .where {
  flex: 1 1 0;
  min-width: 0;
  max-width: max-content;
  overflow-x: clip;
  text-overflow: ellipsis;
  white-space: nowrap;
  margin-inline-start: 0.4rem;
}
.low .head .spacer {
  flex: none;
  margin-inline-start: auto;
}
</style>
