// The terms of the science of hadith met in a scholar's words («ثقة يدلس», «حديث منكر»): each opens its entry in
// «المصطلحات» (المعاجم والفهارس), what the books of the science say of it. A wrong link is worse than none, so a word is
// one only where its sense is sure: the rules come from the words of the data itself (every rank of the Taqrib and of
// al-Dhahabi, every ruling), and what the word means elsewhere is left out: «منكر الحديث» is said of a man, «اختلط
// عليه» is a confusion, «قراءة شاذة» is of the Quran. «متروك», «كذاب», «يهم», «حسن», «صحيح» and «صدوق» are no links: the
// entries have a list of texts and no definition, or there is none. First met, first linked: once a text.
// Resting on one shows its definition (termCard.ts), from the texts named here (`defs`): each read whole and found to say
// what the term is. The data ties 1 to 9 texts to a term, in three books, and some of the ties are wrong or of no help:
//   مجهول عين 832822 (defines المستور), مجهول حال 746384, 746632, 832822 (the unknown in person, unknown names)
//   الغريب 746562 (defines العزيز), 832660 (one word in passing)
//   الشاذ 746638 (of a man whose memory is always bad), 832630 and 832663 (in passing, half of what it is)
//   المنكر 746360 (is of الاعتبار), 746593 («its opposite is called المنكر», of what is not said)
//   المرسل 832698 (the disputes on it, what it is stands before them), 832738 (الإرسال as set against التدليس)
//   المنقطع 832678 (المقطوع, by a usage the book itself calls far-fetched)
//   المدلس 832739 (what becomes of his hadith, by one of five opinions)
//   المرفوع 746345, 832686 and الموقوف 746345 (what a certain saying of a Companion is counted as)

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
  /** the texts that define it, in the order of their books and so of their authors */
  defs: readonly number[];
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
  { node: 26, name: "المدلس", defs: [746615, 832736, 832738, 832741, 832743], word: word(`${T}(?:مدلس|تدليس)(?:ا|ه|ين|ون)?|[وفبل]?تدليس[اه]?|${J}ي?دلس(?:ه|ها)?`) },
  { node: 48, name: "المختلط", defs: [746638], word: word(`${J}[اي]ختلط|${T}مختلط(?:ا|ين|ون)?|[وفبل]?ال?اختلاطه?|[وف]?الاختلاط`), notBefore: /^(?:علي|في|عن|أمر|ب(?!آخر|أخر|أ?خر))/ },
  { node: 48, name: "المختلط", defs: [746638], word: word(`${J}خلط`), next: /^(?:بعد|بآخره|بأخرة|بآخرة|بأخره)$/ },
  { node: 14, name: "المنكر", defs: [746358, 746622, 832749], word: word(`${J}منكر[اة]?`), notBefore: OF_A_MAN },
  { node: 13, name: "الشاذ", defs: [746356, 746575, 746591, 832611, 832746, 832749], word: word(`${J}(?:ال)?شاذ[اة]?`), notAfter: /^(?:[وف]?(?:ال|ب)?قراء)/ },
  { node: 71, name: "المضطرب", defs: [746368, 746628, 832764], word: word(`${J}(?:ال)?مضطرب[اة]?`), notBefore: OF_A_MAN },
  { node: 60, name: "المعلل", defs: [746366, 746575, 746624, 832761], word: word(`${J}(?:ال)?(?:معلل|معلول|معل)[اة]?`) },
  { node: 23, name: "المرسل", defs: [746347, 746610], word: word(`${J}(?:ال)?مرسل[اة]?`) },
  { node: 25, name: "المنقطع", defs: [746347, 746349, 746615, 832710, 832712], word: word(`${J}(?:ال)?منقطع[اة]?`) },
  { node: 24, name: "المعضل", defs: [746347, 746351, 746612, 832698, 832714], word: word(`${J}(?:ال)?معضلا?`) },
  { node: 58, name: "الموضوع", defs: [746372, 746620, 832774], word: word(`${J}موضوع[اة]?`) },
  { node: 67, name: "المقلوب", defs: [746374, 746628, 832786], word: word(`${J}(?:ال)?مقلوب[اة]?`) },
  { node: 61, name: "المدرج", defs: [746370, 832767, 832771], word: word(`${J}(?:ال)?مدرج[اة]?`) },
  { node: 9, name: "الغريب", defs: [746469, 746564, 833064], word: word(`${J}غريبا?`) },
  { node: 3, name: "المتواتر", defs: [746467, 746553, 833069], word: word(`${J}(?:ال)?متواتر[اة]?`) },
  { node: 56, name: "الموقوف", defs: [746343, 746645, 832675], word: word(`${J}(?:ال)?موقوف[اة]?`) },
  { node: 54, name: "المرفوع", defs: [746341, 746645, 832666], word: word(`${J}(?:ال)?مرفوع[اة]?`) },
  { node: 38, name: "مجهول حال", defs: [746634], word: word(`${J}مجهول`), next: /^الحال$/ },
  { node: 37, name: "مجهول عين", defs: [746634], word: word(`${J}مجهول`), next: /^العين$/ },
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

export const termOf = (node: number): Term | undefined => TERMS.find((t) => t.node === node);

/** The place of a term's entry. */
export const termPath = (node: number): string => `/reference/terms/${node}`;
