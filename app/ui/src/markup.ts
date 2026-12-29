// The inline markup of the texts (`<راوي ربط="51">…</راوي>`, `<حديث …>`, …) as plain pieces for display. Text between
// tags is kept as is; the elements that carry a link (a narrator, a term) are marked so the viewer can make them
// clickable. Anything that is not well-formed is shown as its text with the tags removed.

export interface Piece {
  text: string;
  /** The tag name of the innermost element that carries a `ربط` link, if any. */
  tag?: string;
  link?: number;
}

/**
 * The elements the data keeps out of sight (`<سند_مخفي>`, `<متن_مخفي/>`, `<نص_مخفي/>`): the chain and text rebuilt whole
 * after a hadith that gives them in short («بإسناد مالك»), their words in attributes and only the punctuation between
 * them as text (Muslim 1907 ended in a row of dots and brackets).
 */
export function isHidden(tag: string): boolean {
  return tag.endsWith("_مخفي");
}

function walk(node: Node, inherited: { tag?: string; link?: number }, out: Piece[]): void {
  for (const child of Array.from(node.childNodes)) {
    if (child.nodeType === 3) {
      const text = child.textContent ?? "";
      if (text !== "") out.push({ text, ...inherited });
    } else if (child.nodeType === 1) {
      const el = child as Element;
      if (isHidden(el.tagName)) continue;
      const raw = el.getAttribute("ربط");
      const link = raw !== null && /^\s*\d+\s*$/.test(raw) ? Number(raw) : undefined;
      walk(el, link === undefined ? inherited : { tag: el.tagName, link }, out);
    }
  }
}

const ENTITIES: Record<string, string> = { quot: '"', apos: "'", amp: "&", lt: "<", gt: ">" };

/** The numbers a hadith has in its editions (`<رقم_حديث>`, one after another), which the reader hides, with the dash
 *  after them when they begin the text («5960 6186 - حدثنا»); in brackets of their own in some books («262 - ( 1235 1236 )
 *  - حدثنا»). */
const NUMBER = /<(رقم_حديث(?:_للعرض)?)(?:\s[^>]*)?>[\s\S]*?<\/\1>/g;
const HERE = "\uE000";

function withoutNumbers(content: string): string {
  if (!content.includes("<رقم_حديث")) return content;
  return content
    // the outer of two nested first
    .replace(/<رقم_حديث_للعرض(?:\s[^>]*)?>[\s\S]*?<\/رقم_حديث_للعرض>/g, HERE)
    .replace(NUMBER, HERE)
    .replace(/\(\s*\uE000[\uE000\s]*\)\s*-\s*/g, "")
    // what begins a text, or a line of it, but for its tags
    .replace(/(^|\n)((?:\s|<[^>]*>)*)\uE000(?:\s|\uE000|<[^>]*>)*-\s*/g, (all: string, start: string) => start + (all.match(/<[^>]*>/g) ?? []).join(""))
    .replace(/\uE000/g, "");
}

/** The text of a markup without its tags and its hidden numbers, its entities decoded in one pass (`&amp;lt;` is `&lt;`,
 *  not `<`). */
export function plainText(content: string): string {
  return withoutNumbers(content)
    .replace(/<([^\s/>]+_مخفي)(?:\s[^>]*)?>[\s\S]*?<\/\1>/g, "")
    .replace(/<[^>]*>/g, "").replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (whole, name: string) => {
    if (name.startsWith("#")) {
      const code = name[1] === "x" || name[1] === "X" ? parseInt(name.slice(2), 16) : parseInt(name.slice(1), 10);
      return code > 0 && code <= 0x10ffff ? String.fromCodePoint(code) : whole;
    }
    return ENTITIES[name.toLowerCase()] ?? whole;
  });
}

/** The same as the book has it, its lines as the book breaks them (`<نه/>`). */
export function plainLines(content: string): string {
  return plainText(content.replace(/<نه(?:\s[^>]*)?\/?>/g, "\n"))
    .replace(/[^\S\n]*\n\s*/g, "\n")
    .trim();
}

/** The numbers of an element's `ربط`: one, or a list (`ربط=" 71 72 73 "`). */
export const linksOf = (el: Element): number[] => (el.getAttribute("ربط") ?? "").split(/[^0-9]+/).filter(Boolean).map(Number);

/** The markup inside each element `tag` that carries `link`, as the text has them; one inside another is part of it. */
export function inside(content: string, tag: string, link: number): string[] {
  const doc = new DOMParser().parseFromString(`<r>${content}</r>`, "text/xml");
  if (doc.getElementsByTagName("parsererror").length > 0) return [];
  const found = Array.from(doc.getElementsByTagName(tag)).filter((el) => linksOf(el).includes(link));
  const write = new XMLSerializer();
  return found
    .filter((el) => !found.some((other) => other !== el && other.contains(el)))
    .map((el) => Array.from(el.childNodes, (n) => write.serializeToString(n)).join(""));
}

export function pieces(content: string | null): Piece[] {
  if (content === null || content === "") return [];
  if (!content.includes("<")) return [{ text: plainText(content) }];
  const doc = new DOMParser().parseFromString(`<r>${content}</r>`, "text/xml");
  if (doc.getElementsByTagName("parsererror").length > 0) return [{ text: plainText(content) }];
  const out: Piece[] = [];
  walk(doc.documentElement, {}, out);
  return out;
}
