import { describe, expect, it } from "vitest";
import type { Mark } from "./marks";
import { bare, excerpt, markToOpenAt, pastMatn, wordCount } from "./snippet";

/** The marks of some words of a text: every place of each, as the server says them. */
const marksOf = (text: string, ...words: string[]): Mark[] =>
  words
    .flatMap((w, word) => [...text.matchAll(new RegExp(`(?<!\\p{L})${w}(?!\\p{L})`, "gu"))].map((m) => ({ start: m.index, end: m.index + w.length, word })))
    .sort((a, b) => a.start - b.start);

describe("snippet", () => {
  it("compares letters without harakat and with one form of alef", () => {
    expect(bare("إِنَّمَا الْأَعْمَالُ")).toBe("انما الاعمال");
  });

  it("counts the words typed that have letters", () => {
    expect(wordCount(" بر  الوالدين - ")).toBe(2);
    expect(wordCount("ـ َ ؟")).toBe(0);
  });

  it("shows the words around the first word marked, and marks it alone", () => {
    const text = "<حديث>قال <متن>إِنَّمَا الْأَعْمَالُ، بِالنِّيَّاتِ وَإِنَّمَا لِكُلِّ امْرِئٍ مَا نَوَى</متن></حديث>";
    expect(excerpt(text, marksOf(text, "الْأَعْمَالُ"))).toEqual([
      { text: "إِنَّمَا ", hit: false },
      { text: "الْأَعْمَالُ", hit: true },
      { text: "، بِالنِّيَّاتِ وَإِنَّمَا لِكُلِّ امْرِئٍ مَا نَوَى", hit: false },
    ]);
  });

  it("shows the place with the most of the words searched, in a chapter title too; the text of the hadith when it has as many", () => {
    const shown = (text: string, ...words: string[]) => excerpt(text, marksOf(text, ...words), 1, 4).map((p) => p.text).join("");
    const matn = `<متن>صلى الله عليه وسلم ${"كلام ".repeat(9)}</متن>`;
    expect(shown(`باب أحب الأسماء إلى الله ${matn}`, "أحب", "الأسماء", "إلى", "الله")).toBe("باب أحب الأسماء إلى الله …");
    expect(shown(`<متن>من ${"كلام ".repeat(9)} يحب النظافة من الناس</متن>`, "النظافة", "من")).toBe("… يحب النظافة من الناس");
    expect(shown(`باب الله أعلم ${matn}`, "الله")).toBe("صلى الله عليه وسلم كلام …");
    // a longer word tells more than a short one
    expect(shown(`<متن>من ${"كلام ".repeat(9)}</متن> هو النظافة هنا`, "النظافة", "من")).toBe("… هو النظافة هنا");
  });

  it("leaves out the numbers of the editions, which the reader hides, marked or not", () => {
    const text = '<مسألة><رقم_حديث نوع="طبعة_ثانية">5960 </رقم_حديث><رقم_حديث نوع="مطبوع">6186 </رقم_حديث>- حدثنا أبو</مسألة>';
    expect(excerpt(text, marksOf(text, "6186"))).toEqual([{ text: "حدثنا أبو", hit: false }]);
  });

  it("starts at the beginning when nothing matches, and cuts long texts", () => {
    const long = Array.from({ length: 60 }, (_, i) => `كلمة${i}`).join(" ");
    const parts = excerpt(long, []);
    expect(parts.some((p) => p.hit)).toBe(false);
    expect(parts.map((p) => p.text).join("")).toMatch(/^كلمة0 .* كلمة17 …$/);
  });

  it("tells when the words stand after the hadith, in what is said there of another", () => {
    const text = "<سند>حدثنا مالك</سند> <متن>طلعت الشمس <متن>على العلم</متن></متن> وروي اطلبوا العلم ولو بالصين";
    const past = (...words: string[]) => pastMatn(text, marksOf(text, ...words));
    expect(past("اطلبوا", "العلم", "بالصين")).toBe(true);
    // in it, in its chain, or in both alike: it is the hadith's own
    expect(past("طلعت", "الشمس")).toBe(false);
    expect(past("مالك")).toBe(false);
    expect(past("العلم")).toBe(false);
    expect(past()).toBe(false);
    // no matn is told apart: nothing is after it
    expect(pastMatn("باب العلم", marksOf("باب العلم", "العلم"))).toBe(false);
  });

  it("opens where most of the words stand closest together, not at the first of them", () => {
    const text = `<سند>حدثنا أبو بكر</سند> ${"كلام ".repeat(30)} أبو كلام كلام العاتكة كلام لا يدرى ${"كلام ".repeat(30)} أبو العاتكة لا يدرى من هو`;
    expect(markToOpenAt(text, marksOf(text, "أبو", "العاتكة", "لا", "يدرى"))).toBe(5);
    expect(markToOpenAt(text, marksOf(text, "أبو"))).toBe(0);
    expect(markToOpenAt(text, [])).toBe(0);
  });
});
