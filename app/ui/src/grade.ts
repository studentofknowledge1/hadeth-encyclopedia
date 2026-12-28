import { reactive } from "vue";
import { get, type Schemas } from "./api";
// A narrator's grade, as talib-core reads it from Ibn Hajar's words in the Taqrib (taqrib.rs): the colour of the dots
// says what his hadith is worth, by the kind of reservation in those words, and the rank shown stays his Taqrib rank, the same on every screen (the chain tree, the narrator's teachers and
// students, the narrator's card), but for the few decided by id (taqrib.rs `DECIDED_BY_ID`), whose
// rank is changed with the colour where the two would disagree.

export type Grade = Schemas["Grade"];
/** `from`: the book the grade was read from when not the Taqrib (the opening of the narrator's entry there). */
export type Verdict = Schemas["Verdict"];

export const NO_VERDICT: Verdict = { grade: "none", rank: null, by: null, from: null };

/** The legend's order, from the Companions down. */
export const GRADES: Grade[] = ["companion", "companion_disputed", "thiqa", "saduq", "lesser", "majhul", "weak", "rejected", "none"];

export const GRADE_LABEL: Record<Grade, string> = {
  companion: "صحابي",
  companion_disputed: "مختلف في صحبته",
  thiqa: "ثقة",
  saduq: "صدوق، حسن الحديث",
  lesser: "يعتبر به، حسن بمتابعة",
  majhul: "مستور أو مجهول",
  weak: "ضعيف",
  rejected: "متروك أو متهم بالكذب أو كذاب",
  // the legend's: no rank in the Taqrib, whether it does not name him or names him without one (`verdictText` tells)
  none: "بلا مرتبة في التقريب",
};

/** A narrator with no grade: the Taqrib does not name him (`by` null), or names him without a rank (`by` ibn_hajar). */
const NOT_IN_TAQRIB = "لم يذكره ابن حجر في التقريب";
const UNRANKED = "ذكره ابن حجر في التقريب بلا مرتبة";

/** The grade's name for one narrator: for no grade, whether the Taqrib names him. */
export function gradeLabel(v: Verdict): string {
  if (v.grade !== "none") return GRADE_LABEL[v.grade];
  return v.by === "ibn_hajar" ? UNRANKED : NOT_IN_TAQRIB;
}

/** The Taqrib's twelve ranks, by number, for the card. */
const RANK_NAME = ["", "الأولى", "الثانية", "الثالثة", "الرابعة", "الخامسة", "السادسة", "السابعة", "الثامنة", "التاسعة", "العاشرة", "الحادية عشرة", "الثانية عشرة"];

const SOURCE_TEXT: Record<Schemas["GradeSource"], string> = {
  lisan: "على قول ابن حجر في لسان الميزان",
  siyar: "على قول الذهبي في سير أعلام النبلاء",
  daw: "على قول السخاوي في الضوء اللامع",
};

/** What a dot says when asked: the grade, its Taqrib rank, and whose words it was read from. */
export function verdictText(v: Verdict | undefined): string {
  const g = v ?? NO_VERDICT;
  // no grade: no rank, and no other book's (`or_from_biography` gives a grade or nothing)
  if (g.grade === "none") return gradeLabel(g);
  const parts = [gradeLabel(g)];
  if (g.rank !== null && g.rank >= 1 && g.rank <= 12) parts.push(`المرتبة ${RANK_NAME[g.rank]} في التقريب`);
  // not in the Taqrib (a compiler after its men: al-Hakim, al-Tabarani, …): his entry in another book
  if (g.from != null) parts.push(SOURCE_TEXT[g.from]);
  else if (g.by === "dhahabi") parts.push("على قول الذهبي");
  return parts.join("، ");
}

// The grades of the narrators named in the texts, read in one call per batch of new names and kept for the session.

const known = reactive(new Map<number, Verdict>());
const asked = new Set<number>();
/** Those asked that are no narrators of ours: a few scholars the data names without a record. */
const absent = reactive(new Set<number>());
export const noRecord = (id: number): boolean => absent.has(id);
let batch: number[] = [];
let queued = false;

async function readGrades(): Promise<void> {
  const ids = batch;
  batch = [];
  queued = false;
  try {
    (await get("/v1/narrators/grades", { ids: ids.join(",") })).forEach((r) => known.set(r.id, r.grade));
    ids.filter((n) => !known.has(n)).forEach((n) => absent.add(n));
  } catch {
    ids.forEach((n) => asked.delete(n));
  }
}

/** A narrator's grade once read (undefined until then); asking for it reads it with the others asked meanwhile. */
export function gradeOfNarrator(id: number): Verdict | undefined {
  if (!asked.has(id)) {
    asked.add(id);
    batch.push(id);
    if (!queued) {
      queued = true;
      queueMicrotask(() => void readGrades());
    }
  }
  return known.get(id);
}
