// «متن مجمع»: the text of a hadith with what its other narrations add, each addition with where it is from. The data
// keeps all of it in one markup: the text with each addition in a `<MMHit MMID="0">`, then the narration the text
// begins from (`<MMMainHadith>`) and the sources of each addition (`<MMPortionSources ID="0">`), by book, each a
// hadith with its number, part and page. Of the 16,640 texts 15,019 have additions, up to 775; each addition has its
// sources. The numbers, their order and the sources are the data's: the first addition is 1.
import type { Place } from "./refCard";
import { plainText } from "./markup";

/** The sources in one book. */
export interface SourceBook {
  title: string;
  places: Place[];
}
export interface Addition {
  number: number;
  text: string;
  books: SourceBook[];
}
export interface CompoundText {
  /** The text in its order: words of the narration it begins from, and the additions. */
  parts: (string | Addition)[];
  additions: Addition[];
  /** «الرواية الأصلية»: the narration the text begins from. */
  base: SourceBook[];
  /** What the data says where the narrations are all the same («متن هذا الحديث في جميع الروايات متطابق…»). */
  note: string;
}

const numberOf = (el: Element, name: string): number | null => {
  const v = el.getAttribute(name)?.trim() ?? "";
  return /^\d+$/.test(v) ? Number(v) : null;
};

function booksOf(el: Element | undefined): SourceBook[] {
  return Array.from(el?.getElementsByTagName("MutonBook") ?? [], (b) => {
    const title = b.getAttribute("BookName")?.trim() ?? "";
    return {
      title,
      places: Array.from(b.getElementsByTagName("Document"), (d): Place => ({
        node: numberOf(d, "MainID") ?? 0,
        links: [],
        book: title,
        part: numberOf(d, "PartNum"),
        page: numberOf(d, "PageNum"),
        number: d.getAttribute("HadithNum")?.trim() || null,
      })),
    };
  });
}

export function compoundText(content: string): CompoundText {
  const out: CompoundText = { parts: [], additions: [], base: [], note: "" };
  const doc = content.includes("<") ? new DOMParser().parseFromString(`<r>${content}</r>`, "text/xml") : null;
  if (doc === null || doc.getElementsByTagName("parsererror").length > 0) {
    out.parts.push(plainText(content));
    return out;
  }
  const first = (tag: string): Element | undefined => doc.getElementsByTagName(tag)[0];
  const sources = new Map(Array.from(doc.getElementsByTagName("MMPortionSources"), (s) => [s.getAttribute("ID"), s]));
  for (const c of Array.from((first("Root") ?? doc.documentElement).childNodes)) {
    const tag = c.nodeType === 1 ? (c as Element).tagName : "";
    const text = c.textContent ?? "";
    if (tag === "MMHit") {
      const id = (c as Element).getAttribute("MMID");
      const addition = { number: Number(id) + 1, text: text.trim(), books: booksOf(sources.get(id)) };
      out.parts.push(addition);
      out.additions.push(addition);
    } else if (tag === "CompounMatnSame") out.note = text.trim();
    else if (tag !== "MMMainHadith" && tag !== "MMPortionsFootNote") out.parts.push(text);
  }
  out.base = booksOf(first("MMMainHadith"));
  return out;
}
