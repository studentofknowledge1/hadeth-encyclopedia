import { describe, expect, it } from "vitest";
import { breaks, hasWords, isTail, lastWords, lemmas, paragraphs, unindented } from "./prose";

const said = (text: string, opens = true): string[] => lemmas(text, opens).filter((p) => p.said).map((p) => p.text);
const root = (xml: string): Element => new DOMParser().parseFromString(`<r>${xml}</r>`, "text/xml").documentElement;

describe("the words a commentary explains", () => {
  it("are told at the start of a paragraph, with «قوله» or in brackets or quotes alone", () => {
    expect(said("قَوْلُهُ : ( بَابُ تَسْمِيَةِ الْوَلِيدِ ) وَرَدَ")).toEqual(["قَوْلُهُ : ( بَابُ تَسْمِيَةِ الْوَلِيدِ )"]);
    expect(said("وقوله في الرواية الثالثة : \" مع صاحبي \" أراد")).toEqual(["قوله في الرواية الثالثة : \" مع صاحبي \""]);
    expect(said("( نهى عن الغلوطات ) بفتح الغين")).toEqual(["( نهى عن الغلوطات )"]);
    expect(said("762 - ( اكلفوا من العمل ) بفتح اللام")).toEqual(["( اكلفوا من العمل )"]);
    expect(said("قوله : وددت أني قد رأيت إخواننا")).toEqual(["قوله"]);
  });

  it("are told inside a paragraph only after a stop and with the words themselves", () => {
    expect(said("أي مناد . قوله : « رمى » أي . وقوله ( حتى ) غاية", false)).toEqual(["قوله : « رمى »", "قوله ( حتى )"]);
    expect(said("ويدل عليه قوله : ( لا يحل ) الحديث . قوله هذا صحيح ( عندي )", false)).toEqual([]);
    expect(said("( ذكر رجاله ) وهم", false)).toEqual([]);
  });

  it("are no number between brackets, and no other word that begins alike", () => {
    expect(said("( 26 ) بَاب ذَمِّ ذِي الْوَجْهَيْنِ")).toEqual([]);
    expect(said("\" 4429 \" اعلم أن العطاس نعمة")).toEqual([]);
    expect(said("قولهم : ( لا بأس ) جائز")).toEqual([]);
    expect(said("لأن قوله : ( لا يحل ) نهي")).toEqual([]);
  });

  it("leave every character where it was, a mark of a searched word with its word", () => {
    const text = "\uE100قوله\uE001 : ( لا يحل ) نهي . قوله : ( لامرأة ) عام ، والله أعلم";
    expect(lemmas(text, true).map((p) => p.text).join("")).toBe(text);
    expect(lemmas(text, true)[0]).toEqual({ text: "\uE100قوله\uE001 : ( لا يحل )", said: true });
  });
});

describe("the source's breaks", () => {
  it("are not put before what only ends a sentence, nor for what draws no words", () => {
    expect([" . ", " \" .", "", " ، "].map(isTail)).toEqual([true, false, true, true]);
    expect(isTail(" ثم قال")).toBe(false);
    expect(hasWords(root("<هامش ID=\"1\"/><رقم_حديث>12</رقم_حديث><نه/> ."))).toBe(false);
    expect(hasWords(root("<شرح><متن>لا يحل</متن></شرح>"))).toBe(true);
  });

  it("know the last words of a text, the notes after it not among them", () => {
    expect(lastWords(root("أول<نه/><متن>آخر</متن> . <نه/><Margin><FootNote ID=\"1\">حاشية</FootNote></Margin>"))?.textContent).toBe("آخر");
    expect(lastWords(root("<نه/>"))).toBeNull();
  });

  it("are not the line breaks of an indented markup", () => {
    expect(unindented("قال\n        مالك")).toBe("قال مالك");
    expect(unindented("قال\nمالك")).toBe("قال\nمالك");
  });
});

describe("a hadith too long to be read as one block", () => {
  const words = (n: number): string => "كلمة ".repeat(Math.ceil(n / 5)).trim();
  const parts = (text: string): string[] => [0, ...breaks(text)].map((a, i, all) => text.slice(a, all[i + 1] ?? text.length));

  it("is divided only when it is long, and loses nothing", () => {
    expect(breaks(`${words(250)} . ${words(250)}`)).toEqual([]);
    const long = `${words(400)} . ${words(400)} ، ثم ${words(400)}`;
    expect(parts(long).length).toBe(3);
    expect(parts(long).join("")).toBe(long);
  });

  it("gives each turn of a dialogue its line, the answer with its question", () => {
    const text = `${words(600)} . قال: فهل يغدر؟ قلت: لا. قال: فهل قاتلتموه؟ قلت: نعم. قال: ${words(100)}`;
    expect(parts(text).slice(-3, -1)).toEqual(["قال: فهل يغدر؟ قلت: لا. ", "قال: فهل قاتلتموه؟ قلت: نعم. "]);
  });

  it("begins at a stop before a comma, and at a comma only before a speech or the next event", () => {
    expect(parts(`${words(300)} . ${words(100)} ، فقال فلان : ${words(300)}`)[1]).toMatch(/^كلمة/);
    expect(parts(`${words(400)} ، ثم ${words(100)} ، فقال فلان : ${words(400)}`)[1]).toMatch(/^فقال فلان/);
    expect(breaks(`${words(400)} ، ${words(400)} ؟ ${words(400)}`)).toEqual([]);
  });

  it("does not part «فلما …» from its answer, nor cut what is between brackets", () => {
    expect(breaks(`${words(400)} ، فلما رأى نفرتهم ، وأيس منهم ، قال : ${words(400)}`).length).toBe(1);
    expect(parts(`${words(400)} ، فلما رأى نفرتهم ، وأيس منهم ، قال : ${words(400)}`)[1]).toMatch(/^فلما رأى/);
    expect(breaks(`${words(400)} ( ${words(50)} . ${words(50)} ) ${words(400)}`)).toEqual([]);
  });

  it("closes a quotation before the break", () => {
    expect(parts(`${words(300)} : " ${words(100)} . " ${words(400)}`)[0]).toMatch(/\. " $/);
    expect(parts(`${words(300)} . " ${words(400)} "`)[1]).toMatch(/^" كلمة/);
  });

  const drawn = (xml: string): string => {
    const r = root(xml);
    paragraphs(r.ownerDocument);
    return new XMLSerializer().serializeToString(r).replace(/ xmlns="[^"]*"/g, "");
  };

  it("breaks before a link or a marked word, never inside; the vowels and marks are no letters", () => {
    const w = "كَلِمَةٌ ".repeat(80);
    expect(drawn(`<متن>${w}. <راوي ربط="1">فلان </راوي>${w}</متن>`)).toContain('. <نه/><راوي ربط="1">فلان');
    expect(drawn(`<متن>${w}. \uE100فلان\uE001 ${w}</متن>`)).toContain(". <نه/>\uE100فلان");
    expect(drawn(`<متن>${"كَلِمَةٌ ".repeat(45)}. ${"كَلِمَةٌ ".repeat(45)}</متن>`)).not.toContain("<نه/>");
  });

  it("leaves a verse whole, begins after it, and keeps to the matn of a hadith", () => {
    const w = words(400);
    expect(drawn(`<متن>${w} <قرآن>${w} . ${w}</قرآن>قال فلان : ${w}</متن>`)).toMatch(/<\/قرآن><نه\/>قال فلان/);
    expect(drawn(`<متن>${w} <قرآن>${w} . ${w}</قرآن>${w}</متن>`)).not.toContain("<نه/>");
    expect(drawn(`<شرح><متن>${w} . ${w}</متن></شرح>`)).not.toContain("<نه/>");
    expect(drawn(`${w} . ${w}`)).not.toContain("<نه/>");
  });
});
