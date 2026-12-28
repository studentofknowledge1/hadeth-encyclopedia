import { describe, expect, it } from "vitest";
import { pieces, plainText } from "./markup";

describe("pieces", () => {
  it("returns nothing for an empty text and the text for a plain one", () => {
    expect(pieces(null)).toEqual([]);
    expect(pieces("")).toEqual([]);
    expect(pieces("نص")).toEqual([{ text: "نص" }]);
  });
  it("marks the elements that carry a link, with their tag", () => {
    const p = pieces('<مسألة>قال <راوي اسم="x" ربط="51">أَبُو</راوي> ثم</مسألة>');
    expect(p).toEqual([{ text: "قال " }, { text: "أَبُو", tag: "راوي", link: 51 }, { text: " ثم" }]);
  });
  it("does not take a padded or listed link for a single one", () => {
    expect(pieces('<مصطلح_صيغ ربط=" 110 ">حدثنا</مصطلح_صيغ>')[0]).toMatchObject({ link: 110 });
    expect(pieces('<مصطلح_متون ربط="51 54">ن</مصطلح_متون>')).toEqual([{ text: "ن" }]);
  });
  it("shows the text of a damaged text without its tags", () => {
    expect(pieces("<راوي>س")).toEqual([{ text: "س" }]);
    expect(plainText("&quot;س&quot; &amp; <b>ص</b>")).toBe('"س" & ص');
    expect(plainText("&apos;ع&apos; &#1593; &#x639; &amp;lt; &nbsp;")).toBe("'ع' ع ع &lt; &nbsp;");
  });
});

// Muslim 1907 (print number): after the text, the chain rebuilt whole for the tree, its names in attributes and only
// the punctuation between them as text
const hidden =
  '<حديث>حدثنا <راوي ربط="2478">سُفْيَانُ </راوي>. </حديث><متن_مخفي ربط="1" نص="إِنَّمَا الْأَعْمَالُ"/>' +
  '<سند_مخفي><راوي ربط="5348" نص="اللَّيْثُ ."/>( <تكشيف نص="ح" نوع="تحويل_سند"/>) <نص_مخفي نص="كُلُّهُمْ"/>، </سند_مخفي>';

describe("the hidden elements (…_مخفي)", () => {
  it("are not shown, nor any text inside them", () => {
    expect(pieces(hidden)).toEqual([{ text: "حدثنا " }, { text: "سُفْيَانُ ", tag: "راوي", link: 2478 }, { text: ". " }]);
    expect(plainText(hidden)).toBe("حدثنا سُفْيَانُ . ");
  });
});
