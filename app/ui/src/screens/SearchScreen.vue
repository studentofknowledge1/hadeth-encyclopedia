<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef, watch } from "vue";
import { get, orNull, post, type Schemas } from "../api";
import { go, open as openTab, rename, route } from "../router";
import { ar, num } from "../prefs";
import { countedParts, NO_RESULTS, RESULTS } from "../counted";
import { rowsOf } from "../hitRows";
import { searchedBy, shorterLine, unsignedLine } from "../marks";
import { app, clearError, guarded, ofUser } from "../store";
import { openAt } from "../searched";
import ChoiceBar from "./ChoiceBar.vue";
import ListPager from "./ListPager.vue";
import OptionChips from "./OptionChips.vue";
import TierHeading from "./TierHeading.vue";
import SoundnessLine from "./SoundnessLine.vue";
import { sayingsOf } from "../soundness";
import { headingAt, severalWords, tierRuns, TIER_LABELS, type TierRun } from "../tiers";
import { absence } from "../absent";
import { TEXT_PAGE_SIZE } from "../pager";
import { closeRefCard, enterRef, leaveRef, type Place } from "../refCard";
import { pointerAtRest } from "../still";
import { useOpened } from "../listState";
import { followResults } from "../results";
import { activePath, activeTab, setStateOf, tabs } from "../tabs";
import { searchPlaces, type ScopeId, type SearchPlace } from "../scopes";
import { addNarrator, addTopic, multi, type NarratorCriterion, type TopicCriterion } from "../multiSearch";
import { narratorList, type NarratorEntry } from "../names";
import { subjectList, type SubjectEntry } from "../subjects";
import FindPicker from "./FindPicker.vue";
import SearchBooks from "./SearchBooks.vue";
import { keepSearch, pastSearches, type PastSearch } from "../searchHistory";
import { DEFAULT_OPTIONS, SEARCH_COMBINES, SEARCH_MODES, keepOptions, optionsOpen, unusual, type Unusual } from "../searchOptions";
import { asAnswered, exclusionLabel, pathOfAsk, pastOf, putSearch, searchedInstead, searchOfStep, titleOfAsk, type Ask, type Exclusion, type SearchState } from "../searchState";

const MODES = SEARCH_MODES;
const COMBINES = SEARCH_COMBINES;
/** The hits are read from the API a page at a time (its offset and limit), their total from its answer. */
const PAGE = TEXT_PAGE_SIZE;

/** The search of the tab's step (searchState.ts): what the form holds and the hits shown are read and written there. */
const tab = activeTab();
const stepSearch = (): SearchState => searchOfStep(tab, (route.value.params[0] ?? "").trim() !== "");
const saved = shallowRef(stepSearch());
const kept = <K extends keyof SearchState>(key: K) =>
  computed<SearchState[K]>({ get: () => saved.value[key], set: (v) => (saved.value[key] = v) });
const text = kept("text");
const mode = kept("mode");
const combine = kept("combine");
const misspell = kept("misspell");
const scope = kept("scope");
const under = kept("under");
const misspellChosen = computed({ get: () => misspell.value, set: (v) => choose("misspell", v) });
const also = kept("also");
const adding = kept("adding");
const excluded = kept("excluded");
const excluding = kept("excluding");
const onlyBook = kept("book");
const rows = kept("rows");
const total = kept("total");
const page = kept("page");
const busy = kept("busy");
const queued = kept("queued");

// the options and the scope are kept from one start to the next too (searchOptions.ts)
watch(
  [() => ({ mode: mode.value, combine: combine.value, misspell: misspell.value, scope: scope.value, under: under.value }), optionsOpen],
  ([options]) => keepOptions(options),
  { flush: "sync" },
);

/** The topics and narrators are asked by other screens too (multiSearch.ts): this step's are put there as it is shown
 *  (one added elsewhere goes with those there), and each change is kept in it. */
function shareConditions(): void {
  if (multi.pending) return;
  // both read first: the topics set here are written back at once with the narrators of the step before (the watch)
  const { topics, narrators } = saved.value;
  multi.topics = topics;
  multi.narrators = narrators;
}
shareConditions();
watch(
  () => [multi.topics, multi.narrators] as const,
  ([topics, narrators]) => Object.assign(saved.value, { topics, narrators }),
  { flush: "sync", immediate: true },
);

const scopes = ref<Schemas["UserScope"][]>([]);
/** The scopes as they are now: a search waits for them when one is chosen, as its books are read there (searched
 *  before, it searched every book under the scope's name). One kept that is gone (deleted on the comments screen) is
 *  all the books again, and so are the hits shown of it. */
const scopesRead = ofUser(() => get("/v1/user/scopes")).then((s) => {
  scopes.value = s;
  if (scope.value === null || places.value.some((p) => p.id === scope.value)) return;
  const shown = saved.value.ask?.scope === scope.value;
  scope.value = null;
  if (shown) void run(true);
});

/** The books that can be searched together: the two Sahihs, the six, and the user's scopes. */
const places = computed(() => searchPlaces(scopes.value, scope.value));

const tidy = (s: string): string => s.trim().replace(/\s+/g, " ");
/** What is typed in the fields of what the hits must have too and must not have becomes a condition of each; one there
 *  already, nothing new. */
function takeTyped(): void {
  const [more, out] = [tidy(adding.value), tidy(excluding.value)];
  adding.value = excluding.value = "";
  if (more !== "" && !also.value.includes(more)) also.value = [...also.value, more];
  if (out !== "" && !excluded.value.some((e) => e.text === out)) excluded.value = [...excluded.value, { text: out, any: false }];
}
/** Enter in one of these fields: the search follows at once; without a search to narrow, it waits (`onlyExcluded`). */
function take(): void {
  takeTyped();
  if (asks()) void run();
}

/** A condition of what the hits must not have, taken away. */
function dropExclusion(i: number): void {
  excluded.value = excluded.value.filter((_, at) => at !== i);
  again();
}

/** The phrase as it is, or any of its words. */
function toggleAny(i: number): void {
  excluded.value = excluded.value.map((e, at) => (at === i ? { ...e, any: !e.any } : e));
  again();
}
const exclusionTitle = (e: Exclusion): string =>
  e.any ? "تُستبعد النصوص التي فيها أي كلمة منها: انقر لتُستبعد العبارة وحدها" : "تُستبعد النصوص التي فيها هذه العبارة: انقر لتُستبعد أي كلمة منها";

/** Words to leave out and nothing to search: they narrow a search and are none by themselves. */
const onlyExcluded = computed(() => (excluded.value.length > 0 || excluding.value.trim() !== "") && !asks());

/** Whether a topic or a narrator is asked. */
const filtered = (): boolean => multi.topics.length > 0 || multi.narrators.length > 0;
/** Whether the form asks anything: a phrase, another one, a topic, a narrator. */
const asks = (): boolean => [text.value, adding.value, ...also.value].some((t) => t.trim() !== "") || filtered();

/** A search was made in the step, or is being made. */
const searched = (): boolean => total.value !== null || busy.value;

/** The hits shown follow the conditions as they are now (none left and no phrase: no hits). */
function again(): void {
  if (!searched()) return;
  if (asks()) return void run();
  // the words to leave out stay, for the next search
  const left = excluded.value;
  clear();
  excluded.value = left;
}

/** An option chosen: a search made is made again with it at once, as when a topic is picked (so with the words in the
 *  box, though they were not searched yet). Before any search, or when the form asks nothing, it is only set.
 *  The step of the tab is kept and not a new one made: Back goes to the place before, and not through each option tried
 *  on the way; for the same reason the search takes its own place among the past searches (searchHistory.ts). */
function choose<K extends "mode" | "combine" | "misspell">(option: K, value: SearchState[K]): void {
  if (saved.value[option] === value) return;
  saved.value[option] = value;
  if (searched() && asks()) void run(true);
}

/** The options that are not the usual ones: each a chip under the box, whether «خيارات» is open or closed. */
const unusualOptions = computed(() => unusual({ mode: mode.value, combine: combine.value, misspell: misspell.value }));
/** One of them the usual one again. */
function dropOption({ option }: Unusual): void {
  choose(option, DEFAULT_OPTIONS[option]);
}

/** «خيارات» opened or closed. What is typed in its fields and not added yet is a condition as it closes, so that nothing
 *  that will count goes out of sight. */
function toggleOptions(): void {
  if (optionsOpen.value && (adding.value + excluding.value).trim() !== "") {
    takeTyped();
    again();
  }
  optionsOpen.value = !optionsOpen.value;
}

/** One of the other phrases taken away. */
function dropAlso(i: number): void {
  also.value = also.value.filter((_, at) => at !== i);
  again();
}

/** Where to search, in one place (SearchBooks.vue): a scope, which is kept as the options are, all the books, or one book,
 *  which lasts for its search only. As an option, it searches at once. */
function searchIn(id: ScopeId | null, book: SearchState["book"] = null): void {
  // the scope kept comes back when the book is gone with its search
  if (book === null) scope.value = id;
  onlyBook.value = book;
  if (searched() && asks()) void run(true);
}

/** A topic taken away. */
function dropTopic(id: number): void {
  multi.topics = multi.topics.filter((t) => t.id !== id);
  again();
}

/** A topic searched alone, or with the topics under it again; the topics to come are taken so too. */
function toggleOnly(t: TopicCriterion): void {
  under.value = t.only;
  multi.topics = multi.topics.map((x) => (x.id === t.id ? { ...x, only: !x.only } : x));
  again();
}

const alsoLabel = (t: string): string => `وفيه: ${t}`;
const topicLabel = (t: TopicCriterion): string => `الموضوع: ${t.title}`;

/** A condition picked: the search shown follows at once; with no words in the box it is a whole question already, and
 *  is searched though nothing was yet. Words typed and not searched yet are left to be finished. */
function picked(): void {
  if (searched() || text.value.trim() === "") void run();
}

/** A topic found and picked: a criterion. */
function pickTopic(s: SubjectEntry): void {
  addTopic({ id: s.id, title: s.title, only: !under.value });
  picked();
}

const where = (s: SubjectEntry): string => s.path.join(" › ");

const narratorLabel = (n: NarratorCriterion): string => `الراوي: ${n.name}`;

/** A narrator found and picked: a criterion, as a topic. */
function pickNarrator(n: NarratorEntry): void {
  addNarrator({ id: n.id, name: n.name });
  picked();
}

/** A narrator taken away. */
function dropNarrator(id: number): void {
  multi.narrators = multi.narrators.filter((n) => n.id !== id);
  again();
}

/** A year of death with who gave it runs to 413 letters (al-Sha'bi's): its beginning is enough to tell a man apart. */
const cut = (s: string): string => (s.length <= 40 ? s : s.slice(0, s.lastIndexOf(" ", 40)).replace(/[\s،,]+$/, "") + "…");

/** Namesakes told apart (1,287 names are borne by more than one): his lineage when the name listed does not say it
 * («الشعبي»: «عامر بن شراحيل»), his generation, death and Ibn Hajar's words, and the count of the hadiths whose chains
 * hold him (his «الروايات», what picking him finds; namesakes with no biography differ there or by the name). */
async function describeNarrators(ns: NarratorEntry[]): Promise<Map<number, string>> {
  const listed = new Map(ns.map((n) => [n.id, n]));
  const records = await Promise.all(ns.map((n) => get("/v1/narrators/{id}", { id: n.id })));
  return new Map(
    records.map((r) => {
      const n = listed.get(r.id);
      // the lineage without its variants («، وقيل : …»); nothing when the listed name already says it
      const lineage = (n?.lineage ?? "").split(/[،,:]/)[0]?.trim() ?? "";
      const more = n?.name.startsWith(lineage) ? "" : lineage;
      // Ibn Hajar's words in the app's digits, as the books' text is drawn («[8102]»)
      const about = [r.tabaqa, r.death_year ? `ت ${ar(cut(r.death_year))}` : "", ar(r.rank_ibn_hajar)].map((x) => (x ?? "").trim()).filter((x) => x !== "");
      const count = r.hadiths_count ? `${num(r.hadiths_count)} حديث` : "لا أحاديث له في الأسانيد";
      const parts = [more, ...(about.length > 0 ? about : ["بلا ترجمة"]), count].filter((x) => x !== "");
      return [r.id, parts.join(" · ")];
    }),
  );
}

/** The phrase, the conditions (a book searched alone among them) and the hits go; the options stay (a search under way is dropped). */
function clear(): void {
  saved.value.searches();
  busy.value = false;
  queued.value = false;
  text.value = "";
  also.value = [];
  adding.value = "";
  excluded.value = [];
  excluding.value = "";
  onlyBook.value = null;
  multi.topics = [];
  multi.narrators = [];
  rows.value = [];
  total.value = null;
  saved.value.tiers = null;
  page.value = 1;
  saved.value.ask = null;
  opened.last.value = null;
  // the words of the search cleared are not searched again when the tab is shown again
  rename(tab.view[tab.at] ?? {}, "/search");
}

/** «امسح»: the form empty, and the cursor in it for the next words. */
function startAnew(): void {
  clear();
  textBox.value?.focus();
}

/** What the form asks now, or null when it asks nothing. */
function askOfForm(): Ask | null {
  // the phrase in the form, when there is one, is the main condition; the others come with it
  const typed = text.value.trim();
  const topics = multi.topics;
  const narrators = multi.narrators;
  // no phrase and no condition of words: the topics alone (the main condition has no words)
  const phrases = typed !== "" || also.value.length === 0 ? [typed, ...also.value] : also.value;
  // each matched as the search is now
  const [main, ...rest]: Schemas["Criterion"][] = phrases.map((t) => ({ mode: mode.value, combine: combine.value, misspell: misspell.value, text: t }));
  if (main === undefined || (main.text === "" && topics.length === 0 && narrators.length === 0)) return null;
  const words = [main, ...rest].map((c) => c.text).filter((t) => t !== "");
  const within = places.value.find((p) => p.id === scope.value);
  return {
    body: {
      mode: main.mode,
      combine: main.combine,
      misspell: main.misspell,
      text: main.text,
      book_ids: onlyBook.value ? [onlyBook.value.id] : (within?.books ?? null),
      extra: rest,
      subjects: topics.map((t) => ({ id: t.id, only: t.only })),
      narrators: narrators.map((n) => n.id),
      // matched as the search is now, whichever of its phrases comes first
      exclude: excluded.value.map((e) => ({ mode: mode.value, combine: e.any ? "any" : "phrase", misspell: misspell.value, text: e.text })),
    },
    words,
    typed,
    also: [...also.value],
    topics: topics.map((t) => ({ ...t })),
    narrators: narrators.map((n) => ({ ...n })),
    excluded: excluded.value.map((e) => ({ ...e })),
    label: [[...words, ...topics.map(topicLabel), ...narrators.map(narratorLabel)].join(" + "), ...excluded.value.map(exclusionLabel)].join("، "),
    scope: onlyBook.value ? null : (within?.id ?? null),
    book: onlyBook.value?.id ?? null,
    bookTitle: onlyBook.value?.title ?? null,
  };
}

/** A page of results of a search (what the form asks now, the first page for a new search). The words searched, the
 * total and the rows change together, and only when the search succeeded and is still the last one asked (a new search
 * makes an earlier one stale). They go to the step the search was asked in, which may be shown no more, and its tab
 * is named after it. `refined`: the search shown with another option. */
async function fetchPage(to: number, ask: Ask | null = askOfForm(), refined = false): Promise<void> {
  if (ask === null) return;
  const s = saved.value;
  const step = tab.view[tab.at] ?? {};
  const offset = (to - 1) * PAGE;
  const ticket = s.searches();
  s.busy = true;
  s.page = to;
  const found = await guarded(async () => {
    const r = await post("/v1/search", { ...ask.body, topics: true, offset, limit: PAGE });
    const unsigned = r.unsigned ?? [];
    const asked = asAnswered(ask, r.searched ?? undefined);
    return { asked, total: r.total, tiers: r.tiers ?? null, books: r.books, unsigned, offered: r.topics ?? [], rows: await rowsOf(r.hits, searchedBy(asked, unsigned)) };
  });
  if (!ticket()) return;
  s.busy = false;
  if (found === undefined) return;
  const before = refined && s.ask !== null && s.ask.typed === ask.typed ? pastOf(s.ask) : undefined;
  s.rows = found.rows;
  s.total = found.total;
  s.tiers = found.tiers;
  s.books = found.books;
  s.unsigned = found.unsigned;
  s.offered = found.offered;
  s.ask = found.asked;
  if (to === 1) keepSearch(pastOf(ask), before);
  if (to === 1) rename(step, pathOfAsk(ask), titleOfAsk(ask));
}

/** The words searched in place of those typed, said over the hits. */
const instead = computed(() => searchedInstead(saved.value.ask));

/** What was searched, its words to mark in a hit opened or read in its card. */
const foundBy = computed(() => searchedBy(saved.value.ask, saved.value.unsigned));

/** The hit opened last, marked when the person comes back to the search (listState.ts). */
const opened = useOpened<number>("search.opened");

/** A hit opens in the reader with the words that found it marked in it. */
function open(node: number): void {
  closeRefCard();
  opened.note(node);
  const from = tabs.active;
  const s = saved.value;
  const ask = s.ask;
  let read = node;
  const base = (page.value - 1) * PAGE;
  const found = foundBy.value;
  openTab("/node/" + node);
  openAt(found);
  if (ask === null || total.value === null) return;
  // the hit's tab follows the results: the next and previous from inside it (results.ts)
  followResults({
    ids: Object.fromEntries(rows.value.map((r, i) => [base + i, r.hit.node_id])),
    total: total.value,
    tiers: runs.value,
    size: PAGE,
    from,
    place: pathOfAsk(ask),
    reopen: () => {
      putSearch(activeTab(), s);
      setStateOf(tabs.active, "search.opened", read);
    },
    more: (offset) => guarded(async () => (await post("/v1/search", { ...ask.body, offset, limit: PAGE })).hits.map((h) => h.node_id)),
    seen: (at, n) => {
      if (s.ask !== ask) return;
      read = n;
      setStateOf(from, "search.opened", n);
      s.goto = Math.floor(at / PAGE) + 1;
    },
  });
}

/** A hit opened at all that is said of it («الحكم على الحديث»). */
function openSayings(node: number): void {
  sayingsOf.value = node;
  open(node);
}

/** A hit as the reference's card reads it: its whole text, large, the words searched marked (refCard.ts). */
function placeOf(h: Schemas["SearchHit"]): Place {
  return {
    node: h.node_id,
    links: [],
    book: h.book_title,
    part: h.part_num,
    page: h.page_num,
    number: h.numbering_print1?.trim() || null,
    large: true,
    searched: foundBy.value,
  };
}

/** The books a past search was made in, when they were not all of them: a book alone, or a scope there still is. */
const placeOfPast = (p: PastSearch): SearchPlace | undefined => searchPlaces(scopes.value, p.scope ?? null).find((x) => x.id === p.scope);
const pastPlace = (p: PastSearch): string => (p.book ? `في ${p.book.title}` : (placeOfPast(p)?.in ?? ""));

/** A search made before, searched again: its phrase with its options, its other phrases, the words it left out, and
 *  where it searched; and its topics and narrators in place of the form's when it had some (a phrase searched alone
 *  leaves the form's). */
async function searchAgain(p: PastSearch): Promise<void> {
  if (typeof p.scope === "number") await scopesRead;
  text.value = p.text;
  also.value = [...(p.also ?? [])];
  if (p.book) onlyBook.value = { ...p.book };
  else if (p.scope !== undefined) {
    onlyBook.value = null;
    scope.value = placeOfPast(p)?.id ?? null;
  }
  mode.value = p.mode;
  combine.value = p.combine;
  misspell.value = p.misspell;
  if (p.topics !== undefined || p.narrators !== undefined) {
    multi.topics = (p.topics ?? []).map((t) => ({ ...t }));
    multi.narrators = (p.narrators ?? []).map((n) => ({ ...n }));
  }
  excluded.value = (p.excluded ?? []).map((e) => ({ ...e }));
  void run();
}
/** How words are matched says nothing of a search of topics or narrators alone. */
const hasWords = (p: PastSearch): boolean => p.text !== "" || p.also !== undefined;
const pastTitle = (p: PastSearch): string => {
  const options = hasWords(p) ? [MODES.find((m) => m.value === p.mode)?.label, COMBINES.find((c) => c.value === p.combine)?.label, p.misspell ? "تجاوز الأخطاء الإملائية" : ""] : [];
  const what = p.text === "" ? "ابحث مرة أخرى" : `ابحث عن «${p.text}» مرة أخرى`;
  const more = [
    ...options,
    ...(p.also ?? []).map(alsoLabel),
    ...(p.topics ?? []).map((t) => `${topicLabel(t)}${t.only ? " (وحده)" : ""}`),
    ...(p.narrators ?? []).map(narratorLabel),
    ...(p.excluded ?? []).map(exclusionLabel),
    pastPlace(p),
  ].filter(Boolean).join("، ");
  return more === "" ? what : `${what}: ${more}`;
};

/** Searches what the form asks; a search asked while another runs replaces it (its answer, come late, is dropped). */
async function run(refined = false): Promise<void> {
  // what is typed in the fields of the other words counts, though not added yet
  takeTyped();
  if (!asks()) return;
  if (!app.status.search) {
    // the index is still being opened: the search starts by itself as soon as it is ready
    queued.value = true;
    return;
  }
  clearError();
  if (typeof scope.value === "number") await scopesRead;
  // another search: the hit opened from the last one is no longer where the person was
  opened.last.value = null;
  await fetchPage(1, askOfForm(), refined);
}

/** Another page of the hits of the search shown. */
async function turn(to: number): Promise<void> {
  if (busy.value || total.value === null) return;
  await fetchPage(to, saved.value.ask ?? askOfForm());
}

/** The tiers of the search shown, when it has more than one word. */
const runs = computed(() => tierRuns(saved.value.tiers, saved.value.ask?.body.text ?? ""));
/** The count said first: the nearest tier's, not the many texts with one of the words. */
const lead = computed(() => runs.value[0]);
/** How many, with its noun: the count, and what comes after it. */
const said = computed(() => (total.value === 0 ? [NO_RESULTS, ""] : countedParts(lead.value?.count ?? total.value ?? 0, RESULTS)));
/** The heading over the first hit of all would say the line of the count again; that some of the words are in what
 *  follows is not said there. */
function heading(i: number): TierRun | undefined {
  const at = (page.value - 1) * PAGE + i;
  return at === 0 && lead.value?.tier !== "some" ? undefined : headingAt(runs.value, at, i === 0);
}

/** Whether the phrase asked, of more than one word, is in none of the texts searched, by the nearest search. */
const phraseAbsent = computed(() => {
  const { ask, tiers } = saved.value;
  return ask !== null && severalWords(ask.body.text) && tiers?.[0]?.count === 0;
});
/** That what was asked is in no text, and where it was looked for; null when it was found (absent.ts). */
const absent = computed(() => {
  const { ask, books } = saved.value;
  if (ask === null || ask.body.text === "" || (!phraseAbsent.value && total.value !== 0)) return null;
  const narrowed = (ask.body.extra ?? []).length + ask.topics.length + ask.narrators.length + ask.excluded.length > 0;
  return absence(
    { books, book: ask.bookTitle, scope: places.value.find((p) => p.id === ask.scope) ?? null, narrowed },
    severalWords(ask.body.text) ? null : ask.body.text,
  );
});

/** What the search shown was narrowed to, said beside its count: «داخل موضوع «العلم» وأحاديث الراوي «مالك»». */
const within = computed(() => {
  const { topics = [], narrators = [] } = saved.value.ask ?? {};
  const all = [...topics.map((t) => `موضوع «${t.title}»`), ...narrators.map((n) => `أحاديث الراوي «${n.name}»`)];
  return all.length === 0 ? "" : `داخل ${all.join(" و")}`;
});
/** What was left out, said after it: «دون «الزكاة» و«الحج»». */
const without = computed(() => {
  const words = (saved.value.ask?.excluded ?? []).flatMap((e) => (e.any ? e.text.split(" ") : [e.text]));
  return words.length === 0 ? "" : `دون ${words.map((w) => `«${w}»`).join(" و")}`;
});
const narrowedTo = computed(() => [within.value, without.value].filter((x) => x !== "").join(" "));
/** What a click gives up to search the same words without it; nothing when they are all that was asked. */
const withoutLabel = computed(() => {
  const ask = saved.value.ask;
  if (ask === null || ask.words.length === 0 || within.value === "") return "";
  const several = ask.topics.length + ask.narrators.length > 1;
  return several ? "ابحث دون هذه الشروط" : ask.topics.length > 0 ? "ابحث دون الموضوع" : "ابحث دون الراوي";
});
/** How many there are without it, counted once the hits are shown: as the count beside it is, by the nearest tier, which
 *  is named when it is another. Not said when only some of the words would be found: that count tells nothing. */
const withoutCount = shallowRef("");
watch(
  () => (withoutLabel.value === "" ? null : saved.value.ask),
  async (ask) => {
    withoutCount.value = "";
    if (ask === null) return;
    const r = await post("/v1/search", { ...ask.body, subjects: [], narrators: [], offset: 0, limit: 1 }).catch(() => null);
    if (r === null || saved.value.ask !== ask) return;
    const first = tierRuns(r.tiers, ask.body.text)[0];
    if (first?.tier === "some") return;
    withoutCount.value = first === undefined || first.tier === lead.value?.tier ? num(first?.count ?? r.total) : `${num(first.count)} ${TIER_LABELS[first.tier]}`;
  },
  { immediate: true },
);
function searchWithout(): void {
  const words = text.value.trim() || (saved.value.ask?.typed ?? "");
  const others = also.value;
  const left = excluded.value;
  inNewStep(() => {
    text.value = words;
    also.value = others;
    excluded.value = left;
    multi.topics = [];
    multi.narrators = [];
  });
}

/** One word searched as it is written has its other forms in more texts («السواك»: بسواك, يستاك): how many are said beside
 *  the count, once the hits are shown, and one click searches them. Null when there are no more, or nothing to offer. */
const formsCount = shallowRef<number | null>(null);
watch(
  () => {
    const { ask } = saved.value;
    return ask !== null && ask.body.mode === "exact" && ask.body.text !== "" && !severalWords(ask.body.text) && (total.value ?? 0) > 0 ? ask : null;
  },
  async (ask) => {
    formsCount.value = null;
    if (ask === null) return;
    // the same search as a click on it makes
    const { extra = [], exclude = [], ...body } = ask.body;
    const stem = { mode: "stem", combine: "nearest" } as const;
    const all = { ...body, ...stem, extra: extra.map((c) => ({ ...c, ...stem })), exclude: exclude.map((c) => ({ ...c, mode: stem.mode })) };
    const r = await post("/v1/search", { ...all, offset: 0, limit: 1 }).catch(() => null);
    if (r !== null && saved.value.ask === ask && r.total > (total.value ?? 0)) formsCount.value = r.total;
  },
  { immediate: true, flush: "post" },
);
function searchForms(): void {
  mode.value = "stem";
  combine.value = "nearest";
  void run(true);
}

/** Another search in a new step of the tab (Back finds the one shown again): `form` sets what it asks, once the step is
 *  there. */
let nextForm: (() => void) | null = null;
function inNewStep(form: () => void): void {
  nextForm = form;
  // a search of no typed phrase stands at `/search` itself: another place makes the step, named after its own search
  go(activePath() === "/search" ? "/search/-" : "/search");
}
function searchOfNewStep(form: () => void): void {
  nextForm = null;
  form();
  void run();
}

/** The topics offered over the hits: those the words name, or those near words that are in no text. */
const topicsLabel = computed(() => (saved.value.offered[0]?.near ? "مواضيع قريبة:" : saved.value.offered.length > 1 ? "مواضيع:" : "موضوع:"));
/** The topic above one that has the title of another offered: «الشرب» of the drinks, or of the waters. */
const topicOver = (t: Schemas["TopicOffer"]): string =>
  saved.value.offered.some((o) => o.id !== t.id && o.title === t.title) ? (t.path.at(-1) ?? "") : "";

/** A topic offered, searched alone in a new step of the tab (Back finds the words again): with the words it would hide
 *  its texts that say it otherwise. The topics under it are searched too, as they are in its count. */
function searchTopic(t: Schemas["TopicOffer"]): void {
  inNewStep(() => {
    text.value = "";
    also.value = [];
    excluded.value = [];
    multi.narrators = [];
    multi.topics = [{ id: t.id, title: t.title, only: false }];
  });
}

/** What may find texts when none was found: only what the search did not have already, each done by a click. */
const advice = computed(() => {
  const ask = saved.value.ask;
  if (ask === null || total.value !== 0) return [];
  const { body } = ask;
  const words = body.text !== "";
  // topics and narrators are given up beside the count, above
  const phrases = (body.extra ?? []).length > 0;
  return [
    { id: "misspell", on: words && !body.misspell, label: "تجاوز الأخطاء الإملائية", set: () => (misspell.value = true) },
    { id: "nearest", on: severalWords(body.text) && body.combine !== "nearest", label: "الأقرب", set: () => (combine.value = "nearest") },
    { id: "root", on: words && body.mode !== "root", label: "الجذر", set: () => (mode.value = "root") },
    { id: "books", on: ask.scope !== null || ask.book !== null, label: "كل الكتب", set: () => { scope.value = null; onlyBook.value = null; } },
    { id: "excluded", on: ask.excluded.length > 0, label: "دون استبعاد شيء", set: () => (excluded.value = []) },
    { id: "alone", on: words && phrases, label: "دون الشروط", set: () => { also.value = []; excluded.value = []; multi.topics = []; multi.narrators = []; } },
  ].filter((a) => a.on);
});
function follow(a: { id: string; set: () => void }): void {
  a.set();
  void run(a.id !== "alone" && a.id !== "excluded");
}

/** Shows where a tier begins: its page, then its heading. */
async function toTier(t: TierRun): Promise<void> {
  const at = Math.floor(t.start / PAGE) + 1;
  pointerAtRest();
  if (at !== page.value) await turn(at);
  await nextTick();
  results.value?.querySelector(`[data-tier="${t.tier}"]`)?.scrollIntoView({ block: "start" });
}
const results = ref<HTMLElement | null>(null);

/** A search started elsewhere (`#/search/<words>` from the box at the top) runs at once; a step whose search was made
 *  already shows it (its words are those of the search made last in it, `rename`). */
async function fromRoute(): Promise<void> {
  const s = saved.value;
  if (s.ask !== null || s.busy) return;
  const [q, b] = route.value.params;
  const id = Number(b);
  if (b !== undefined && Number.isFinite(id)) {
    const book = await guarded(() => orNull(get("/v1/books/{id}", { id })));
    s.book = { id, title: book?.title ?? `#${ar(id)}` };
    if (saved.value !== s) return;
  }
  if (q !== undefined && q.trim() !== "") {
    if (text.value.trim() === "") text.value = q;
    void run();
  }
}
/** The page of the result read last from a hit's tab, when it is another: that page is shown, its hit marked. */
function toPageRead(): void {
  const { goto, ask } = saved.value;
  saved.value.goto = null;
  if (goto !== null && goto !== page.value && ask !== null) void fetchPage(goto, ask);
}
// another step of the tab, a search too: its own search
watch(
  () => tab.view[tab.at],
  () => {
    if (tabs.active !== tab.id || route.value.name !== "search") return;
    saved.value = stepSearch();
    shareConditions();
    if (nextForm !== null) return searchOfNewStep(nextForm);
    toPageRead();
    void fromRoute();
  },
);
watch(
  () => app.status.search,
  (ready) => {
    if (ready && queued.value) {
      queued.value = false;
      void run();
    }
  },
);
/** A criterion added from another screen (a topic from the reference screen): searched at once. */
function fromElsewhere(): void {
  if (!multi.pending) return;
  multi.pending = false;
  void run();
}
watch(() => multi.pending, fromElsewhere);
/** The words' box takes the cursor when the screen opens with no hits (hits shown again keep the page's keys). */
const textBox = ref<HTMLInputElement | null>(null);
onMounted(() => {
  if (total.value === null) textBox.value?.focus();
});
onMounted(async () => {
  toPageRead();
  await Promise.all([scopesRead, fromRoute()]);
  fromElsewhere();
});
</script>

<template>
  <section
    class="page"
    aria-label="بحث نصي"
    data-robotframework-id="search-screen"
  >
    <p
      v-if="!app.status.search"
      class="notice card"
      data-robotframework-id="search-unavailable"
    >
      <template v-if="app.status.search_pending">
        <i class="pi pi-spin pi-spinner" /> يجري تجهيز فهرس البحث، ثوانٍ قليلة…
      </template>
      <template v-else>
        فهرس البحث غير مفتوح: حدّد مساره في الإعدادات.
      </template>
    </p>
    <form
      class="box card"
      @submit.prevent="run()"
    >
      <div class="line">
        <input
          ref="textBox"
          v-model="text"
          class="field text"
          placeholder="اكتب كلمة أو أكثر…"
          aria-label="كلمات البحث"
          data-robotframework-id="search-text"
        >
        <button
          type="submit"
          class="btn"
          data-robotframework-id="search-run"
          :disabled="busy || !asks()"
          :aria-busy="busy"
        >
          <i :class="busy ? 'pi pi-spin pi-spinner' : 'pi pi-search'" />
          بحث
        </button>
        <button
          v-if="text !== '' || also.length > 0 || adding !== '' || filtered() || excluded.length > 0 || excluding !== '' || total !== null"
          type="button"
          class="btn btn-outlined tool"
          title="امسح العبارة والشروط كلها والنتائج، وابدأ من جديد"
          data-robotframework-id="search-clear"
          @click="startAnew"
        >
          امسح
        </button>
        <button
          type="button"
          class="btn btn-outlined tool"
          :aria-expanded="optionsOpen"
          aria-controls="search-options"
          title="عبارة أخرى، وكلمات تُستبعد، وراوٍ وموضوع، وكيف تُطابَق الكلمات"
          data-robotframework-id="search-options-toggle"
          @click="toggleOptions"
        >
          خيارات
          <i :class="optionsOpen ? 'pi pi-chevron-up' : 'pi pi-chevron-down'" />
        </button>
      </div>
      <div
        v-if="also.length || filtered() || excluded.length || unusualOptions.length"
        class="criteria"
        data-robotframework-id="search-criteria"
      >
        <span
          v-for="(t, i) in also"
          :key="'a' + t"
          class="chip cond"
          data-robotframework-id="search-criterion"
        >
          {{ alsoLabel(t) }}
          <button
            type="button"
            class="x"
            title="احذف هذا الشرط"
            :aria-label="'احذف الشرط ' + t"
            data-robotframework-id="search-criterion-drop"
            @click="dropAlso(i)"
          >
            <i class="pi pi-times" />
          </button>
        </span>
        <span
          v-for="t in multi.topics"
          :key="'t' + t.id"
          class="chip cond topic"
          data-robotframework-id="search-topic"
        >
          <i class="pi pi-sitemap" />
          {{ topicLabel(t) }}
          <button
            type="button"
            class="scope-toggle"
            :aria-label="t.only ? 'مع المواضيع المندرجة تحته' : 'الموضوع وحده دون ما تحته'"
            :title="t.only ? 'يُبحث في هذا الموضوع وحده: انقر ليشمل ما يندرج تحته' : 'يُبحث في هذا الموضوع وما يندرج تحته: انقر ليكون وحده'"
            data-robotframework-id="search-topic-only"
            @click="toggleOnly(t)"
          >
            {{ t.only ? "وحده" : "وما تحته" }}
          </button>
          <button
            type="button"
            class="x"
            title="احذف هذا الشرط"
            :aria-label="'احذف الشرط ' + topicLabel(t)"
            data-robotframework-id="search-topic-drop"
            @click="dropTopic(t.id)"
          >
            <i class="pi pi-times" />
          </button>
        </span>
        <span
          v-for="n in multi.narrators"
          :key="'n' + n.id"
          class="chip cond topic"
          data-robotframework-id="search-narrator"
        >
          <i class="pi pi-user" />
          <span :data-card-of="n.id">{{ narratorLabel(n) }}</span>
          <button
            type="button"
            class="x"
            title="احذف هذا الشرط"
            :aria-label="'احذف الشرط ' + narratorLabel(n)"
            data-robotframework-id="search-narrator-drop"
            @click="dropNarrator(n.id)"
          >
            <i class="pi pi-times" />
          </button>
        </span>
        <span
          v-for="(e, i) in excluded"
          :key="'x' + e.text"
          class="chip cond topic out"
          data-robotframework-id="search-excluded"
        >
          <i class="pi pi-ban" />
          {{ exclusionLabel(e) }}
          <button
            v-if="severalWords(e.text)"
            type="button"
            class="scope-toggle"
            :title="exclusionTitle(e)"
            :aria-label="exclusionTitle(e)"
            data-robotframework-id="search-excluded-any"
            @click="toggleAny(i)"
          >
            {{ e.any ? "أي كلمة منها" : "العبارة كلها" }}
          </button>
          <button
            type="button"
            class="x"
            title="احذف هذا الشرط"
            :aria-label="'احذف الشرط ' + exclusionLabel(e)"
            data-robotframework-id="search-excluded-drop"
            @click="dropExclusion(i)"
          >
            <i class="pi pi-times" />
          </button>
        </span>
        <OptionChips
          :options="unusualOptions"
          ids="search-chip"
          @drop="dropOption"
        />
      </div>
      <p
        v-if="onlyExcluded"
        class="only-out"
        role="status"
        data-robotframework-id="search-only-excluded"
      >
        <i class="pi pi-info-circle" />
        الاستبعاد يضيّق البحث ولا يكفي وحده: اكتب ما تبحث عنه، أو اختر موضوعًا أو راويًا.
      </p>
      <div
        v-if="optionsOpen"
        id="search-options"
        class="panel"
        data-robotframework-id="search-options"
      >
        <div class="fields">
          <div class="pair">
            <span class="muted">وفيه أيضًا</span>
            <input
              v-model="adding"
              class="field"
              type="text"
              autocomplete="off"
              aria-label="كلمة أو عبارة أخرى تكون في النتائج"
              placeholder="كلمة أو عبارة أخرى"
              title="تُعرض النصوص التي فيها هذه أيضًا، بالمطابقة المختارة"
              data-robotframework-id="search-also"
              @keydown.enter.prevent="take"
            >
          </div>
          <div class="pair">
            <span class="muted">وليس فيه</span>
            <input
              v-model="excluding"
              class="field"
              type="text"
              autocomplete="off"
              aria-label="كلمة أو عبارة لا تكون في النتائج"
              placeholder="كلمة أو عبارة"
              title="تُستبعد النصوص التي فيها هذه الكلمة أو العبارة، بالمطابقة المختارة"
              data-robotframework-id="search-exclude"
              @keydown.enter.prevent="take"
            >
          </div>
          <div class="pair">
            <span class="muted">من رواية</span>
            <FindPicker
              ids="search-narrator"
              label="راوٍ تُطلب أحاديثه"
              placeholder="راوٍ… اكتب بعض اسمه"
              :load="narratorList"
              :key-of="(n: NarratorEntry) => n.id"
              :text-of="(n: NarratorEntry) => n.name"
              :describe="describeNarrators"
              :card-of="(n: NarratorEntry) => n.id"
              @pick="pickNarrator"
            />
          </div>
          <div class="pair">
            <span class="muted">في موضوع</span>
            <FindPicker
              ids="search-topic"
              label="موضوع من شجرة المواضيع"
              placeholder="اكتب بعض عنوانه…"
              :load="subjectList"
              :key-of="(s: SubjectEntry) => s.id"
              :text-of="(s: SubjectEntry) => s.title"
              :sub-of="where"
              @pick="pickTopic"
            />
          </div>
        </div>
        <div class="options">
          <div class="option">
            <span
              id="search-mode-label"
              class="muted"
            >المطابقة</span>
            <ChoiceBar
              :model-value="mode"
              :options="MODES"
              ids="search-mode"
              small
              aria-labelledby="search-mode-label"
              data-robotframework-id="search-mode"
              @update:model-value="choose('mode', $event)"
            />
          </div>
          <div class="option">
            <span
              id="search-combine-label"
              class="muted"
            >الكلمات</span>
            <ChoiceBar
              :model-value="combine"
              :options="COMBINES"
              ids="search-combine"
              small
              aria-labelledby="search-combine-label"
              data-robotframework-id="search-combine"
              @update:model-value="choose('combine', $event)"
            />
          </div>
          <label class="switch">
            <input
              v-model="misspellChosen"
              type="checkbox"
              role="switch"
              class="toggle"
              data-robotframework-id="search-misspell"
            >
            <span>تجاوز الأخطاء الإملائية</span>
          </label>
        </div>
      </div>
    </form>
    <p
      v-if="absent"
      class="absent"
      data-robotframework-id="search-absent"
    >
      {{ absent }}
    </p>
    <p
      v-if="total !== null && saved.offered.length > 0"
      class="topics"
      data-robotframework-id="search-topics"
    >
      <span class="muted">{{ topicsLabel }}</span>
      <button
        v-for="t in saved.offered"
        :key="t.id"
        type="button"
        class="chip"
        :title="`اعرض نصوص هذا الموضوع: ${[...t.path, t.title].join(' › ')}`"
        data-robotframework-id="search-topic-offered"
        @click="searchTopic(t)"
      >
        <i class="pi pi-sitemap" />
        <span class="name">{{ t.title }}<template v-if="topicOver(t)"> ({{ topicOver(t) }})</template></span>
        <span class="num">({{ num(t.count) }})</span>
      </button>
    </p>
    <p
      v-if="total !== null && instead !== null"
      class="unsigned"
      data-robotframework-id="search-shorter"
    >
      <i class="pi pi-info-circle" />
      {{ shorterLine(saved.ask?.typed ?? "", instead) }}
    </p>
    <p
      v-if="total !== null && saved.unsigned.length > 0"
      class="unsigned"
      data-robotframework-id="search-unsigned"
    >
      <i class="pi pi-info-circle" />
      {{ unsignedLine(saved.unsigned, instead ?? saved.ask?.typed ?? "") }}
    </p>
    <p
      v-if="total !== null || scope !== null || onlyBook"
      class="summary"
    >
      <span
        v-if="total === null"
        class="muted"
      >البحث</span>
      <span
        v-else-if="lead?.tier === 'some'"
        class="muted"
      >أقرب النصوص إلى «{{ saved.ask?.words.join(" + ") }}»{{ narrowedTo ? " " + narrowedTo : "" }}:</span>
      <template v-else>
        <b
          class="num"
          data-robotframework-id="search-total"
          :data-value="lead?.count ?? total"
        >{{ said[0] }}</b>
        <span class="muted">{{ said[1] ? ` ${said[1]} ` : " " }}{{ lead ? TIER_LABELS[lead.tier] + " " : "" }}{{ saved.ask?.words.length ? `لـ «${saved.ask.words.join(" + ")}» ` : "" }}{{ narrowedTo }}</span>
      </template>
      <button
        v-if="withoutLabel"
        type="button"
        class="without"
        data-robotframework-id="search-without"
        @click="searchWithout"
      >
        {{ withoutLabel }}{{ withoutCount === "" ? "" : ` (${withoutCount})` }}
      </button>
      <SearchBooks
        class="books"
        :places="places"
        :scope="scope"
        :book="onlyBook"
        @scope="searchIn"
        @book="searchIn(scope, $event)"
      />
      <button
        v-if="formsCount !== null"
        type="button"
        class="without"
        title="ابحث بالجذع: الكلمة وما يشتق من جذعها"
        data-robotframework-id="search-forms"
        :data-value="formsCount"
        @click="searchForms"
      >
        ومع صورها الأخرى: {{ num(formsCount) }}
      </button>
      <span
        v-if="runs.length > 1"
        class="muted then"
      >
        ثم
        <button
          v-for="t in runs.slice(1)"
          :key="t.tier"
          type="button"
          class="to-tier"
          :title="`اذهب إلى أول ما ${TIER_LABELS[t.tier]}`"
          data-robotframework-id="search-to-tier"
          @click="toTier(t)"
        >{{ num(t.count) }} {{ TIER_LABELS[t.tier] }}</button>
      </span>
    </p>
    <p
      v-if="total === null && !busy && pastSearches.items.length > 0"
      class="past"
      data-robotframework-id="search-past"
    >
      <span class="muted">بحث سابق:</span>
      <button
        v-for="(p, i) in pastSearches.items"
        :key="i"
        type="button"
        class="chip"
        :title="pastTitle(p)"
        data-robotframework-id="search-past-item"
        @click="searchAgain(p)"
      >
        <i class="pi pi-history" />
        {{ p.text }}
        <span
          v-for="t in p.also ?? []"
          :key="'a' + t"
          class="tag cut-end"
          data-robotframework-id="search-past-also"
        >{{ alsoLabel(t) }}</span>
        <span
          v-for="t in p.topics ?? []"
          :key="'t' + t.id"
          class="tag cut-end"
          data-robotframework-id="search-past-tag"
        ><i class="pi pi-sitemap" />{{ t.title }}{{ t.only ? " (وحده)" : "" }}</span>
        <span
          v-for="n in p.narrators ?? []"
          :key="'n' + n.id"
          :data-card-of="n.id"
          class="tag cut-end"
          data-robotframework-id="search-past-tag"
        ><i class="pi pi-user" />{{ n.name }}</span>
        <span
          v-for="e in p.excluded ?? []"
          :key="'x' + e.text"
          class="tag cut-end"
          data-robotframework-id="search-past-out"
        ><i class="pi pi-ban" />{{ exclusionLabel(e) }}</span>
        <span
          v-if="pastPlace(p) !== ''"
          class="tag cut-end"
          data-robotframework-id="search-past-place"
        >{{ pastPlace(p) }}</span>
        <span
          v-for="o in hasWords(p) ? unusual(p) : []"
          :key="o.option"
          class="tag cut-end"
          data-robotframework-id="search-past-option"
        >{{ o.label }}</span>
      </button>
    </p>
    <div
      v-if="total === 0"
      class="near"
      data-robotframework-id="search-advice"
    >
      <template v-if="advice.length > 0">
        <span class="muted">أعد البحث مع:</span>
        <button
          v-for="a in advice"
          :key="a.id"
          type="button"
          class="chip"
          :data-robotframework-id="'search-advice-' + a.id"
          @click="follow(a)"
        >
          {{ a.label }}
        </button>
      </template>
      <span
        v-else
        class="muted"
      >جرّب كلمة أخرى، أو كلمات أقلّ.</span>
    </div>
    <ol
      ref="results"
      class="results"
      data-robotframework-id="search-results"
    >
      <li
        v-for="(r, i) in rows"
        :key="r.hit.node_id"
      >
        <TierHeading
          v-if="heading(i)"
          :run="heading(i)!"
        />
        <div class="hit card">
          <a
            class="hit-text"
            :class="{ opened: opened.is(r.hit.node_id) }"
            :href="'#/node/' + r.hit.node_id"
            data-robotframework-id="search-hit"
            @mouseenter="enterRef(placeOf(r.hit), $event.currentTarget as Element)"
            @mouseleave="leaveRef"
            @focus="enterRef(placeOf(r.hit), $event.currentTarget as Element, true)"
            @blur="leaveRef"
            @click.prevent="open(r.hit.node_id)"
          >
            <span class="meta">
              <span class="chip">{{ r.hit.book_title }}</span>
              <span
                v-if="r.hit.numbering_print1?.trim()"
                class="muted num"
              >حديث {{ ar(r.hit.numbering_print1.trim()) }}</span>
              <span
                v-if="r.hit.page_num !== null"
                class="muted num"
              >{{ r.hit.part_num !== null ? `ج ${ar(r.hit.part_num)} · ` : "" }}ص {{ ar(r.hit.page_num) }}</span>
              <SoundnessLine
                v-if="!r.past"
                :hadith="r.hit.node_id"
                place="book"
              />
            </span>
            <span
              v-if="r.hit.heading"
              class="head"
              data-digits="book"
            >{{ r.hit.heading }}</span>
            <span
              v-if="r.parts.length"
              class="snippet"
              data-digits="book"
            ><template
              v-for="(p, j) in r.parts"
              :key="j"
            ><mark v-if="p.hit">{{ p.text }}</mark><template v-else>{{ p.text }}</template></template></span>
          </a>
          <SoundnessLine
            v-if="!r.past"
            class="soundness"
            :hadith="r.hit.node_id"
            place="hit"
            @sayings="openSayings"
          />
        </div>
      </li>
    </ol>
    <ListPager
      :page="page"
      :total="total ?? 0"
      :size="PAGE"
      :busy="busy"
      label="صفحات النتائج"
      data-robotframework-id="search-pager"
      @update:page="turn"
    />
  </section>
</template>

<style scoped>
.absent {
  margin: 1.1rem 0.25rem 0;
  font-size: 1.15rem;
  font-weight: 700;
}
/* one line, whatever the titles: the hits are moved down by it alone */
.topics {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  margin: 0.7rem 0.25rem 0;
}
.topics .muted {
  flex: none;
}
.topics button.chip {
  display: flex;
  align-items: center;
  min-width: 0;
}
.topics .name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.topics .num {
  flex: none;
  margin-inline-start: 0.3rem;
}
.unsigned {
  margin: 0.8rem 0.25rem 0;
}
.unsigned .pi {
  color: var(--accent);
}
.past {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.4rem;
}
.past {
  margin: 0.8rem 0.25rem 1rem;
}
.topics button.chip,
.near button.chip,
.past button.chip {
  cursor: pointer;
  border: 1px solid transparent;
  font: inherit;
}
.topics button.chip:hover,
.topics button.chip:focus-visible,
.near button.chip:hover,
.near button.chip:focus-visible,
.past button.chip:hover,
.past button.chip:focus-visible {
  border-color: var(--accent);
}
.topics .pi,
.past .pi {
  font-size: 0.75em;
  margin-inline-end: 0.25rem;
  opacity: 0.7;
}
/* a past search's topic or narrator: small, after its phrase */
.past .tag {
  display: inline-block;
  vertical-align: middle;
  max-width: 12rem;
  margin-inline-start: 0.3rem;
  padding: 0 0.4rem;
  border-radius: 999px;
  background: var(--surface);
  color: var(--text);
  font-size: 0.85em;
}
.notice {
  padding: 0.8rem 1rem;
  margin-bottom: 1rem;
}
.box {
  padding: 0.8rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.9rem;
}
.line {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
}
.line .text {
  flex: 1 1 18rem;
  min-width: 0;
  font-family: var(--text-font);
  font-size: 1.35rem;
  padding: 0.3rem 1rem;
}
/* the tools say what they do: words beside the sign, an edge as strong as the words */
.tool {
  flex: none;
  white-space: nowrap;
}
.panel,
.fields {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 0.8rem 1.6rem;
}
.fields {
  grid-template-columns: repeat(auto-fit, minmax(min(24rem, 100%), 1fr));
}
/* a field with its name before it */
.pair {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 0.4rem 0.6rem;
  min-width: 0;
}
.pair > .muted {
  flex: none;
  min-width: 4.6rem;
}
.pair > .field {
  flex: 1 1 12rem;
  min-width: 0;
}
.only-out {
  margin: 0;
  color: var(--text);
}
.only-out .pi {
  color: var(--warn);
}
.options {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem 2rem;
  align-items: center;
}
.options label,
.options .option {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  max-width: 100%;
}
.options .field {
  min-width: 0;
}
.switch {
  cursor: pointer;
}
.criteria {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
/* what the hits do not have: another colour than what they have */
.chip.out {
  background: transparent;
  border: 1px solid var(--warn);
  color: var(--text);
}
.chip.out > .pi {
  color: var(--warn);
}
.topic .pi-user,
.topic .pi-ban,
.topic .pi-sitemap {
  font-size: 0.75rem;
  margin-inline-end: 0.3rem;
}
.books {
  margin-inline-start: 0.6rem;
}
.scope-toggle {
  all: unset;
  cursor: pointer;
  margin-inline-start: 0.4rem;
  padding: 0 0.45rem;
  border-radius: 999px;
  font-size: 0.8rem;
  border: 1px solid var(--border);
  color: var(--text-2);
}
.scope-toggle:hover,
.scope-toggle:focus-visible {
  border-color: var(--accent);
  color: var(--accent);
}
.summary {
  margin: 1.1rem 0.25rem 0.6rem;
  font-size: 1.05rem;
}
.without {
  all: unset;
  margin-inline-start: 0.6rem;
  cursor: pointer;
  color: var(--accent);
  font-size: 0.9rem;
}
.without:hover,
.without:focus-visible {
  text-decoration: underline;
}
.then {
  margin-inline-start: 0.75rem;
  font-size: 0.9rem;
}
.to-tier {
  all: unset;
  cursor: pointer;
}
.to-tier + .to-tier::before {
  content: "، ";
}
.to-tier:hover,
.to-tier:focus-visible {
  color: var(--accent);
  text-decoration: underline;
}
.results {
  list-style: none;
  padding: 0;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}
.hit:hover {
  border-color: var(--accent);
}
.hit-text {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  padding: 0.8rem 1.1rem;
  border-radius: var(--radius);
  color: var(--text);
}
.hit-text:hover {
  text-decoration: none;
}
/* the hit opened last is marked around the whole card, its line of soundness too */
.hit:has(> .opened) {
  outline: 2px solid var(--opened);
  outline-offset: -2px;
}
.hit-text.opened:not(:focus-visible) {
  outline-color: transparent;
}
/* inside the card, under its text, and not a part of what opens the hit */
.soundness {
  padding: 0 1.1rem 0.6rem;
  margin-top: -0.4rem;
}
.meta {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  font-size: 0.9rem;
}
.head {
  font-family: var(--text-font);
  font-weight: 700;
  font-size: 1.2rem;
}
.snippet {
  font-family: var(--text-font);
  font-size: 1.2rem;
  line-height: 2;
  color: var(--text-2);
}
mark {
  background: var(--mark);
  color: inherit;
  border-radius: 4px;
  padding: 0 0.15em;
}
</style>
