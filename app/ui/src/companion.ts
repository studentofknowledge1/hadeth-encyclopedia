// Who tells a hadith, before its matn: «عن أبي سعيد الخدري رضي الله عنه قال: قال رسول الله ﷺ:», the end of the chain in the
// text's own words, from the Companion on (a matn copied alone did not say who said it). A mursal, which names no
// Companion, begins at the Follower who tells it («عن الحسن أن وفد ثقيف أتوا رسول الله ﷺ»). Only the joining
// «عن … قال» is ours, where the chain has «سمعت أبا سعيد يقول». Where the text does not let this be told surely nothing is
// given and the matn stands alone, as before: a saying of a Companion or a Follower (its matn is tagged so), several
// tellers, none tagged, a man named only as another's («عن جده»), someone else's words before the matn. So the
// Prophet ﷺ is never named where the text does not name him.
import { plainLines } from "./markup";

/** Letters only, one form of each. */
const fold = (s: string): string =>
  s
    .replace(/[\u0610-\u061A\u064B-\u065F\u0670\u0640\u06D6-\u06ED]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ى/g, "ي")
    .replace(/ة/g, "ه");

/** The words of a text by their letters (`key`, "" for a mark alone); `stops`: a mark ends it («قال:»). */
const wordsOf = (s: string): { text: string; key: string; stops: boolean }[] =>
  s.split(/\s+/).filter((w) => w !== "").map((text) => ({ text, key: fold(text).replace(/[^\p{L}]/gu, ""), stops: /[^\p{L}\p{M}\u0640]$/u.test(text) }));

/** The Prophet's own words and deeds, and the sacred hadith; what only has the ruling of his (له_حكم_الرفع) is said by a
 *  Companion. */
const HIS = ["مرفوع", "قدسي"];
const PEACE = "صلي الله (?:تعالي )?عليه (?:و(?:علي )?اله )?وسلم";
const PROPHET = `(?:رسول الله|النبي|نبي الله|محمد|ابو القاسم|ابا القاسم|ابي القاسم)`;
/** What may stand between the Companion's name and what he tells. */
const HONOUR = [
  "(?:رضي|رضوان) الله (?:تعالي )?(?:عنهما|عنهم|عنها|عنه|عليهما|عليها|عليه)",
  "عليهما السلام|عليها السلام|عليه السلام|رحمه الله",
  "ام المومنين|ام المؤمنين",
  `(?:زوج|صاحب|خادم|مولي) ${PROPHET}(?: ${PEACE})?`,
].join("|");
/** Then how his telling begins. */
const TELLS = /^(?:(?:و|ف)?(?:قال|قالت|قالا|يقول|تقول)|انه|انها|انهما|ان|عن|سمعت|رفعه|يرفعه|ترفعه|رفع|يبلغ به|روايه)(?= |$)/;
/** After «قال» without a mark: what he said it of or began with, else the word is another speaker («قال عمرو: دخل»). */
const HIS_WORDS = new Set("رسول النبي نبي محمد لي لنا له لها لهم سمعت سمعنا كنا كنت كان ان انه انها عن الله قال قلت قلنا يا ما لا لما رايت نهي نهانا امر امرنا امرني خرج خرجنا خطب خطبنا بينا بينما اتيت جاء قام بعث بعثنا بعثني دخل دخلت صلي صليت صلينا".split(" "));
const SAYS = /^(?:و|ف)?(?:قال|قالت|قالا|يقول|تقول)$/;
/** The most words of what stands before the matn. */
const MOST = 30;

/** The words that bring in the Companion's name, his name being in the genitive after the first only. */
const BRINGS = ["سمعت", "سمع", "سمعنا", "سمعا", "حدثني", "حدثتني", "حدثنا", "حدثتنا", "حدثه", "حدثته", "حدثهم", "اخبرني", "اخبرتني", "اخبرنا", "اخبرتنا", "اخبره", "اخبرته", "اخبرهم", "انباني", "انبانا", "ثنا", "ثني", "نا", "ان"];
const SAID = ["قال", "قالت"];
/** Words that name a man by another, who is in the chain left out. */
const KIN = /^(?:و|ل|ب)?(?:اب|جد|ام|عم|خال|اخ|زوج|مولا|مولي|ابن|بنت|ابنه)(?:ي|و|ا|ت)?(?:ه|ها|هم|هما|ي|ك|كم|نا)$/;
/** «قال لعلي»: he is spoken to, he does not tell. */
const TO_HIM = /^ل(?!قيط|بيد|باب|يلي|بني|بيب)/;

/** The words that a genitive follows. */
const HEADS = /^(?:و?(?:ابي|ابو|ابا|ام|ابن|بن|بنت|ابنه|عبد|عبيد))$/;

/** A name as it is said after «عن»: «أبا سعيد الخدريَّ» is «أبي سعيد الخدري», the vowels of the case left out. Null when it
 *  is not sure. */
function afterAn(name: string): string | null {
  const words = name.trim().split(/\s+/);
  const out: string[] = [];
  for (const [i, w] of words.entries()) {
    const f = fold(w);
    if (/^(?:ذو|ذا|اخو|اخا|رجلان|رجلين)$|ون$/.test(f) || (i > 0 && /^(?:ابو|ابا)$/.test(f))) return null;
    if (/^(?:ابو|ابا)$/.test(f)) out.push("أَبِي");
    else if (i > 0 && HEADS.test(fold(words[i - 1] ?? ""))) out.push(w);
    else out.push(w.replace(/(?:\u064Bا|ا\u064B)(?=[^\p{L}\p{M}]*$)/u, "").replace(/[\u064B\u064C\u064E\u064F](?=\u0651?[^\p{L}\p{M}]*$)/u, ""));
  }
  return out.join(" ");
}

const TELLER = /<راوي(?=\s)([^>]*نوع="راوي_الحديث"[^>]*)>([\s\S]*?)<\/راوي>/g;
/** What begins a part of a text that is not the telling. */
const APART = /<(?:راوي|راو_|قول|متن|علم_رجل|هامش|FootNote|Margin|سند_مخفي|نه)[\s_/>]/;

/** What stands before the matn (`kind` of it as the markup says) from the Companion on, ending as the text has it («قال : »);
 *  null when it cannot be told surely. `head`: the markup before the matn. */
export function tellerOf(head: string, kind: string | null): string | null {
  if (kind === null || !HIS.includes(kind)) return null;
  const tellers = [...head.matchAll(TELLER)];
  const last = tellers.at(-1);
  if (last === undefined || new Set(tellers.map((m) => /ربط="\s*(\d+)/.exec(m[1] ?? "")?.[1] ?? "")).size > 1) return null;
  const after = head.slice(last.index + last[0].length);
  if (APART.test(after)) return null;
  const name = plainLines(last[2] ?? "");
  const told = plainLines(after);
  if (name === "" || name.includes("\n") || told.includes("\n")) return null;
  const first = fold(name).split(/\s+/)[0] ?? "";
  const bareName = fold(name).replace(/[^\p{L} ]/gu, "").trim();
  if (KIN.test(first) && !/ (?:بن|ابن|بنت) /.test(`${bareName} `) && first !== "ابي" && first !== "ابو" && first !== "ابا" && first !== "ام") return null;
  if (!bareName.includes(" ") && /^(?:ابي|امي|عمي|خالي|جدي|اخي)$/.test(bareName)) return null;

  if (["من", "بعض"].includes(first) || TO_HIM.test(first)) return null;

  const words = wordsOf(told);
  if (words.filter((w) => w.key !== "").length > MOST) return null;
  const said = words.map((w) => w.key).filter((k) => k !== "").join(" ");
  const rest = said.replace(new RegExp(`^(?:(?:${HONOUR})(?: |$))+`), "");
  if (rest !== "" && !TELLS.test(rest)) return null;
  if (words.some((w, i) => SAYS.test(w.key) && !w.stops && words[i + 1] !== undefined && words[i + 1]?.key !== "" && !HIS_WORDS.has(words[i + 1]?.key ?? ""))) return null;

  const before = wordsOf(plainLines(head.slice(0, last.index))).map((w) => w.key).filter((k) => k !== "");
  let by = before.at(-1) ?? "";
  // «عن جده أبي موسى»: the name itself is given; one word («عن أبيه العباس») may be taken for another of that name
  if (KIN.test(by)) {
    if (!bareName.includes(" ")) return null;
    by = before.at(-2) ?? "";
  }
  // the verb after his name and what honours it
  const verb = words.find((w) => w.key === rest.split(" ")[0] && w.key !== "")?.text;
  if (by === "عن") return join(name, told, verb);
  const asked = SAID.includes(by.replace(/^ف/, ""));
  if (!asked && !BRINGS.includes(by.replace(/^و/, ""))) return null;
  const his = afterAn(name);
  if (his === null) return null;
  if (!asked) return join(his, told, verb);
  // «قال أبو هريرة: قال رسول الله»: the verb was before the name, and goes after what honours it
  if (rest !== "" && !/^(?:قال|سمعت)/.test(rest)) return null;
  const honours = words.filter((w) => w.key !== "").length - (rest === "" ? 0 : rest.split(" ").length);
  const at = words.findIndex((_, i) => words.slice(0, i).filter((w) => w.key !== "").length === honours);
  const cut = honours === 0 ? 0 : at < 0 ? words.length : at;
  const texts = words.map((w) => w.text);
  return join(his, [...texts.slice(0, cut), by.endsWith("ت") ? "قَالَتْ" : "قَالَ", ...texts.slice(cut)].join(" "), undefined);
}

/** «عن» with the name and what follows it; its verb «يقول», after «سمعت», is «قال». */
function join(name: string, told: string, verb: string | undefined): string {
  const said = verb !== undefined && /^[يت]قول$/.test(fold(verb).replace(/[^\p{L}]/gu, ""))
    ? told.replace(verb, verb.replace(/[\p{L}\p{M}]+/u, (w) => (fold(w).startsWith("ت") ? "قَالَتْ" : "قَالَ")))
    : told;
  return `عَنْ ${name}${/^[،:؛]/.test(said) ? "" : " "}${said}`.replace(/[^\S\n]+/g, " ").trim();
}
