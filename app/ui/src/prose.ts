// How a book's text is laid out to be read. The breaks shown are the source's own (`<نه/>`, the end of a paragraph or a line
// of the edition; a line of poetry, `<شطر_بيت>`), and in a commentary no other. A long hadith is one block in most editions
// (البخاري 7, 7,000 letters, has one break): there a matn too long to be read as a block gets paragraphs of ours
// (paragraphs), each begun after a stop or a comma the edition has. No word or mark is added, and what is copied (copy.ts)
// is the source's. The words of the hadith a commentary stops at, «قوله : ( … )», are bold.
// PieceText.vue draws with it, so every text of the books, in every screen, is laid out alike.
import { isHidden } from "./markup";

/** The end of a paragraph, or of a line, in the source. */
export const BREAK = "نه";
/** The numbers the app says elsewhere (the hadith's, the paragraph's). */
export const SKIPPED = new Set(["رقم_الفقرة", "رقم_حديث", "هامش", "Margin", BREAK]);

/** Only what ends a sentence: it stays on the line it ends, though the source has it after the break («</متن>⏎ .»). */
const TAIL = /^[\s.،؛;,:!؟?)\]»]*$/;
export const isTail = (text: string): boolean => TAIL.test(text);

/** Whether an element draws words (a break before one that draws none would leave an empty line). */
export function hasWords(n: Node): boolean {
  if (n.nodeType === 3) return !isTail(n.textContent ?? "");
  if (n.nodeType !== 1 || SKIPPED.has((n as Element).tagName) || isHidden((n as Element).tagName)) return false;
  for (let c = n.firstChild; c !== null; c = c.nextSibling) if (hasWords(c)) return true;
  return false;
}

/** The last text of the document that is drawn: no break after it. */
export function lastWords(root: Node): Node | null {
  for (let c = root.lastChild; c !== null; c = c.previousSibling) {
    if (!hasWords(c)) continue;
    return c.nodeType === 3 ? c : lastWords(c);
  }
  return null;
}

/** The line breaks an indented markup has between its elements (التمهيد) are not the text's. */
export const unindented = (text: string): string => (text.includes("\n") ? text.replace(/\s*\n {2,}/g, " ") : text);

const M = "\\p{M}*";
/** The characters round a word marked for a search (marks.ts): taken with the word, never cut from it. */
const X = "[\\uE001\\uE100-\\uE8FF]*";
/** A number between them («( 26 ) بَاب») is no quoted words. */
const QUOTED = `(?:\\((?=[^()]*\\p{L})[^()]{1,400}\\)|"(?=[^"]*\\p{L})[^"]{1,400}"|«(?=[^«»]*\\p{L})[^«»]{1,400}»)`;
/** «قوله», alone, or with a few words («في الرواية الثالثة», «صلى الله عليه وسلم») and the words it is about. */
const SAID = `${X}ق${M}و${M}ل${M}ه${M}(?![\\p{L}])${X}(?:[^().،؛:"«»\\n]{0,60}:?\\s*${QUOTED})?`;
/** At the start of a paragraph: after its number («174 172 -») and «و». */
const OPENS = new RegExp(`^((?:\\s*\\d+)*\\s*-?\\s*(?:و${M}\\s?)?)(${SAID}|${QUOTED})`, "u");
/** Inside one, after a stop, only with the words it is about: «قوله» alone there can be anyone's saying. */
const WITHIN = new RegExp(`([.،؛]\\s*(?:و${M}\\s?)?)(${X}ق${M}و${M}ل${M}ه${M}${X}\\s*:?\\s*${QUOTED})`, "gu");

/** A commentary's text cut at the words of the hadith it explains (`said`); `opens` when it starts a paragraph. */
export function lemmas(text: string, opens: boolean): { text: string; said: boolean }[] {
  const out: { text: string; said: boolean }[] = [];
  let at = 0;
  const take = (from: number, to: number): void => {
    if (from > at) out.push({ text: text.slice(at, from), said: false });
    out.push({ text: text.slice(from, to), said: true });
    at = to;
  };
  const first = opens ? OPENS.exec(text) : null;
  if (first) take(first[1]!.length, first[0].length);
  WITHIN.lastIndex = at;
  for (let m = WITHIN.exec(text); m !== null; m = WITHIN.exec(text)) take(m.index + m[1]!.length, m.index + m[0].length);
  if (at < text.length) out.push({ text: text.slice(at), said: false });
  return out;
}

/** A matn's paragraph longer than this (letters and spaces, without the vowels; about eight lines) is divided. */
const LONG = 600;
/** What a part of it has at least; a turn of a dialogue may be short. */
const PART = 180;
const TURN = 20;
/** The end of a verse of the Quran, which often has no stop after it. */
const VERSE = "\u0002";
/** «قال»، «فقالت»، «قالوا»، «قلت»…, with who said it, up to the colon. */
const SPEECH = /^[وف]?(?:قال|قالت|قالا|قالوا|قلت|قلنا|يقول|تقول)(?![\p{L}])[^:.،؛؟!]{0,60}:/u;
/** The next event of a story. */
const STEP = /^(?:ثم|فلما|ولما|فبينما|فبينا)(?![\p{L}])/u;
/** «فلما رأى نفرتهم ، وأيس ، قال : …», «إذا …»: a clause that waits for its answer, which stays with it. */
const WAITS = /(?:^|[\s"«])[وف]?(?:لما|إذا|بينما|بينا|لو|لولا|لئن)(?![\p{L}])[^،؛.؟!]*[،؛](?:\s*و[^،؛.؟!]*[،؛])*\s*$/u;

interface Letter {
  node: Text;
  at: number;
}

/** The breaks of ours in a paragraph `text` (without vowels), as places in it: a turn of speech after a stop always; then,
 *  while a part is too long, the place nearest its middle, a stop before a comma, and a comma only before a speech or the
 *  next event. */
export function breaks(text: string): number[] {
  if (text.length <= LONG) return [];
  const turns: number[] = [];
  const ranks: number[][] = [[], [], []];
  let depth = 0;
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i]!;
    if (c === "(" || c === "[") depth++;
    else if (c === ")" || c === "]") depth = Math.max(0, depth - 1);
    else if (c === '"') quoted = !quoted;
    const stop = c === "." || c === "!";
    if (depth > 0 || !(stop || c === "،" || c === "؛" || c === VERSE)) continue;
    // the closing marks after it stay with it
    let to = i + 1;
    let open = quoted;
    while (to < text.length && (/[\s.!»\u0002]/.test(text[to]!) || (text[to] === '"' && open))) {
      if (text[to] === '"') open = false;
      to++;
    }
    if ((to === i + 1 && c !== VERSE) || to >= text.length) continue;
    const next = text.slice(to, to + 80).replace(/^["«]\s*/, "");
    const speech = SPEECH.test(next);
    if (stop || c === VERSE) {
      if (speech) turns.push(to);
      else if (stop) ranks[0]!.push(to);
    } else if (speech || STEP.test(next)) {
      if (/^[وف]لما/.test(next) || !WAITS.test(text.slice(Math.max(0, i - 160), to))) ranks[speech ? 1 : 2]!.push(to);
    }
  }
  const out: number[] = [];
  let from = 0;
  for (const t of turns) {
    if (t - from < TURN || text.length - t < TURN) continue;
    out.push(t);
    from = t;
  }
  const divide = (a: number, b: number): void => {
    if (b - a <= LONG) return;
    for (const rank of ranks) {
      const fit = rank.filter((x) => x - a >= PART && b - x >= PART);
      if (fit.length === 0) continue;
      const middle = (a + b) / 2;
      const x = fit.reduce((p, q) => (Math.abs(q - middle) < Math.abs(p - middle) ? q : p));
      out.push(x);
      divide(a, x);
      divide(x, b);
      return;
    }
  };
  [0, ...out].forEach((a, i, all) => divide(a, all[i + 1] ?? text.length));
  return out.sort((a, b) => a - b);
}

/** Gives the long paragraphs of each matn of a text its breaks, as the source marks its own. */
export function paragraphs(doc: Document): void {
  for (const matn of Array.from(doc.getElementsByTagName("متن"))) {
    if (matn.parentElement?.closest("متن, شرح") || (matn.textContent ?? "").length <= LONG) continue;
    let text = "";
    let letters: Letter[] = [];
    const end = (): void => {
      const places = breaks(text).map((b) => letters[b]!);
      // from the last to the first: a text cut at a place keeps the places before it
      for (const { node, at: letter } of places.reverse()) {
        let at = letter;
        while (at > 0 && /[\uE000-\uF8FF]/.test(node.data[at - 1]!)) at--;
        let before: Node = at > 0 ? node.splitText(at) : node;
        // before the link or the word it begins, not inside
        while (before.previousSibling === null && before.parentNode !== matn) before = before.parentNode!;
        before.parentNode!.insertBefore(doc.createElement(BREAK), before);
      }
      [text, letters] = ["", []];
    };
    const read = (n: Node): void => {
      if (n.nodeType === 3) {
        const t = n.textContent ?? "";
        // the vowels, the stretching and the marks of a search (marks.ts) are not letters
        for (const m of t.matchAll(/[^\p{M}\u0640\uE000-\uF8FF]/gu)) {
          if (/\s/.test(m[0]) && /\s$/.test(text)) continue;
          text += /\s/.test(m[0]) ? " " : m[0];
          for (let k = 0; k < m[0].length; k++) letters.push({ node: n as Text, at: m.index });
        }
      } else if (n.nodeType === 1) {
        const tag = (n as Element).tagName;
        if (tag === BREAK || tag === "شعر") end();
        else if (!SKIPPED.has(tag) && !isHidden(tag)) {
          const from = text.length;
          n.childNodes.forEach(read);
          if (tag === "قرآن" && text.length > from) {
            // the stops inside a verse are not places to break at
            text = text.slice(0, from) + text.slice(from).replace(/[.!،؛]/g, "-") + VERSE;
            letters.push(letters[letters.length - 1]!);
          }
        }
      }
    };
    Array.from(matn.childNodes).forEach(read);
    end();
  }
}
