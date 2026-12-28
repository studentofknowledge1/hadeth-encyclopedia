// The terms of the science of hadith met in a scholar's words («ثقة يدلس», «حديث منكر»): each opens its entry in
// «المصطلحات» (المعاجم والفهارس), what the books of the science say of it. A wrong link is worse than none, so a word is
// one only where its sense is sure: the rules come from the words of the data itself (every rank of the Taqrib and of
// al-Dhahabi, every ruling), and what the word means elsewhere is left out: «منكر الحديث» is said of a man, «اختلط
// عليه» is a confusion, «قراءة شاذة» is of the Quran. «متروك», «كذاب», «يهم», «حسن», «صحيح» and «صدوق» are no links: the
// entries have a list of texts and no definition, or there is none. First met, first linked: once a text.

/** A run of a text: plain, or a term with its entry. */
export interface Run {
  text: string;
  /** the entry's node in the tree of the terms (`expressions`) */
  term?: number;
}

interface Term {
  /** its entry, and the entry's name in the data (held to it by term-links-ui) */
  node: number;
  name: string;
  /** the word, without its harakat, whole */
  word: RegExp;
  /** the words it is no term before, or after; `next`: the only ones it is one before */
  notBefore?: RegExp;
  notAfter?: RegExp;
  next?: RegExp;
}

const J = "[وف]?";
const T = `${J}(?:ال|بال|لل)?`;
const word = (of: string): RegExp => new RegExp(`^(?:${of})$`);
const OF_A_MAN = /^الحديث$/;

export const TERMS: readonly Term[] = [
  { node: 26, name: "المدلس", word: word(`${T}(?:مدلس|تدليس)(?:ا|ه|ين|ون)?|[وفبل]?تدليس[اه]?|${J}ي?دلس(?:ه|ها)?`) },
  { node: 48, name: "المختلط", word: word(`${J}[اي]ختلط|${T}مختلط(?:ا|ين|ون)?|[وفبل]?ال?اختلاطه?|[وف]?الاختلاط`), notBefore: /^(?:علي|في|عن|أمر|ب(?!آخر|أخر|أ?خر))/ },
  { node: 48, name: "المختلط", word: word(`${J}خلط`), next: /^(?:بعد|بآخره|بأخرة|بآخرة|بأخره)$/ },
  { node: 14, name: "المنكر", word: word(`${J}منكر[اة]?`), notBefore: OF_A_MAN },
  { node: 13, name: "الشاذ", word: word(`${J}(?:ال)?شاذ[اة]?`), notAfter: /^(?:[وف]?(?:ال|ب)?قراء)/ },
  { node: 71, name: "المضطرب", word: word(`${J}(?:ال)?مضطرب[اة]?`), notBefore: OF_A_MAN },
  { node: 60, name: "المعلل", word: word(`${J}(?:ال)?(?:معلل|معلول|معل)[اة]?`) },
  { node: 23, name: "المرسل", word: word(`${J}(?:ال)?مرسل[اة]?`) },
  { node: 25, name: "المنقطع", word: word(`${J}(?:ال)?منقطع[اة]?`) },
  { node: 24, name: "المعضل", word: word(`${J}(?:ال)?معضلا?`) },
  { node: 58, name: "الموضوع", word: word(`${J}موضوع[اة]?`) },
  { node: 67, name: "المقلوب", word: word(`${J}(?:ال)?مقلوب[اة]?`) },
  { node: 61, name: "المدرج", word: word(`${J}(?:ال)?مدرج[اة]?`) },
  { node: 9, name: "الغريب", word: word(`${J}غريبا?`) },
  { node: 3, name: "المتواتر", word: word(`${J}(?:ال)?متواتر[اة]?`) },
  { node: 56, name: "الموقوف", word: word(`${J}(?:ال)?موقوف[اة]?`) },
  { node: 54, name: "المرفوع", word: word(`${J}(?:ال)?مرفوع[اة]?`) },
  { node: 38, name: "مجهول حال", word: word(`${J}مجهول`), next: /^الحال$/ },
  { node: 37, name: "مجهول عين", word: word(`${J}مجهول`), next: /^العين$/ },
];

const WORDS = /[\p{L}\p{M}\u0640\u200C\u200D]+/gu;
const bare = (s: string): string => s.replace(/[\p{M}\u0640\u200C\u200D]/gu, "");

/** A scholar's words with the terms met in them. */
export function termRuns(text: string): Run[] {
  const words = [...text.matchAll(WORDS)].map((m) => ({ at: m.index, end: m.index + m[0].length, bare: bare(m[0]) }));
  const met = new Set<number>();
  const out: Run[] = [];
  let from = 0;
  words.forEach((w, i) => {
    const [before, after] = [words[i - 1]?.bare ?? "", words[i + 1]?.bare ?? ""];
    const term = TERMS.find(
      (t) => t.word.test(w.bare) && !(t.notBefore?.test(after) ?? false) && !(t.notAfter?.test(before) ?? false) && (t.next?.test(after) ?? true),
    );
    if (term === undefined || met.has(term.node)) return;
    met.add(term.node);
    const end = term.node === 37 || term.node === 38 ? (words[i + 1]?.end ?? w.end) : w.end;
    if (w.at > from) out.push({ text: text.slice(from, w.at) });
    out.push({ text: text.slice(w.at, end), term: term.node });
    from = end;
  });
  if (from < text.length || out.length === 0) out.push({ text: text.slice(from) });
  return out;
}

/** The place of a term's entry. */
export const termPath = (node: number): string => `/reference/terms/${node}`;
