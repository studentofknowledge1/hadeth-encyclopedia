// A text copied with its reference, by «انسخ» (CopyMenu.vue) and the large card's buttons (ReferenceCard.vue): the whole
// text, or the matn alone, as the book has it, without the markup and the numbers the reader hides; then its book, its
// number, its part and page. And the takhreej of a hadith copied whole, as a takhreej is written.
import { tellerOf } from "./companion";
import { counted } from "./counted";
import { MAC } from "./keys";
import { plainLines, plainText } from "./markup";
import { ar } from "./prefs";
import type { Soundness } from "./soundness";
import type { Narration } from "./takhreej";

export interface Cited {
  content: string | null;
  book: string | null | undefined;
  number?: string | null;
  part?: number | null;
  page?: number | null;
}

/** A pair of marks that the matn's tag can cut («… رَبِّ </متن>" . »): given back to the matn. */
const PAIRS = [['"', '"'], ["«", "»"], ["(", ")"], ["[", "]"]] as const;

function whole(matn: string, before: string, after: string): string {
  let out = matn;
  for (const [open, close] of PAIRS) {
    const opened = out.split(open).length - 1;
    const closed = out.split(close).length - 1;
    const odd = open === close ? opened % 2 === 1 : opened !== closed;
    if (!odd) continue;
    if ((open === close || opened > closed) && after.trimStart().startsWith(close)) out += close;
    else if ((open === close || closed > opened) && before.trimEnd().endsWith(open)) out = open + out;
  }
  return out;
}

/** The matn as the books' markup tags it (`<متن>`), one inside another once; the words between two are told by «…». Null
 *  when none is tagged («بمثله», a saying of the author): where it begins is not guessed. */
function readMatn(content: string): { matn: string; parts: { from: number; to: number }[] } | null {
  const found: { from: number; to: number }[] = [];
  let depth = 0;
  for (const m of content.matchAll(/<(\/?)متن(?=[\s>])[^>]*>/g)) {
    if (m[1] === "") {
      if (depth++ === 0) found.push({ from: m.index, to: content.length });
    } else if (depth > 0 && --depth === 0) found[found.length - 1]!.to = m.index + m[0].length;
  }
  let out = "";
  let end = 0;
  for (const { from, to } of found) {
    const matn = plainLines(content.slice(from, to));
    if (matn === "") continue;
    const between = plainLines(content.slice(end, from));
    out += out === "" ? matn : /[\p{L}\p{N}]/u.test(between) ? ` … ${matn}` : `${between.startsWith("،") ? "" : " "}${between}${between === "" ? "" : " "}${matn}`;
    end = to;
  }
  if (out === "") return null;
  const parts = found.filter((f) => plainLines(content.slice(f.from, f.to)) !== "");
  return { matn: out, parts };
}

/** The matn alone ([`readMatn`]), its pairs of marks whole. */
export function matnOf(content: string | null): string | null {
  const read = content === null ? null : readMatn(content);
  return content === null || read === null
    ? null
    : whole(read.matn, plainLines(content.slice(0, read.parts[0]!.from)), plainLines(content.slice(read.parts.at(-1)!.to)));
}

/** The matn after who tells it («عن أبي سعيد الخدري قال: قال رسول الله ﷺ: …», companion.ts), when the text lets that be told
 *  surely; else the matn alone. Of several matns one may be another's: he is told of one only. */
export function toldMatn(content: string | null): string | null {
  const read = content === null ? null : readMatn(content);
  if (content === null || read === null) return null;
  const [{ from, to }, ...others] = read.parts as [{ from: number; to: number }];
  const kinds = new Set([...content.slice(from, to).matchAll(/<متن(?=\s)[^>]*نوع="([^"]*)"/g)].map((m) => m[1]!));
  const teller = others.length === 0 && kinds.size === 1 ? tellerOf(content.slice(0, from), [...kinds][0]!) : null;
  return teller === null ? matnOf(content) : quoted(teller, read.matn, plainLines(content.slice(to)));
}

/** The teller and the matn, a mark opened before the matn and closed after it kept with both, one never closed left out. */
function quoted(teller: string, matn: string, after: string): string {
  const text = whole(`${teller} ${matn}`, "", after);
  const open = /\s*["«({[]\s*$/.exec(teller);
  const mark = open?.[0].trim() ?? "";
  const close = ({ '"': '"', "«": "»", "(": ")", "[": "]", "{": "}" } as Record<string, string>)[mark];
  if (open === null || close === undefined) return text;
  const count = (c: string): number => text.split(c).length - 1;
  const paired = mark === close ? count(mark) % 2 === 0 : count(mark) === count(close);
  return paired ? text : whole(`${teller.slice(0, open.index)} ${matn}`, "", after);
}

/** «(صحيح البخاري، حديث 1، جزء 1 صفحة 6)», each part of it there when it is known; empty for none. */
export function reference(c: Omit<Cited, "content">): string {
  const at = c.page ? `${c.part ? `جزء ${ar(c.part)} ` : ""}صفحة ${ar(c.page)}` : "";
  const head = [c.book?.trim() ?? "", c.number?.trim() ? `حديث ${ar(c.number.trim())}` : "", at].filter(Boolean);
  return head.length > 0 ? `(${head.join("، ")})` : "";
}

function withReference(text: string, c: Cited): string {
  const at = reference(c);
  return at === "" ? text : `${text}\n\n${at}`;
}

/** What the scholars ruled on a hadith, as the line of soundness quotes it, a scholar a line: «الترمذي: «هذا حديث حسن
 *  صحيح» (جامع الترمذي، حديث 81، جزء 1 صفحة 121)». Only rulings on this very text, each with the book and the page it is
 *  in. One, or the first for and the first against when they differ (`rulings` has both then). Nothing when there is
 *  criticism that is not among them: the copy would show the favourable side alone, and a count of ours has no source. */
export function rulingsOf(s: Soundness | null): string[] {
  const on = s === null || s.objection !== null ? [] : s.rulings.filter((r) => r.route === null);
  if (!on.every((r) => r.source.book_title?.trim() && r.source.page)) return [];
  return on.map((r) => `${r.scholar_name}: «${r.text}» ${reference({ book: r.source.book_title, number: r.source.hadith_number, part: r.source.part, page: r.source.page })}`);
}

/** A copied hadith with those under its reference. */
export const withRulings = (text: string, s: Soundness | null): string => [text, ...rulingsOf(s)].join("\n");

/** «text\n\n(book، حديث 12، جزء 7 صفحة 111)», each part of the reference there when it is known. */
export const citedText = (c: Cited): string => withReference(plainLines(c.content ?? ""), c);

/** The same of the matn and who tells it; null when none is tagged. */
export function citedMatn(c: Cited): string | null {
  const matn = toldMatn(c.content);
  return matn === null ? null : withReference(matn, c);
}

/** A narration as a takhreej cites it: «البخاري في «صحيحه» (١/٦) برقم (١)», each part of it there when it is known; the
 *  data has the author's name and the book's for this. */
export function citation(n: Narration): string {
  const book = `«${n.cited_as?.trim() || n.title}»`;
  const at = n.page ? `(${n.part ? `${ar(n.part)}/` : ""}${ar(n.page)})` : "";
  const number = n.number?.trim();
  return [n.author?.trim() ? `${n.author.trim()} في ${book}` : book, at, number ? `برقم (${ar(number)})` : ""].filter(Boolean).join(" ");
}

/** Whether a narration is known to be worded otherwise than the hadith, or not known to have its words: it is set apart, so
 *  that nobody writes «رواه أبو داود» of words he does not have. */
export const wordedOtherwise = (n: Narration): boolean => n.same_words === false;

/** The heading over those. */
export const otherWording = (n: number): string => `${counted(n, PLACES_OF)} بلفظ مختلف قليلًا أو كثيرًا، أو لم يُذكر:`;

/** The takhreej of a hadith as text: a line that says of which hadith, by its opening words and its reference, then each
 *  narration on a line of its own, the hadith itself among them, in the order given (the books' order in the app); those
 *  worded otherwise after the others, under a heading. */
export function takhreejText(all: readonly Narration[], hadith: number, opening: string | null | undefined): string {
  const own = all.find((n) => n.id === hadith);
  const words = plainText(opening ?? "").replace(/\s+/g, " ").trim();
  const where = own === undefined ? "" : ` (${[own.title, own.number?.trim() ? `حديث ${ar(own.number.trim())}` : ""].filter(Boolean).join("، ")})`;
  const head = `تخريج حديث${words === "" ? "" : ` «${words}»`}${where}، في ${counted(all.length, PLACES)}:`;
  const [same, others] = [all.filter((n) => !wordedOtherwise(n)), all.filter(wordedOtherwise)];
  return [head, "", ...same.map(citation), ...(others.length === 0 ? [] : ["", `ومنها ${otherWording(others.length)}`, "", ...others.map(citation)])].join("\n");
}
const PLACES_OF = ["موضع واحد", "موضعان", "مواضع", "موضعًا", "موضع"] as const;
const PLACES = ["موضع واحد", "موضعين", "مواضع", "موضعًا", "موضع"] as const;

/** Why the matn's button is off for a text. */
export const NO_MATN = "لم يُميَّز المتن في هذا النص: انسخ النص كاملًا";

/** Puts a text in the clipboard; false when it is unavailable (the text can still be selected by hand). */
export async function toClipboard(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

/** The same of a text still being read; false when there is none too. A Mac's web view opens the clipboard only as the
 *  click is handled, not once an answer has come: there the text is promised to it at once. */
export async function toClipboardWhenRead(text: Promise<string | null>): Promise<boolean> {
  if (!MAC) {
    const read = await text;
    return read !== null && (await toClipboard(read));
  }
  const promised = text.then((read) => {
    if (read === null) throw new Error("no text to copy");
    return new Blob([read], { type: "text/plain" });
  });
  // the clipboard may refuse before it looks at the text
  promised.catch(() => undefined);
  try {
    await navigator.clipboard.write([new ClipboardItem({ "text/plain": promised })]);
    return true;
  } catch {
    return false;
  }
}
