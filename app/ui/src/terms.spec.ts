import { describe, expect, it } from "vitest";
import { termRuns, TERMS } from "./terms";

/** The terms linked in a text, each with its entry's name. */
const terms = (text: string): string[] =>
  termRuns(text).flatMap((r) => (r.term === undefined ? [] : [`${r.text}: ${TERMS.find((t) => t.node === r.term)?.name}`]));

describe("the terms in a scholar's words", () => {
  it("links a word to its entry, the words themselves unchanged, once a text", () => {
    for (const text of ["ثقة إلا أنه يرسل ويدلس", "صدوق ، خلط بعد احتراق كتبه ، ورواية ابن المبارك", "", "مرسل والمرسل أصح"])
      expect(termRuns(text).map((r) => r.text).join("")).toBe(text);
    expect(terms("ثقة إلا أنه يرسل ويدلس")).toEqual(["ويدلس: المدلس"]);
    expect(terms("ثقة فقيه جليل ، وكان كثير الإرسال والتدليس")).toEqual(["والتدليس: المدلس"]);
    expect(terms("حَدِيثٌ مُنْكَرٌ مضطرب")).toEqual(["مُنْكَرٌ: المنكر", "مضطرب: المضطرب"]);
    expect(terms("مرسل والمرسل أصح")).toEqual(["مرسل: المرسل"]);
    expect(terms("صدوق ، خلط بعد احتراق كتبه")).toEqual(["خلط: المختلط"]);
    expect(terms("ضعيف واختلط بآخره")).toEqual(["واختلط: المختلط"]);
    expect(terms("إلا فمجهول الحال")).toEqual(["فمجهول الحال: مجهول حال"]);
    expect(terms("هذا حديث حسن غريب")).toEqual(["غريب: الغريب"]);
  });

  it("links nothing where the word is said of a man, or means another thing", () => {
    for (const text of ["متروك منكر الحديث", "ليث مضطرب الحديث", "اختلط عليه الأمر", "خلط فيه الراوي", "قراءة شاذة", "مجهول", "دخل الأندلس", "النهي عن المنكر", "صدوق يهم", "صحيح حسن", "موضوعه الصلاة"])
      expect(terms(text), text).toEqual([]);
  });

  it("has the texts that define each, and shows «مجهول العين» and «مجهول الحال» from Ibn Hajar's alone", () => {
    for (const t of TERMS) expect([...t.defs], t.name).toEqual([...new Set(t.defs)].sort((a, b) => a - b));
    expect(TERMS.filter((t) => t.defs.length === 0)).toEqual([]);
    expect(TERMS.filter((t) => t.node === 37 || t.node === 38).map((t) => t.defs)).toEqual([[746634], [746634]]);
  });
});
