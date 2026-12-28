import { describe, expect, it } from "vitest";
import { compare, LONG, noteText, partOf, runsOf, wordsOf } from "./matnDiff";

const drawn = (a: string, b: string): string[][] => {
  const [wa, wb] = [wordsOf(a), wordsOf(b)];
  const c = compare(wa, wb);
  return [runsOf(wa, c.a), runsOf(wb, c.b)].map((x) => x.map((r) => (r.differs ? `[${r.text}]` : r.text)));
};

describe("matnDiff", () => {
  it("marks the words the other matn has not, in runs, the harakat and the forms of the letters set aside", () => {
    // البخاري 1 and مسلم 1907
    expect(drawn("إِنَّمَا الْأَعْمَالُ بِالنِّيَّاتِ ، وَإِنَّمَا لِكُلِّ امْرِئٍ مَا نَوَى", "إنما الأعمال بالنية ، وإنما لامرئ ما نوي")).toEqual([
      ["إِنَّمَا الْأَعْمَالُ ", "[بِالنِّيَّاتِ]", " ، وَإِنَّمَا ", "[لِكُلِّ امْرِئٍ]", " مَا نَوَى"],
      ["إنما الأعمال ", "[بالنية]", " ، وإنما ", "[لامرئ]", " ما نوي"],
    ]);
  });

  it("follows the order of the words: one moved is not the same", () => {
    expect(drawn("الصلاة والزكاة والصوم", "والصوم الصلاة والزكاة")).toEqual([["الصلاة والزكاة ", "[والصوم]"], ["[والصوم]", " الصلاة والزكاة"]]);
  });

  it("loses no word, whatever is marked", () => {
    const [a, b] = ["قال : « كلوا » ، وهم محرمون .", "فقال : كلوا ما بقي"];
    const [wa, wb] = [wordsOf(a), wordsOf(b)];
    const c = compare(wa, wb);
    expect(runsOf(wa, c.a).map((r) => r.text).join("")).toBe(a);
    expect(runsOf(wb, c.b).map((r) => r.text).join("")).toBe(b);
    expect(runsOf(wb, null)).toEqual([{ text: b, differs: false }]);
  });

  it("says how much of two matns is the same", () => {
    const share = (a: string, b: string): number => compare(wordsOf(a), wordsOf(b)).share;
    expect(share("إنما الأعمال بالنيات", "إنما الأعمال بالنيات")).toBe(1);
    expect(share("إنما الأعمال", "إنما البيع")).toBe(0.5);
    expect(share("بنحوه", "إنما")).toBe(0);
    expect(share("", "إنما")).toBe(0);
  });

  it("cuts a long matn to where the two meet, «…» where it is cut", () => {
    const filler = Array.from({ length: LONG + 50 }, (_, i) => `ك${i}`);
    const long = wordsOf([...filler, "صل ركعتين يا سليك", ...filler.slice(0, 5)].join(" "));
    const c = compare(long, wordsOf("صل ركعتين يا سليك"));
    const part = partOf(long, (i) => (c.a[i] ?? -1) >= 0);
    const text = runsOf(long, c.a, part).map((r) => r.text).join("");
    expect(text).toContain("صل ركعتين يا سليك");
    expect(text.startsWith("… ")).toBe(true);
    expect(text.split(" ").length).toBeLessThan(LONG);
    expect(runsOf(long, c.a).map((r) => r.text).join("").split(" ")).toHaveLength(long.length);
    // with nothing to look for it is cut at its end; a short one is whole
    const start = runsOf(long, null, partOf(long, () => false))[0]?.text;
    expect([start?.startsWith("ك0 "), start?.endsWith(" …")]).toEqual([true, true]);
    expect(partOf(long.slice(0, LONG), () => false)).toEqual({ from: 0, to: LONG });
  });

  it("tidies a comparison's note", () => {
    expect(noteText("بمثله  مختصرا .")).toBe("بمثله مختصرا.");
    expect(noteText(null)).toBe("");
  });
});
