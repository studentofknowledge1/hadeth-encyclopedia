<script lang="ts">
import { shallowRef } from "vue";
import type { Filterable } from "../arabic";
import { narratorList, type NarratorEntry } from "../names";

/** The 30,087 narrators, read once a session, with all they are found by folded for the filter (names.ts). */
const names = shallowRef<Filterable<NarratorEntry> | null>(null);
</script>

<script setup lang="ts">
import { vEscapeClears } from "../escapeClears";
import { computed, nextTick, onMounted, reactive, ref, watch } from "vue";
import { get, orNull, type Schemas } from "../api";
import { go, open, route } from "../router";
import { nameTab, tabState } from "../tabs";
import { useOpened } from "../listState";
import { filterable, filterBy, has } from "../arabic";
import { latest } from "../latest";
import type { Searched } from "../marks";
import { ar, num } from "../prefs";
import { guarded } from "../store";
import PieceText from "./PieceText.vue";
import GradeDot from "./GradeDot.vue";
import TermText from "./TermText.vue";
import { gradeOfNarrator, type Verdict, verdictText } from "../grade";
import NarratorName from "./NarratorName.vue";
import PillBar from "./PillBar.vue";
import ChoiceBar from "./ChoiceBar.vue";
import NodeList from "./NodeList.vue";
import NoMatch from "./NoMatch.vue";
import ListPager from "./ListPager.vue";
import { pageOf, usePager } from "../pager";
import CriticSayings from "./CriticSayings.vue";
import { type CriticGroup, type CriticRun, type ShownSaying, criticName, sayingKey } from "../sayings";
import ReferenceLink from "./ReferenceLink.vue";
import { searchWithNarrator } from "../multiSearch";
import { keepNarrator, recentNarrators } from "../recentNarrators";

type Narrator = Schemas["Narrator"];
type FormCount = Schemas["FormCount"];
/** An entry of his biography in a book, with where it is (cited and opened as a saying's reference). */
type BiographyEntry = Schemas["BiographyEntry"];

type Cell = Schemas["Cell"];

// the list's filter, the narrator's sub-tab and his lists' filters are the tab's: they are found again when it is
// shown again; the sub-tab and the lists' filters start over for another narrator only. The list's filter is carried
// to the narrator opened from it (another step of the tab): his card beside the names found, his own name marked among
// them, and the next one a click away
const filter = tabState("narrators.filter", "", true);
const current = ref<Narrator | null>(null);
const tab = tabState("narrators.tab", "data");
const shownId = tabState<number | null>("narrators.id", null);
/** A teacher or a student: `words`, Ibn Hajar's own words on him in the Taqrib, none when it has none; his الشهرة,
 *  الكنية and الطبقة as the narrator's record has them ("" when it has none). */
interface Person {
  id: number; name: string; lineage: string; death: string; count: string; fame: string; kunya: string; tabaqa: string;
  grade?: Verdict; words?: string | null;
}
interface BookCount { id: number; title: string; count: number }
/** A saying shown (a text with all its references), with the critic it is under: the list is read a page at a time,
 *  and a page draws a critic's heading over each run of his sayings. */
type Saying = ShownSaying & { group: number };

/** The critics' sayings as the API gives them (by critic, «ترتيب بالتوثيق», each text once), one row a text. */
function sayingRows(groups: readonly CriticGroup[]): Saying[] {
  return groups.flatMap((g, group) => g.sayings.map((s) => ({ ...s, group })));
}

type Classification = Schemas["Classification"];
type RelatedNarrator = Schemas["RelatedNarrator"];
/** The second narrators a saying of a classification names, as the line under it shows them: «عن» the ones on the
 *  upper side (`is_teacher`: those he narrates from, or is said to), «مع» the others, with «قبل الاختلاط» or «بعد
 *  الاختلاط» when the row says it; each narrator once a line. */
function relatedOf(c: Classification, s: ShownSaying): { label: string; title: string; people: RelatedNarrator[] }[] {
  const seen = new Set<number>();
  const people = c.narrators.filter((n) => s.say_ids.includes(n.say_id) && !seen.has(n.narrator_id) && seen.add(n.narrator_id));
  const upper = people.filter((n) => n.is_teacher && !n.reserve);
  const others = people.filter((n) => !n.is_teacher || n.reserve);
  return [
    { label: "عن", title: "من يروي عنهم في هذه المسألة (من فوقه في الإسناد)", people: upper },
    { label: "مع", title: "راوٍ آخر يذكره القول في هذه المسألة", people: others },
  ].filter((p) => p.people.length > 0);
}
/** A classification's sayings, under their critics. */
const classRuns = (c: Classification): CriticRun[] =>
  c.groups.map((g) => ({ key: g.sayings.map(sayingKey).join(" "), group: g, sayings: g.sayings }));
/** How many texts a classification shows. */
const textsOf = (c: Classification): number => c.groups.reduce((n, g) => n + g.sayings.length, 0);
/** Brings a classification's heading to the top of the view. */
function toClass(i: number): void {
  document.querySelectorAll<HTMLElement>(".class")[i]?.scrollIntoView({ block: "start", behavior: "smooth" });
}
const teachers = ref<Person[]>([]);
const students = ref<Person[]>([]);
const books = ref<BookCount[]>([]);
/** The books opened in «الروايات» (the tab's: found again when it is shown again), and the hadiths of each book asked
 *  for: its node ids, «failed» when they could not be read (the texts are read by the list, a page at a time). */
const openBooks = tabState<number[]>("narrators.openBooks", []);
const bookHadiths = ref(new Map<number, number[] | "failed">());
/** The teachers and students whose count was opened on their hadiths with the narrator (the tab's), as
 *  «teachers:<id>» or «students:<id>», and the hadiths of each pair asked for: its node ids, «failed» when they
 *  could not be read. */
type PeopleTab = "teachers" | "students";
const openPeople = tabState<string[]>("narrators.openPeople", []);
const pairHadiths = ref(new Map<string, number[] | "failed">());
type PairForm = Schemas["PairForm"];
/** The forms of transmission of each opened pair (keyed as `pairHadiths`), the most hadiths first: the student's
 *  حدثنا, عن … from the teacher in the chains of their hadiths. */
const pairForms = ref(new Map<string, PairForm[]>());
/** The form chosen in each opened pair's hadiths (the tab's), "" for all of them; the pairs whose bar of forms is
 *  opened whole. */
const pairForm = tabState<Record<string, string>>("narrators.pairForm", {});
const allForms = ref(new Set<string>());
const formKey = (f: PairForm): string => (f.form_id === null ? "none" : String(f.form_id));
type TypeName = Schemas["TypeName"];
type PairRelations = Schemas["PairRelations"];
/** The narrators he has classifications with, either way, and their types: the tags of the teachers' and students'
 *  rows. */
const relationPairs = ref(new Map<number, TypeName[]>());
/** The classification opened under a teacher's or a student's row (the tab's), as «<list>:<id>:<type>», "" for none;
 *  and the classifications between him and each man asked for, «failed» when they could not be read. */
const openRelation = tabState("narrators.openRelation", "");
const pairRelations = ref(new Map<number, PairRelations | "failed">());
const relationKey = (list: PeopleTab, other: number, type: number): string => `${list}:${other}:${type}`;
/** A type's name on a row's tag, short: the row has room for a word or two («الإرسال» → «إرسال»); the whole name on
 *  hover and over the sayings. */
const SHORT_TYPES: Record<string, string> = {
  "الاختلاط": "اختلاط", "الإرسال": "إرسال", "الإدراك": "إدراك", "التدليس": "تدليس", "إثبات سماع الراوي": "إثبات سماع",
  "الاختلاف في سماع الراوي": "اختلاف في السماع", "التضعيف الضمني": "تضعيف ضمني", "التوثيق الضمني": "توثيق ضمني",
  "التوثيق الاستثنائي": "توثيق استثنائي", "التضعيف الاستثنائي": "تضعيف استثنائي", "المفاضلة بين الرواة": "مفاضلة",
  "المفاضلة بين الرواة في راو": "مفاضلة في راوٍ", "المفاضلة بين الرواة في بلد": "مفاضلة في بلد",
};
const shortType = (t: TypeName): string => SHORT_TYPES[t.name ?? ""] ?? t.name ?? "";
const pairKey = (list: PeopleTab, other: number): string => `${list}:${other}`;
/** Counts the narrators shown: a book's hadiths that arrive for an earlier one are dropped. */
let shownCount = 0;
const criticGroups = ref<CriticGroup[]>([]);
const sayings = computed(() => sayingRows(criticGroups.value));
/** The hadiths that mention him in what they tell and whose chains do not hold him («ذُكر في المتن»): node ids, shown
 *  apart from his narrations, whose texts the list reads a page at a time. Those that name him in a further chain, a
 *  follow-up or for his own saying are the answer's `others`, each with its kind, and are not shown. */
const mentions = ref<number[]>([]);
/** The forms of his name («صور الورود»), one per form with its counts summed, the most frequent first. */
const forms = ref<FormCount[]>([]);
/** The forms whose count was opened on their hadiths (the tab's), by form id, and the hadiths of each form asked for:
 *  its node ids, «failed» when they could not be read (the texts are read by the list, a page at a time). */
const openForms = tabState<number[]>("narrators.openForms", []);
const formHadiths = ref(new Map<number, number[] | "failed">());
/** His biography entries in the order of their authors' death, earliest first. */
const biography = ref<BiographyEntry[]>([]);
/** His classifications («تصنيفات خاصة»): the relation types with their sayings and the narrators they name. */
const classes = ref<Classification[]>([]);
/** The texts shown in «تصنيفات خاصة», the tab's count (a saying of two types is shown, and counted, under each). */
const classTexts = computed(() => classes.value.reduce((n, c) => n + textsOf(c), 0));
/** Which lists of the narrator shown have arrived (a list still coming is not shown as empty). */
const loaded = reactive({
  teachers: false, students: false, books: false, mentions: false, sayings: false, forms: false, relations: false, biography: false,
  pairs: false,
});

const matching = computed(() => (names.value === null ? [] : filterBy(names.value, filter.value)));
/** The list is read a page at a time (pager.ts): another filter starts again from the first page, and a narrator
 *  reached from a link turns it to his page. */
const namesPager = usePager(undefined, [filter]);
/** Whether the narrator shown is kept at the head of a page he is not on: until the filter is emptied. */
const pinned = ref(true);
const namesList = ref<HTMLElement | null>(null);
// the filter emptied goes back to where the list starts: its first page, from its top, nobody kept at its head;
// his card stays beside it
watch(filter, (f) => {
  if (f.trim() !== "") return;
  pinned.value = false;
  void nextTick(() => {
    if (namesList.value) namesList.value.scrollTop = 0;
  });
});
const shown = computed(() => {
  const rows = [...pageOf(matching.value, namesPager)];
  const at = current.value;
  // a narrator reached from a link stays visible in the list, wherever he is in the alphabet
  if (at && pinned.value && !rows.some((r) => r.id === at.id)) {
    const place = names.value?.items.findIndex((n) => n.id === at.id) ?? -1;
    const found = names.value?.items[place];
    if (found !== undefined && has(names.value?.keys[place], filter.value)) rows.unshift(found);
  }
  return rows;
});
/** The narrator opened last (in another tab) from the narrator shown (his teachers, students, classifications),
 *  marked when the person comes back (listState.ts). */
const opened = useOpened<number>("narrators.opened");
/** The narrators opened last, offered above the list while its filter is empty (not the one shown). */
const recentShown = computed(() =>
  filter.value.trim() === "" ? recentNarrators.items.filter((r) => r.id !== current.value?.id) : []);
function openNarrator(id: number): void {
  opened.note(id);
  open(`/narrator/${id}`);
}
const sayingFilter = tabState("narrators.sayingFilter", "");
const peopleFilter = tabState("narrators.peopleFilter", "");
const sayingList = computed(() =>
  filterable(sayings.value, (s) => [criticName(criticGroups.value[s.group]), s.text ?? "", ...s.refs.map((r) => r.book_title ?? "")]));
const shownSayings = computed(() => filterBy(sayingList.value, sayingFilter.value, { keepOrder: true }));
/** The sayings on him (140 on al-A'mash) a page at a time too, from the first for another filter or narrator. */
const sayingsPager = usePager(undefined, [sayingFilter, shownId]);
const sayingsTop = ref<HTMLElement | null>(null);
/** The page's sayings in runs of one critic, each run under his heading (again at the top of a page that goes on
 *  with him). */
const sayingRuns = computed(() => {
  const runs: (CriticRun & { sayings: Saying[] })[] = [];
  for (const s of pageOf(shownSayings.value, sayingsPager)) {
    const last = runs.at(-1);
    if (last !== undefined && last.group === criticGroups.value[s.group]) last.sayings.push(s);
    else runs.push({ key: sayingKey(s), group: criticGroups.value[s.group], sayings: [s] });
  }
  return runs;
});
/** The order of the teachers and the students (the tab's): the most hadiths of the pair first (the default; a tie by
 *  name), or by name. */
type PeopleSort = "count" | "name";
const PEOPLE_SORTS = [
  { value: "count", label: "الأكثر رواية", title: "الأكثر أحاديث أولًا" },
  { value: "name", label: "الاسم", title: "على حروف المعجم" },
] as const satisfies readonly { value: PeopleSort; label: string; title: string }[];
const peopleSort = tabState<PeopleSort>("narrators.peopleSort", "count");
const byName = new Intl.Collator("ar");
const hadithsOf = (p: Person): number => Number(p.count) || 0;
const sortPeople = (people: Person[]): Person[] =>
  [...people].sort((a, b) =>
    (peopleSort.value === "count" ? hadithsOf(b) - hadithsOf(a) : 0) || byName.compare(a.name, b.name));
// found by his name, his lineage, his الشهرة or his الكنية (as the chains often name him)
const teacherList = computed(() => filterable(sortPeople(teachers.value), (p) => [p.name, p.lineage, p.fame, p.kunya]));
const studentList = computed(() => filterable(sortPeople(students.value), (p) => [p.name, p.lineage, p.fame, p.kunya]));
const shownTeachers = computed(() => filterBy(teacherList.value, peopleFilter.value));
const shownStudents = computed(() => filterBy(studentList.value, peopleFilter.value));
/** The list of «روى عن» (the teachers of the API) or «روى عنه» (its students), whichever tab is shown. Said so and not
 *  «الشيوخ» and «التلاميذ»: a man narrates from his student too, and may be in both. */
const peopleTab = computed<PeopleTab>(() => (tab.value === "students" ? "students" : "teachers"));
const shownPeople = computed(() => (peopleTab.value === "teachers" ? shownTeachers.value : shownStudents.value));
/** The teachers or students are read a page at a time, the most hadiths first (pager.ts): 1,494 rows at once held
 *  the window 435 ms. The filter finds in all of them; another list, filter or order
 *  starts again from the first page. */
const peoplePager = usePager(undefined, [peopleTab, peopleFilter, peopleSort, shownId]);
const drawnPeople = computed(() => pageOf(shownPeople.value, peoplePager));
const countOf = (ready: boolean, n: number): string | undefined => (ready ? num(n) : undefined);
/** His hadiths in all the books (those whose chains hold him, as the teachers' and students' counts): each hadith is
 *  of one book, so the books' counts add up to them, the count of his header too. */
const hadithTotal = computed(() => books.value.reduce((n, b) => n + b.count, 0));
const tabs = computed(() => [
  { value: "data", label: "الترجمة", id: "narrator-tab-data" },
  { value: "teachers", label: "روى عن", count: countOf(loaded.teachers, teachers.value.length), id: "narrator-tab-teachers" },
  { value: "students", label: "روى عنه", count: countOf(loaded.students, students.value.length), id: "narrator-tab-students" },
  { value: "books", label: "الروايات", count: countOf(loaded.books, hadithTotal.value), id: "narrator-tab-books" },
  // the hadiths that only mention him, apart from his narrations: a tab only when there are some
  ...(loaded.mentions && mentions.value.length > 0
    ? [{ value: "mentions", label: "ذُكر في المتن", count: num(mentions.value.length), id: "narrator-tab-mentions" }]
    : []),
  { value: "sayings", label: "أقوال العلماء", count: countOf(loaded.sayings, sayings.value.length), id: "narrator-tab-sayings" },
  { value: "forms", label: "صور الورود", id: "narrator-tab-forms" },
  { value: "relations", label: "تصنيفات خاصة", count: countOf(loaded.relations, classTexts.value), id: "narrator-tab-relations" },
  { value: "biography", label: "ترجمته في الكتب", id: "narrator-tab-biography" },
]);

const fields = computed((): [string, string | number][] => {
  const n = current.value;
  if (n === null) return [];
  const rows: [string, string | number | null][] = [
    ["الاسم", n.name], ["الشهرة", n.fame_name], ["الكنية", n.kunya], ["اللقب", n.laqab], ["النسب", n.nasab],
    ["الطبقة", n.tabaqa], ["الولادة", n.birth_year], ["الوفاة", n.death_year], ["مدينة الولادة", n.birth_city],
    ["مدينة الوفاة", n.death_city], ["مدينة الإقامة", n.living_city],
    // his journey, after the cities
    ["بلد الرحلة", tidyList(n.journey_city)], ["تاريخ الرحلة", tidyList(n.journey_date)],
    ["صلة القرابة", n.kinship], ["المذهب", n.madhhab],
    ["مرتبته عند ابن حجر", n.rank_ibn_hajar], ["مرتبته عند الذهبي", n.rank_dhahabi], ["عدد أحاديثه", n.hadiths_count],
  ];
  return rows.flatMap(([k, v]) => (v === null || v === "" ? [] : [[k, v] as [string, string | number]]));
});

/** The shapes a form's count sums, on hover, when it has more than one: «الأعمش ١٠٬٥٣٧، والأعمش ١٧٣، …». */
const shapesTitle = (f: FormCount): string | undefined =>
  f.shapes.length > 1 ? "منها: " + f.shapes.map((x) => `${x.shape ?? f.text ?? ""} ${num(x.frequency)}`).join("، ") : undefined;
/** What marks a form in the listed hadiths' extracts (each extract is taken around it, in the chain when the text of the
 *  hadith does not have it): his name's link in them. */
const formLink = (f: FormCount): Searched | null =>
  current.value === null ? null : { label: f.text ?? "", link: { tag: "راوي", id: current.value.id } };
/** His name in the hadiths that mention him: each extract is the words round it. */
const mentionLink = computed((): Searched | null =>
  current.value === null
    ? null
    : { label: current.value.short_name ?? current.value.name ?? "", link: { tag: "راوي", id: current.value.id } },
);
/** A form's count on hover: the shapes it sums (when more than one), and what pressing it opens. */
const formTitle = (f: FormCount): string =>
  [shapesTitle(f), "الأحاديث التي ورد فيها اسمه بهذه الصورة"].filter((x) => x !== undefined).join("\n");

/** A death year as a list shows it: «ت», each year and its «هـ» kept together, so only a list of variants wraps, at its
 *  commas. */
const died = (death: string): string => (death ? "ت\u00a0" + ar(death).replace(/ +هـ/g, "\u00a0هـ") : "");
/** A cell of the record as one line: its runs of spaces one, «,» and «،» written «، » (the record writes a kunya's
 *  variants «أبو عبد الرحمن ,  ويقال:   أبو عبد الله»). */
const tidy = (v: Cell | undefined): string =>
  String(v ?? "").replace(/\s+/g, " ").replace(/ ?[,،] ?/g, "، ").replace(/ ?: ?/g, ": ").trim();
/** A list of the record (or a cell of comma-separated clauses) as one line, tidied as a cell, its empty items dropped
 *  and a vowel mark the record left before a word: Adam's journey «الكوفة ,  والبصرة ,  والحجاز , ومصر , والشام»
 *  reads «الكوفة، والبصرة، والحجاز، ومصر، والشام»; «… مصر ،» and «… الثغر ،،ِدمنهور …» lose their empty items. */
const tidyList = (v: Cell | undefined): string =>
  tidy(v).split("،").map((x) => x.trim().replace(/^[\u064B-\u0652]+/, "")).filter((x) => x !== "").join("، ");
// the view's columns: ID, Name, EsmShuhra, Kunia, DeathYear, Tabaqa, HadithsCount, AbbName
const person = (r: Cell[]): Person => ({
  id: Number(r[0]), name: String(r[7] ?? r[1] ?? ""), lineage: String(r[1] ?? ""), death: String(r[4] ?? ""), count: String(r[6] ?? ""),
  fame: tidy(r[2]), kunya: tidy(r[3]), tabaqa: tidy(r[5]).replace(/ ?\.$/, ""),
});
/** What a teacher or a student is also called, after his name: his الشهرة and his الكنية, each when he has one and
 *  his name (or his شهرة, for the kunya) does not already say it («ذكوان السمان»: «الزيات، أبو صالح»; «أبو إسحاق
 *  السبيعي»: none; «حصين بن جندب»: «أبو ظبيان الجنبي», which holds his kunya «أبو ظبيان»). */
const akaOf = (p: Person): string => {
  const fame = p.fame !== "" && !p.name.includes(p.fame) ? p.fame : "";
  const kunya = p.kunya !== "" && !p.name.includes(p.kunya) && !p.fame.includes(p.kunya) ? p.kunya : "";
  return [fame, kunya].filter((x) => x !== "").join("، ");
};

const listLoading = ref(false);
async function loadList(): Promise<void> {
  if (names.value !== null) return;
  listLoading.value = true;
  const v = await guarded(narratorList);
  listLoading.value = false;
  if (v !== undefined) names.value = v;
  if (current.value) pageOfNarrator(current.value.id);
}

/** Turns the list to the page of the narrator shown, when he is in it. */
function pageOfNarrator(id: number): void {
  const at = matching.value.findIndex((n) => n.id === id);
  if (at >= 0) namesPager.page.value = Math.floor(at / namesPager.size) + 1;
  void nextTick(() => document.querySelector<HTMLElement>(".names a.on")?.scrollIntoView({ block: "center" }));
}

const loads = latest();

/** A narrator's record first (it is drawn at once), then each of his lists as it arrives, all asked side by side. */
async function loadNarrator(id: number): Promise<void> {
  const fresh = loads();
  for (const k of Object.keys(loaded) as (keyof typeof loaded)[]) loaded[k] = false;
  teachers.value = [];
  students.value = [];
  books.value = [];
  mentions.value = [];
  criticGroups.value = [];
  forms.value = [];
  classes.value = [];
  biography.value = [];
  bookHadiths.value = new Map();
  formHadiths.value = new Map();
  pairHadiths.value = new Map();
  pairForms.value = new Map();
  allForms.value = new Set();
  relationPairs.value = new Map();
  pairRelations.value = new Map();
  shownCount++;
  const another = shownId.value !== id;
  if (another) {
    sayingFilter.value = "";
    peopleFilter.value = "";
    openBooks.value = [];
    openPeople.value = [];
    openRelation.value = "";
    pairForm.value = {};
  }
  /** Writes a list when it arrives, if this narrator is still the one asked for. */
  const put = <T,>(key: keyof typeof loaded, work: () => Promise<T>, write: (v: T) => void): Promise<void> =>
    guarded(work).then((v) => {
      if (!fresh()) return;
      if (v !== undefined) write(v);
      loaded[key] = true;
    });
  /** A list of teachers or students, each with his grade and Ibn Hajar's words (asked for the whole list at once). */
  const rows = async (name: string): Promise<Person[]> => {
    const people = (await get("/v1/views/{name}", { name, p1: id, limit: 2000 })).rows.map(person);
    if (people.length === 0) return people;
    const found = await get("/v1/narrators/grades", { ids: people.map((p) => p.id).join(",") });
    const grades = new Map(found.map((g) => [g.id, g]));
    return people.map((p) => ({ ...p, grade: grades.get(p.id)?.grade, words: grades.get(p.id)?.rank_ibn_hajar }));
  };
  const lists = [
    put("teachers", () => rows("RawiShyoukhSP"), (v) => (teachers.value = v)),
    put("students", () => rows("RawiTalamizSP"), (v) => (students.value = v)),
    put("books", () => get("/v1/narrators/{id}/books", { id }), (bc) => {
      books.value = bc.map((b) => ({ id: b.book_id, title: b.title ?? "", count: b.hadith_count }));
    }),
    put("mentions", () => get("/v1/narrators/{id}/mentions", { id }), (v) => (mentions.value = v.mentioned.map((m) => m.node_id))),
    put("forms", () => get("/v1/narrators/{id}/name-forms/summed", { id }), (v) => (forms.value = v)),
    put("sayings", () => get("/v1/narrators/{id}/sayings/by-critic", { id }), (v) => (criticGroups.value = v)),
    put("relations", () => get("/v1/narrators/{id}/relations/by-type", { id }), (v) => (classes.value = v)),
    put("biography", () => get("/v1/narrators/{id}/biography/entries", { id }), (v) => (biography.value = v)),
    put("pairs", () => get("/v1/narrators/{id}/relations/pairs", { id }), (v) => {
      relationPairs.value = new Map(v.map((p) => [p.narrator_id, p.types]));
    }),
  ];
  for (const book of openBooks.value) void loadBook(id, book);
  for (const form of openForms.value) void loadForm(id, form);
  for (const key of openPeople.value) void loadPair(id, key);
  if (openRelation.value !== "") void loadRelations(id, Number(openRelation.value.split(":")[1]));
  const n = await guarded(() => orNull(get("/v1/narrators/{id}", { id })));
  if (!fresh()) return;
  current.value = n ?? null;
  if (n) {
    nameTab(`/narrator/${id}`, n.name ?? "");
    keepNarrator({ id, name: n.short_name || n.name || "", ...(n.death_year ? { died: n.death_year } : {}) });
  }
  if (another) tab.value = "data";
  shownId.value = id;
  pinned.value = true;
  pageOfNarrator(id);
  await Promise.all(lists);
}

/** The node ids of a narrator's hadiths in a book, asked when the book is opened; kept if he is still the one shown. */
async function loadBook(id: number, book: number): Promise<void> {
  const asked = shownCount;
  const ids = await guarded(() => get("/v1/narrators/{id}/books/{book}/hadiths", { id, book }));
  if (asked === shownCount) bookHadiths.value.set(book, ids ?? "failed");
}

const isOpen = (book: number): boolean => openBooks.value.includes(book);

/** Opens a book's group (its hadiths asked the first time) or closes it. */
function toggleBook(book: number): void {
  if (isOpen(book)) {
    openBooks.value = openBooks.value.filter((b) => b !== book);
    return;
  }
  openBooks.value = [...openBooks.value, book];
  const id = current.value?.id;
  if (id !== undefined && !bookHadiths.value.has(book)) void loadBook(id, book);
}

/** The node ids of the hadiths where a narrator's name has a form, asked when its count is opened; kept if he is still
 *  the one shown. */
async function loadForm(id: number, form: number): Promise<void> {
  const asked = shownCount;
  const ids = await guarded(() => get("/v1/narrators/{id}/name-forms/{form}/hadiths", { id, form }));
  if (asked === shownCount) formHadiths.value.set(form, ids ?? "failed");
}

const isFormOpen = (form: number): boolean => openForms.value.includes(form);

/** Opens a form's hadiths under its row (asked the first time) or closes them. */
function toggleForm(form: number): void {
  if (isFormOpen(form)) {
    openForms.value = openForms.value.filter((f) => f !== form);
    return;
  }
  openForms.value = [...openForms.value, form];
  const id = current.value?.id;
  if (id !== undefined && !formHadiths.value.has(form)) void loadForm(id, form);
}

/** A form's hadiths, once read (none while they are still coming or could not be read). */
function formIds(form: number): number[] {
  const ids = formHadiths.value.get(form);
  return Array.isArray(ids) ? ids : [];
}

/** The node ids of the hadiths a narrator narrates from a teacher of his, or a student of his from him (the hadiths of
 *  the student from the teacher both ways), asked when the count is opened; kept if he is still the one shown. */
async function loadPair(id: number, key: string): Promise<void> {
  const asked = shownCount;
  const [list, other] = [key.split(":")[0], Number(key.split(":")[1])];
  const pair = list === "teachers" ? { id, teacher: other } : { id: other, teacher: id };
  // the forms beside the hadiths: a list whose forms could not be read is still shown, without its filter
  const [ids, forms] = await Promise.all([
    guarded(() => get("/v1/narrators/{id}/teachers/{teacher}/hadiths", pair)),
    guarded(() => get("/v1/narrators/{id}/teachers/{teacher}/hadiths/forms", pair)),
  ]);
  if (asked !== shownCount) return;
  pairForms.value.set(key, forms ?? []);
  pairHadiths.value.set(key, ids ?? "failed");
}

/** All the pair's hadiths (none while they are still coming or could not be read). */
function pairIdsAll(key: string): number[] {
  const all = pairHadiths.value.get(key);
  return Array.isArray(all) ? all : [];
}
/** What the bar of forms is, on hover: whose form, from whom. */
function formsTitle(p: Person): string {
  const me = current.value?.short_name || current.value?.name || "";
  const [student, teacher] = peopleTab.value === "teachers" ? [me, p.name] : [p.name, me];
  return `الصيغة التي أخذ بها ${student} عن ${teacher} في أسانيد هذه الأحاديث؛ وما رُوي بأكثر من إسناد قد يُعدّ في أكثر من صيغة`;
}
/** The pair's hadiths shown: all of them, or those of the form chosen. */
function pairIds(key: string): number[] {
  const all = pairIdsAll(key);
  const chosen = pairForm.value[key] ?? "";
  return chosen === "" ? all : (pairForms.value.get(key)?.find((f) => formKey(f) === chosen)?.hadith_ids ?? all);
}
/** The forms of a pair on its bar: the most hadiths first, the first few unless the bar is opened whole (or the form
 *  chosen is past them). */
const FEW_FORMS = 8;
function formsShown(key: string): PairForm[] {
  const forms = pairForms.value.get(key) ?? [];
  const chosen = pairForm.value[key] ?? "";
  const whole = allForms.value.has(key) || forms.slice(FEW_FORMS).some((f) => formKey(f) === chosen);
  return whole ? forms : forms.slice(0, FEW_FORMS);
}
/** Chooses a form of a pair (or all of them, ""). */
function chooseForm(key: string, form: string): void {
  pairForm.value = { ...pairForm.value, [key]: form };
}

const isPersonOpen = (list: PeopleTab, other: number): boolean => openPeople.value.includes(pairKey(list, other));

/** Opens a teacher's or a student's hadiths with the narrator under his row (asked the first time), or closes them. */
function togglePerson(list: PeopleTab, other: number): void {
  const key = pairKey(list, other);
  if (openPeople.value.includes(key)) {
    openPeople.value = openPeople.value.filter((k) => k !== key);
    return;
  }
  openPeople.value = [...openPeople.value, key];
  const id = current.value?.id;
  if (id !== undefined && !pairHadiths.value.has(key)) void loadPair(id, key);
}

/** The classifications between the narrator and another, both ways, asked when a tag of the other's row is opened;
 *  kept if he is still the one shown. */
async function loadRelations(id: number, other: number): Promise<void> {
  const asked = shownCount;
  const found = await guarded(() => get("/v1/narrators/{id}/relations/with/{other}", { id, other }));
  if (asked === shownCount) pairRelations.value.set(other, found ?? "failed");
}

/** Opens a classification under a teacher's or a student's row (its sayings asked the first time), closing the one
 *  open; or closes it. */
function toggleRelation(list: PeopleTab, other: number, type: number): void {
  const key = relationKey(list, other, type);
  if (openRelation.value === key) {
    openRelation.value = "";
    return;
  }
  openRelation.value = key;
  const id = current.value?.id;
  if (id !== undefined && !pairRelations.value.has(other)) void loadRelations(id, other);
}

/** The opened classification's two sides: the narrator's rows naming the other (his sayings), then the other's rows
 *  naming him (the other's), each with whose biography its sayings are in and who heard from whom on «الاختلاط». */
function relationSides(p: Person, type: number): { key: string; whose: string; hearer: string; c: Classification }[] {
  const found = pairRelations.value.get(p.id);
  if (found === undefined || found === "failed") return [];
  const me = current.value?.short_name || current.value?.name || "";
  return [
    { key: "first", whose: me, hearer: p.name, c: found.as_first.find((c) => c.type_id === type) },
    { key: "second", whose: p.name, hearer: me, c: found.as_second.find((c) => c.type_id === type) },
  ].flatMap((x) => (x.c === undefined ? [] : [{ ...x, c: x.c }]));
}
/** When the hearer heard from the one who mixed, on a saying of «الاختلاط» («قبل الاختلاط»), as its rows say. */
const reserveOf = (c: Classification, s: ShownSaying): string | undefined =>
  c.narrators.find((n) => s.say_ids.includes(n.say_id) && n.reserve)?.reserve ?? undefined;

function sync(): void {
  const r = route.value;
  if (r.name === "narrator" && Number.isFinite(Number(r.params[0]))) void loadNarrator(Number(r.params[0]));
  else {
    loads();
    current.value = null;
  }
}

watch(() => [route.value.name, route.value.params[0]], sync);
/** The names' box takes the cursor when the list opens with no narrator shown (from the menu): a name is typed next. */
const filterBox = ref<HTMLInputElement | null>(null);
onMounted(async () => {
  sync();
  if (route.value.name === "narrators") filterBox.value?.focus();
  await loadList();
});
</script>

<template>
  <section
    class="page"
    data-robotframework-id="narrators-screen"
  >
    <div class="page-head">
      <h2>قائمة الرواة</h2>
      <span class="muted">
        <b
          class="num"
          data-robotframework-id="narrators-count"
          :data-value="matching.length"
        >{{ listLoading ? "…" : num(matching.length) }}</b> علمًا
      </span>
    </div>
    <div class="split layout">
      <aside
        class="list card"
        data-card-beside
      >
        <input
          ref="filterBox"
          v-model="filter"
          v-escape-clears
          class="field find"
          data-robotframework-id="narrators-filter"
          placeholder="ابحث باسم الراوي…"
          aria-label="ابحث باسم الراوي"
        >
        <section
          v-if="recentShown.length"
          class="recent"
          data-robotframework-id="narrators-recent"
        >
          <h4 class="muted">
            فُتح مؤخرًا
          </h4>
          <a
            v-for="r in recentShown"
            :key="r.id"
            :href="'#/narrator/' + r.id"
            class="chip cut-end"
            data-robotframework-id="narrators-recent-item"
            @click.prevent="go(`/narrator/${r.id}`)"
          ><GradeDot
            v-if="gradeOfNarrator(r.id)"
            :verdict="gradeOfNarrator(r.id)"
            class="who-dot"
          />{{ r.name }}</a>
        </section>
        <ul
          ref="namesList"
          data-robotframework-id="narrators-table"
          class="names"
        >
          <li
            v-for="n in shown"
            :key="n.id"
          >
            <a
              :href="'#/narrator/' + n.id"
              :class="{ on: current?.id === n.id }"
              data-robotframework-id="narrators-row"
              @click.prevent="go(`/narrator/${n.id}`)"
            >
              <span class="known"><GradeDot
                v-if="gradeOfNarrator(n.id)"
                :verdict="gradeOfNarrator(n.id)"
                class="who-dot"
              />{{ n.name }}</span>
              <span
                v-if="n.lineage"
                class="lineage cut-end"
              >{{ n.lineage }}</span>
            </a>
          </li>
          <li
            v-if="listLoading"
            class="muted cut"
          >
            <i class="pi pi-spin pi-spinner" /> جارٍ تحميل القائمة…
          </li>
          <li
            v-else-if="matching.length === 0"
            class="muted cut"
          >
            لا راوي بهذا الاسم.
          </li>
        </ul>
        <ListPager
          v-model:page="namesPager.page.value"
          :total="matching.length"
          label="صفحات الرواة"
          data-robotframework-id="narrators-pager"
        />
      </aside>
      <div
        v-if="current"
        class="detail"
        data-robotframework-id="narrator-panel"
      >
        <header class="who card">
          <h3 data-robotframework-id="narrator-name">
            {{ current.short_name || current.name }}
          </h3>
          <p
            v-if="current.name && current.name !== current.short_name"
            class="full"
          >
            {{ current.name }}
          </p>
          <p
            class="grade"
            data-robotframework-id="narrator-grade"
          >
            <GradeDot :verdict="current.grade" /> {{ verdictText(current.grade) }}
          </p>
          <div class="chips">
            <span
              v-if="current.tabaqa"
              class="chip"
            >الطبقة: <span
              data-robotframework-id="narrator-tabaqa"
              data-digits="book"
            >{{ current.tabaqa }}</span></span>
            <span
              v-if="current.death_year"
              class="chip num"
            >ت {{ ar(current.death_year) }}</span>
            <span
              v-if="current.rank_ibn_hajar"
              class="chip verdict"
            >ابن&nbsp;حجر: <span
              data-robotframework-id="narrator-rank-ibn-hajar"
              data-digits="book"
            ><TermText :text="current.rank_ibn_hajar" /></span></span>
            <span
              v-if="current.rank_dhahabi"
              class="chip verdict"
            >الذهبي: <span
              data-robotframework-id="narrator-rank-dhahabi"
              data-digits="book"
            ><TermText :text="current.rank_dhahabi" /></span></span>
            <span
              v-if="current.hadiths_count"
              class="chip num"
            >{{ num(current.hadiths_count) }} حديث</span>
            <button
              v-if="current.hadiths_count"
              type="button"
              class="btn btn-secondary btn-outlined btn-small to-search"
              title="ابحث في بحث نصي عن أحاديثه، وأضف إليه كلمات أو مواضيع أو رواة آخرين"
              data-robotframework-id="narrator-to-search"
              @click="searchWithNarrator({ id: current.id, name: (current.short_name || current.name || '').trim() })"
            >
              <i class="pi pi-plus" />
              أضف إلى البحث المتعدد
            </button>
          </div>
        </header>
        <PillBar
          v-model="tab"
          :items="tabs"
        />
        <div class="card panels">
          <template v-if="tab === 'data'">
            <dl
              class="fields"
              data-robotframework-id="narrator-fields"
            >
              <template
                v-for="[label, value] in fields"
                :key="label"
              >
                <dt>{{ label }}</dt>
                <dd>{{ ar(value) }}</dd>
              </template>
            </dl>
          </template>
          <template v-else-if="tab === 'teachers' || tab === 'students'">
            <div class="people-bar">
              <input
                v-model="peopleFilter"
                v-escape-clears
                class="field sub"
                placeholder="ابحث في القائمة"
                aria-label="ابحث في القائمة"
                data-robotframework-id="narrator-people-filter"
              >
              <span class="sort">
                <span class="muted">رتّب:</span>
                <ChoiceBar
                  v-model="peopleSort"
                  :options="PEOPLE_SORTS"
                  ids="narrator-people-sort"
                  small
                  aria-label="رتّب القائمة"
                  data-robotframework-id="narrator-people-sort"
                />
              </span>
            </div>
            <p
              class="muted people-what"
              data-robotframework-id="narrator-people-what"
            >
              <template v-if="peopleTab === 'teachers'">
                الرواة الذين روى عنهم {{ current.short_name || current.name }}، والعدد بجانب كل راوٍ: أحاديث
                {{ current.short_name || current.name }} عنه.
              </template>
              <template v-else>
                الرواة الذين رووا عن {{ current.short_name || current.name }}، والعدد بجانب كل راوٍ: أحاديثه عن
                {{ current.short_name || current.name }}.
              </template>
              انقر العدد لعرضها.
            </p>
            <div
              v-if="shownPeople.length > 0"
              class="people-head with-words"
              aria-hidden="true"
            >
              <div class="cols">
                <span />
                <span>الراوي</span>
                <span>قول ابن حجر</span>
                <span>الطبقة</span>
                <span>الوفاة</span>
                <span class="end">الأحاديث</span>
              </div>
            </div>
            <ul
              class="people with-words links"
              :data-robotframework-id="'narrator-' + peopleTab"
            >
              <li
                v-for="p in drawnPeople"
                :key="p.id"
                :class="{ opened: opened.is(p.id) }"
                data-robotframework-id="narrator-person"
                :data-id="p.id"
              >
                <GradeDot :verdict="p.grade" />
                <span class="person">
                  <span class="pname">
                    <span
                      class="pname-line cut-two"
                      :title="akaOf(p) ? `${p.name}، ${akaOf(p)}` : undefined"
                    >
                      <a
                        :href="'#/narrator/' + p.id"
                        @click.prevent="openNarrator(p.id)"
                      >{{ p.name }}</a>
                      <span
                        v-if="akaOf(p)"
                        class="muted aka"
                        data-robotframework-id="narrator-person-aka"
                      >{{ akaOf(p) }}</span>
                    </span>
                    <span
                      v-if="relationPairs.has(p.id)"
                      class="rel-tags"
                    >
                      <button
                        v-for="t in relationPairs.get(p.id)"
                        :key="t.type_id"
                        type="button"
                        class="chip rel-tag"
                        :aria-expanded="openRelation === relationKey(peopleTab, p.id, t.type_id)"
                        :title="`${t.name ?? ''}: أقوال العلماء في ذلك بينه وبين ${current.short_name || current.name}`"
                        :data-type="t.type_id"
                        data-robotframework-id="narrator-person-relation"
                        @click="toggleRelation(peopleTab, p.id, t.type_id)"
                      >
                        {{ shortType(t) }}
                      </button>
                    </span>
                  </span>
                  <span
                    class="words cut-two"
                    :title="p.words ? ar(p.words) : undefined"
                    data-robotframework-id="narrator-person-words"
                    data-digits="book"
                  >{{ p.words ?? "" }}</span>
                  <span
                    class="tabaqa cut-two"
                    :title="p.tabaqa ? `الطبقة: ${ar(p.tabaqa)}` : undefined"
                    data-robotframework-id="narrator-person-tabaqa"
                    data-digits="book"
                  >{{ p.tabaqa }}</span>
                  <span
                    class="muted num died cut-two"
                    :title="died(p.death) || undefined"
                  >{{ died(p.death) }}</span>
                </span>
                <button
                  type="button"
                  class="chip num count"
                  :aria-expanded="isPersonOpen(peopleTab, p.id)"
                  :title="peopleTab === 'teachers' ? `رواياته عن ${p.name}` : `روايات ${p.name} عنه`"
                  data-robotframework-id="narrator-person-count"
                  @click="togglePerson(peopleTab, p.id)"
                >
                  {{ ar(p.count) }}
                </button>
                <div
                  v-if="isPersonOpen(peopleTab, p.id)"
                  class="person-hadiths"
                  data-robotframework-id="narrator-person-hadiths"
                >
                  <p
                    v-if="!pairHadiths.has(pairKey(peopleTab, p.id))"
                    class="muted"
                  >
                    <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
                  </p>
                  <p
                    v-else-if="pairHadiths.get(pairKey(peopleTab, p.id)) === 'failed'"
                    class="muted"
                  >
                    تعذّرت قراءة هذه الأحاديث.
                  </p>
                  <template v-else>
                    <div
                      v-if="(pairForms.get(pairKey(peopleTab, p.id)) ?? []).length > 0"
                      class="pair-forms"
                      role="group"
                      aria-label="صيغ التحمل"
                      data-robotframework-id="narrator-pair-forms"
                    >
                      <span
                        class="muted"
                        :title="formsTitle(p)"
                      >بصيغة:</span>
                      <button
                        type="button"
                        class="chip form"
                        :aria-pressed="(pairForm[pairKey(peopleTab, p.id)] ?? '') === ''"
                        data-robotframework-id="narrator-pair-form"
                        data-form=""
                        @click="chooseForm(pairKey(peopleTab, p.id), '')"
                      >
                        كل الصيغ <span
                          class="num"
                          :data-value="pairIdsAll(pairKey(peopleTab, p.id)).length"
                        >{{ num(pairIdsAll(pairKey(peopleTab, p.id)).length) }}</span>
                      </button>
                      <button
                        v-for="f in formsShown(pairKey(peopleTab, p.id))"
                        :key="formKey(f)"
                        type="button"
                        class="chip form"
                        :aria-pressed="pairForm[pairKey(peopleTab, p.id)] === formKey(f)"
                        data-robotframework-id="narrator-pair-form"
                        :data-form="formKey(f)"
                        @click="chooseForm(pairKey(peopleTab, p.id), formKey(f))"
                      >
                        {{ f.name ?? "بلا صيغة" }} <span
                          class="num"
                          :data-value="f.hadith_ids.length"
                        >{{ num(f.hadith_ids.length) }}</span>
                      </button>
                      <button
                        v-if="formsShown(pairKey(peopleTab, p.id)).length < (pairForms.get(pairKey(peopleTab, p.id)) ?? []).length"
                        type="button"
                        class="chip more"
                        title="كل الصيغ"
                        data-robotframework-id="narrator-pair-forms-more"
                        @click="allForms.add(pairKey(peopleTab, p.id))"
                      >
                        +{{ num((pairForms.get(pairKey(peopleTab, p.id)) ?? []).length - formsShown(pairKey(peopleTab, p.id)).length) }}
                      </button>
                    </div>
                    <NodeList
                      :ids="pairIds(pairKey(peopleTab, p.id))"
                      empty="لا أحاديث له عنه في الكتب."
                    />
                  </template>
                </div>
                <div
                  v-for="t in (relationPairs.get(p.id) ?? []).filter((x) => openRelation === relationKey(peopleTab, p.id, x.type_id))"
                  :key="t.type_id"
                  class="person-relations"
                  data-robotframework-id="narrator-person-relations"
                >
                  <h4 class="class-name">
                    {{ t.name }}
                    <span class="muted pair-of">بين {{ current.short_name || current.name }} و<span :data-card-of="p.id">{{ p.name }}</span></span>
                  </h4>
                  <p
                    v-if="!pairRelations.has(p.id)"
                    class="muted"
                  >
                    <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
                  </p>
                  <p
                    v-else-if="pairRelations.get(p.id) === 'failed'"
                    class="muted"
                  >
                    تعذّرت قراءة هذه الأقوال.
                  </p>
                  <template v-else>
                    <template
                      v-for="side in relationSides(p, t.type_id)"
                      :key="side.key"
                    >
                      <p
                        v-if="relationSides(p, t.type_id).length > 1"
                        class="muted side-of"
                        data-robotframework-id="narrator-person-relation-side"
                      >
                        في ترجمة {{ side.whose }}:
                      </p>
                      <CriticSayings
                        :runs="classRuns(side.c)"
                        :level="5"
                      >
                        <template #saying="{ saying }">
                          <p
                            v-if="reserveOf(side.c, saying)"
                            class="related muted"
                          >
                            سمع منه {{ side.hearer }} {{ reserveOf(side.c, saying) }}
                          </p>
                        </template>
                      </CriticSayings>
                    </template>
                  </template>
                </div>
              </li>
            </ul>
            <ListPager
              v-model:page="peoplePager.page.value"
              :total="shownPeople.length"
              :label="peopleTab === 'teachers' ? 'صفحات من روى عنهم' : 'صفحات من رووا عنه'"
              data-robotframework-id="narrator-people-pager"
            />
            <p
              v-if="!loaded[peopleTab]"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="(peopleTab === 'teachers' ? teachers : students).length === 0"
              class="empty"
            >
              {{ peopleTab === "teachers" ? "لم تُسجَّل روايته عن أحد." : "لم تُسجَّل رواية أحد عنه." }}
            </p>
            <NoMatch
              v-else-if="shownPeople.length === 0"
              :query="peopleFilter"
            />
          </template>
          <template v-else-if="tab === 'books'">
            <p
              class="muted tab-what"
              data-robotframework-id="narrator-books-what"
            >
              الأسانيد التي ذُكر فيها {{ current.short_name || current.name }}.
            </p>
            <ul
              class="books"
              data-robotframework-id="narrator-books"
            >
              <li
                v-for="b in books"
                :key="b.id"
                data-robotframework-id="narrator-book"
                :data-id="b.id"
              >
                <div class="book-row">
                  <button
                    type="button"
                    class="fold"
                    :aria-expanded="isOpen(b.id)"
                    data-robotframework-id="narrator-book-toggle"
                    @click="toggleBook(b.id)"
                  >
                    <i :class="['pi', isOpen(b.id) ? 'pi-chevron-down' : 'pi-chevron-left']" />
                    <span>{{ b.title }}</span>
                  </button>
                  <a
                    class="to-book"
                    :href="'#/book/' + b.id"
                    title="افتح الكتاب"
                    aria-label="افتح الكتاب"
                    @click.prevent="open(`/book/${b.id}`)"
                  ><i class="pi pi-book" /></a>
                  <span class="chip num">{{ num(b.count) }} حديث</span>
                </div>
                <div
                  v-if="isOpen(b.id)"
                  class="book-hadiths"
                  data-robotframework-id="narrator-book-hadiths"
                >
                  <p
                    v-if="!bookHadiths.has(b.id)"
                    class="muted"
                  >
                    <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
                  </p>
                  <p
                    v-else-if="bookHadiths.get(b.id) === 'failed'"
                    class="muted"
                  >
                    تعذّرت قراءة أحاديثه في هذا الكتاب.
                  </p>
                  <NodeList
                    v-else
                    :ids="bookHadiths.get(b.id) as number[]"
                    one-book
                    empty="لا أحاديث له في هذا الكتاب."
                  />
                </div>
              </li>
            </ul>
            <p
              v-if="!loaded.books"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="books.length === 0"
              class="empty"
            >
              لا روايات له في الكتب المدرجة.
            </p>
          </template>
          <template v-else-if="tab === 'mentions'">
            <p
              class="muted tab-what"
              data-robotframework-id="narrator-mentions-what"
            >
              أحاديث ذُكر {{ current.short_name || current.name }} في متونها وليس في أسانيدها، فليست من رواياته.
            </p>
            <div data-robotframework-id="narrator-mentions">
              <NodeList
                :ids="mentions"
                :searched="mentionLink"
                empty="لا أحاديث ذُكر فيها."
              />
            </div>
          </template>
          <template v-else-if="tab === 'sayings'">
            <input
              ref="sayingsTop"
              v-model="sayingFilter"
              v-escape-clears
              class="field sub"
              placeholder="ابحث في الأقوال أو العلماء"
              aria-label="ابحث في الأقوال"
            >
            <CriticSayings :runs="sayingRuns" />
            <p
              v-if="!loaded.sayings"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="sayings.length === 0"
              class="empty"
            >
              لا أقوال مسجّلة.
            </p>
            <NoMatch
              v-else-if="shownSayings.length === 0"
              :query="sayingFilter"
            />
            <ListPager
              v-model:page="sayingsPager.page.value"
              :total="shownSayings.length"
              :top="sayingsTop"
              label="صفحات الأقوال"
              data-robotframework-id="narrator-sayings-pager"
            />
          </template>
          <template v-else-if="tab === 'forms'">
            <p
              class="muted tab-what"
              data-robotframework-id="narrator-forms-what"
            >
              الصور التي ورد بها اسم {{ current.short_name || current.name }} في نصوص الكتب، وكم مرة وردت كل صورة.
            </p>
            <ul
              class="people forms"
              data-robotframework-id="narrator-forms"
            >
              <li
                v-for="f in forms"
                :key="f.form_text_id"
                data-robotframework-id="narrator-form"
                :data-id="f.form_text_id"
              >
                <span data-robotframework-id="narrator-form-text">{{ f.text }}</span>
                <button
                  type="button"
                  class="chip num count"
                  :aria-expanded="isFormOpen(f.form_text_id)"
                  data-robotframework-id="narrator-form-count"
                  :data-value="f.frequency"
                  :title="formTitle(f)"
                  @click="toggleForm(f.form_text_id)"
                >
                  {{ num(f.frequency) }}
                </button>
                <div
                  v-if="isFormOpen(f.form_text_id)"
                  class="form-hadiths"
                  data-robotframework-id="narrator-form-hadiths"
                >
                  <p
                    v-if="!formHadiths.has(f.form_text_id)"
                    class="muted"
                  >
                    <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
                  </p>
                  <p
                    v-else-if="formHadiths.get(f.form_text_id) === 'failed'"
                    class="muted"
                  >
                    تعذّرت قراءة هذه الأحاديث.
                  </p>
                  <template v-else>
                    <p
                      v-if="formIds(f.form_text_id).length > 0 && formIds(f.form_text_id).length < f.frequency"
                      class="muted form-note"
                      data-robotframework-id="narrator-form-note"
                    >
                      ورد بهذه الصورة {{ num(f.frequency) }} مرة في {{ num(formIds(f.form_text_id).length) }} حديثًا: قد يرد في الحديث الواحد أكثر من مرة.
                    </p>
                    <NodeList
                      :ids="formIds(f.form_text_id)"
                      :searched="formLink(f)"
                      empty="لم يرد اسمه بهذه الصورة في نصوص الأحاديث المعلَّمة."
                    />
                  </template>
                </div>
              </li>
            </ul>
            <p
              v-if="!loaded.forms"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="forms.length === 0"
              class="empty"
            >
              لا صور مسجّلة لاسمه.
            </p>
          </template>
          <template v-else-if="tab === 'relations'">
            <nav
              v-if="classes.length > 1"
              class="class-index"
              aria-label="أنواع التصنيف"
            >
              <button
                v-for="(c, i) in classes"
                :key="c.type_id"
                type="button"
                class="chip"
                data-robotframework-id="narrator-class-index"
                @click="toClass(i)"
              >
                {{ c.name }} <span class="num muted">{{ num(textsOf(c)) }}</span>
              </button>
            </nav>
            <section
              v-for="c in classes"
              :key="c.type_id"
              class="class"
              data-robotframework-id="narrator-class"
            >
              <h4
                class="class-name"
                data-robotframework-id="narrator-class-name"
              >
                {{ c.name }}
              </h4>
              <CriticSayings
                :runs="classRuns(c)"
                :level="5"
              >
                <template #saying="{ saying }">
                  <p
                    v-if="relatedOf(c, saying).length > 0"
                    class="related"
                    data-robotframework-id="narrator-class-related"
                  >
                    <span
                      v-for="part in relatedOf(c, saying)"
                      :key="part.label"
                      class="related-part"
                    >
                      <span
                        class="muted"
                        :title="part.title"
                      >{{ `${part.label}: ` }}</span>
                      <template
                        v-for="(n, i) in part.people"
                        :key="n.narrator_id"
                      >
                        <template v-if="i > 0">، </template>
                        <NarratorName
                          :id="n.narrator_id"
                          :name="n.name ?? ''"
                          :class="{ opened: opened.is(n.narrator_id) }"
                          data-robotframework-id="narrator-class-narrator"
                          @open="openNarrator"
                        />
                        <span
                          v-if="n.reserve"
                          class="muted"
                        > ({{ n.reserve }})</span>
                      </template>
                    </span>
                  </p>
                </template>
              </CriticSayings>
            </section>
            <p
              v-if="!loaded.relations"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="classes.length === 0"
              class="empty"
            >
              لا تصنيفات مسجّلة.
            </p>
          </template>
          <template v-else-if="tab === 'biography'">
            <article
              v-for="b in biography"
              :key="b.source.node_id"
              class="bio"
              data-robotframework-id="narrator-biography"
              :data-node="b.source.node_id"
            >
              <header class="bio-head">
                <ReferenceLink
                  :node="b.source.node_id"
                  :links="b.source.link_ids"
                  :book="b.source.book_title"
                  :part="b.source.part"
                  :page="b.source.page"
                  :number="b.source.hadith_number"
                  data-robotframework-id="narrator-biography-ref"
                />
                <span
                  v-if="b.author_death_year"
                  class="muted bio-died"
                  title="وفاة مؤلف الكتاب: على وفيات المؤلفين ترتيب الكتب، الأقدم أولًا"
                >{{ died(`${b.author_death_year} هـ`) }}</span>
              </header>
              <PieceText :content="b.content" />
            </article>
            <p
              v-if="!loaded.biography"
              class="muted"
            >
              <i class="pi pi-spin pi-spinner" /> جارٍ التحميل…
            </p>
            <p
              v-else-if="biography.length === 0"
              class="empty"
            >
              لا ترجمة في الكتب المدرجة.
            </p>
          </template>
        </div>
      </div>
      <div
        v-else
        class="empty card"
      >
        <i class="pi pi-user" />
        اختر راويًا من القائمة لعرض ترجمته ومن روى عنهم ومن رووا عنه وأقوال العلماء فيه.
      </div>
    </div>
  </section>
</template>

<style scoped>
.layout {
  --list: 21rem;
}
.list {
  padding: 0.75rem;
  position: sticky;
  top: 0;
  /* the names take what the box, the narrators opened last and the pager leave */
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 12rem);
  /* where even they do not fit (a large interface in a small window) the whole card scrolls */
  overflow-y: auto;
}
.find {
  width: 100%;
}
.recent {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  margin-top: 0.5rem;
  padding-bottom: 0.5rem;
  border-bottom: 1px solid var(--border);
}
.recent h4 {
  flex-basis: 100%;
  margin: 0;
  font-size: 0.8rem;
  font-weight: 500;
}
.recent .chip {
  display: inline-block;
  color: var(--text);
  font-size: 0.85rem;
}
.recent .chip:hover {
  border-color: var(--accent);
  color: var(--accent);
  text-decoration: none;
}
.names {
  list-style: none;
  margin: 0.6rem 0 0;
  padding: 0;
  flex: 1 1 auto;
  min-height: 8rem;
  overflow-y: auto;
}
.names > li {
  content-visibility: auto;
  contain-intrinsic-size: auto 3.6rem;
}
.names a {
  display: block;
  padding: 0.4rem 0.6rem;
  border-radius: 6px;
  color: var(--text);
  line-height: 1.5;
}
.names .known,
.names .lineage {
  display: block;
}
/* the tails of the name and the heads of the lineage's letters stand apart */
.names .known {
  line-height: 1.7;
}
/* a lineage runs to a paragraph (أبو هريرة's): one line here, whole in his card */
.names .lineage {
  color: var(--muted);
  font-size: 0.85rem;
  font-weight: 400;
}
.names a:hover {
  background: var(--surface-2);
  text-decoration: none;
}
.names a.on {
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}
.cut {
  padding: 0.6rem;
  font-size: 0.9rem;
}
.detail {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-width: 0;
}
.who {
  padding: 1rem 1.25rem;
}
.who h3 {
  font-family: var(--text-font);
  font-size: 1.7rem;
}
.who .full {
  margin: 0.2rem 0 0.6rem;
  color: var(--muted);
}
.chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
/* the record's words run to a paragraph (who gave each year of al-Sha'bi's death, 413 letters; al-Dhahabi's on يحيى
   القطان): wrapped in the header, not drawn past its edge */
.chips .chip {
  white-space: normal;
  border-radius: 0.9rem;
}
.chips .to-search {
  margin-inline-start: auto;
}
/* his grade, as his card says it first (NarratorCard.vue) */
.who .grade {
  margin: 0 0 0.6rem;
  font-weight: 600;
}
/* a scholar's words go on under his name, as one text: beside it, its two lines mixed with theirs */
.chips .verdict {
  display: inline-block;
  background: var(--mark);
  color: var(--text);
}
.panels {
  padding: 1rem 1.25rem;
}
.n {
  font-size: 0.8rem;
  margin-inline-start: 0.35rem;
  padding: 0 0.45rem;
  border-radius: 999px;
  background: var(--surface-2);
}
.fields {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: 0.4rem 1.5rem;
  margin: 0;
}
.fields dt {
  color: var(--muted);
}
.fields dd {
  margin: 0;
}
.sub {
  width: 100%;
  max-width: 22rem;
  margin-bottom: 0.6rem;
}
.people {
  list-style: none;
  margin: 0;
  padding: 0;
}
.people li {
  display: flex;
  align-items: center;
  gap: 0.8rem;
  padding: 0.45rem 0.2rem;
  border-bottom: 1px solid var(--border);
}
.people li > :first-child:not(.gdot),
.people li > .gdot + a {
  flex: 1 1 12rem;
  min-width: 10rem;
}
/* Ibn Hajar's words on a teacher or a student: a column beside the name (the cell of both is no box of its own), two
   lines at most, the rest cut and the whole on hover; in a narrow panel (the window at its narrowest) the cell is a
   box again and the words go under the name */
.with-words {
  container-type: inline-size;
}
.person {
  display: contents;
}
.person > .pname {
  flex: 1 1 12rem;
  min-width: 10rem;
}
/* after the name, muted, what he is also called (his الشهرة, his الكنية). The name, Ibn Hajar's words, a طبقة in words
   («ولد على عهد النبي…») and a death year with its variants («قال أبو نعيم…») are two lines at most (.cut-two), the
   whole on hover */
.pname .aka {
  margin-inline-start: 0.4em;
  font-size: 0.88rem;
}
.person > .words {
  flex: 0 1 15rem;
  min-width: 6rem;
  overflow-wrap: anywhere;
}
/* a death year given with its variants («قال أبو نعيم…») wraps under its own room, never into the name's */
.people li > .muted,
.person > .died {
  flex: 0 1 auto;
  max-width: 50%;
}
/* the teachers and the students in columns, the same in every row: the dot, the name, Ibn Hajar's words, the طبقة,
   the death year, the count (each flexible track a share of the list's width whatever its row holds, so the columns
   line up); a count opens the hadiths of the pair under its row, the row's whole width */
.people.links li,
.people-head .cols {
  display: grid;
  grid-template-columns: 1.1rem minmax(0, 1.5fr) minmax(0, 1fr) minmax(0, 0.55fr) minmax(0, 0.75fr) 4rem;
  column-gap: 0.8rem;
}
/* a row out of view is laid out when it comes into view: the shaping of 300 rows of names and words took about
   140 ms of the main thread at once */
.people.links li {
  content-visibility: auto;
  contain-intrinsic-size: auto 2.6rem;
}
/* the search and the order on one line; what the list and its numbers are; the columns named over the rows */
.people-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.6rem 1.2rem;
  margin-bottom: 0.4rem;
}
.people-bar .sub {
  margin-bottom: 0;
}
.sort {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.9rem;
}
.people-what,
.tab-what {
  margin: 0.3rem 0 0.6rem;
  font-size: 0.9rem;
}
.people-head .cols {
  padding: 0.2rem 0.2rem 0.35rem;
  border-bottom: 1px solid var(--border);
  color: var(--muted);
  font-size: 0.8rem;
}
.people-head .end {
  justify-self: end;
}
.links .person > .pname,
.links .person > .words,
.links .person > .tabaqa,
.links .person > .died {
  min-width: 0;
  max-width: none;
}
.links .count,
.forms .count {
  justify-self: end;
  justify-content: center;
  min-width: 2.4rem;
  border: 1px solid transparent;
  font: inherit;
  font-size: 0.85rem;
  cursor: pointer;
}
.links .count:hover,
.forms .count:hover {
  border-color: var(--accent);
}
.links .count[aria-expanded="true"],
.forms .count[aria-expanded="true"] {
  background: var(--accent);
  color: var(--accent-text);
}
/* «صور الورود»: a form's count opens the hadiths where his name has the form under its row, the row's whole width */
.forms li {
  flex-wrap: wrap;
}
.form-hadiths {
  flex: 1 1 100%;
  padding: 0.2rem 0 0.4rem;
  padding-inline-start: 1.9rem;
}
.form-note {
  margin: 0 0 0.4rem;
  font-size: 0.9rem;
}
.person-hadiths {
  grid-column: 1 / -1;
  padding: 0.5rem 0 0.4rem;
  padding-inline-start: 1.9rem;
}
/* the forms of transmission of the pair over its hadiths, the most hadiths first: one chosen narrows the list */
.pair-forms {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.3rem;
  margin-bottom: 0.5rem;
  font-size: 0.9rem;
}
.pair-forms .chip {
  gap: 0.35rem;
  border: 1px solid transparent;
  font-family: inherit;
  font-size: 0.85rem;
  cursor: pointer;
}
.pair-forms .chip:hover {
  border-color: var(--accent);
}
.pair-forms .chip[aria-pressed="true"] {
  background: var(--accent);
  color: var(--accent-text);
}
.pair-forms .more {
  background: transparent;
  border-color: var(--border);
}
/* the classifications between him and the man of the row, a small tag each under the name, opening the sayings that
   establish it under the row as «تصنيفات خاصة» shows them */
.rel-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 0.25rem;
  margin-top: 0.15rem;
}
.rel-tag {
  padding: 0 0.5rem;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--muted);
  font-family: inherit;
  font-size: 0.78rem;
  line-height: 1.6;
  cursor: pointer;
}
.rel-tag:hover {
  border-color: var(--accent);
  color: var(--accent);
}
.rel-tag[aria-expanded="true"] {
  border-color: var(--accent);
  background: var(--accent);
  color: var(--accent-text);
}
.person-relations {
  grid-column: 1 / -1;
  padding: 0.5rem 0 0.6rem;
  padding-inline-start: 1.9rem;
}
.pair-of {
  margin-inline-start: 0.4rem;
  font-size: 0.85rem;
  font-weight: normal;
}
.side-of {
  margin: 0.6rem 0 0.1rem;
  font-size: 0.9rem;
}
@container (max-width: 34rem) {
  .people.links li {
    grid-template-columns: 1.1rem minmax(0, 1fr) auto;
  }
  .people-head .cols {
    display: none;
  }
  .person {
    display: flex;
    flex-direction: column;
    flex: 1 1 12rem;
    min-width: 10rem;
    gap: 0.1rem;
  }
  .person > .pname,
  .person > .words,
  .person > .tabaqa {
    flex: none;
    min-width: 0;
  }
  .person > .words,
  .person > .tabaqa {
    color: var(--muted);
  }
  .person > .words:empty,
  .person > .tabaqa:empty,
  .person > .died:empty {
    display: none;
  }
  /* the death year under the name and the words, the panel's width, not a sliver beside them */
  .person > .died {
    flex: none;
    max-width: none;
  }
}
/* «الروايات»: a book per row, opened in place on his hadiths in it */
.books {
  list-style: none;
  margin: 0;
  padding: 0;
}
.books > li {
  border-bottom: 1px solid var(--border);
}
.book-row {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 0.3rem 0.2rem;
}
.fold {
  flex: 1 1 auto;
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
  padding: 0.25rem 0.3rem;
  border: none;
  border-radius: 6px;
  background: none;
  color: var(--text);
  font: inherit;
  text-align: start;
  cursor: pointer;
}
.fold:hover {
  background: var(--surface-2);
}
.fold[aria-expanded="true"] {
  color: var(--accent);
  font-weight: 600;
}
.fold .pi {
  flex: none;
  font-size: 0.8rem;
  color: var(--muted);
}
.to-book {
  flex: none;
  padding: 0.25rem 0.4rem;
  color: var(--muted);
}
.to-book:hover {
  color: var(--accent);
}
.book-hadiths {
  padding: 0.2rem 0.2rem 0.8rem;
  padding-inline-start: 1.6rem;
}
.bio {
  padding: 0.7rem 0;
  border-bottom: 1px solid var(--border);
}
/* an entry's book, part and page as a saying's reference (ReferenceLink.vue), with the author's death */
.bio-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0.2rem 0.8rem;
  font-size: 0.88rem;
}
.bio-died {
  font-size: 0.8rem;
}
/* «تصنيفات خاصة»: the types, a heading each over its sayings by critic; the narrators a saying names under it */
.class-index {
  display: flex;
  flex-wrap: wrap;
  gap: 0.35rem;
  margin-bottom: 0.6rem;
}
.class-index .chip {
  border: 1px solid transparent;
  font-family: inherit;
  cursor: pointer;
}
.class-index .chip:hover {
  border-color: var(--accent);
}
.class + .class {
  margin-top: 1.4rem;
}
.class-name {
  margin: 0 0 0.2rem;
  padding: 0.3rem 0.6rem;
  border-radius: 6px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 1.1rem;
}
.related {
  display: flex;
  flex-wrap: wrap;
  gap: 0.2rem 1.1rem;
  margin: 0.2rem 0 0;
  font-size: 0.92rem;
}
</style>
