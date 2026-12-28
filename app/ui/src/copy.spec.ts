import { describe, expect, it } from "vitest";
import { citation, citedMatn, citedText, matnOf, rulingsOf, takhreejText, withRulings } from "./copy";
import { prefs } from "./prefs";
import type { Soundness } from "./soundness";
import type { Narration } from "./takhreej";

describe("citedText", () => {
  it("gives the text without its markup, then the parts of its reference that are known", () => {
    const content = "<سند>حدثنا</سند> <متن>إنما الأعمال</متن>";
    expect(citedText({ content, book: "صحيح البخاري", number: " 1 ", part: 1, page: 6 })).toBe("حدثنا إنما الأعمال\n\n(صحيح البخاري، حديث 1، جزء 1 صفحة 6)");
    expect(citedText({ content, book: "كتاب", number: null, part: null, page: 12 })).toBe("حدثنا إنما الأعمال\n\n(كتاب، صفحة 12)");
    expect(citedText({ content, book: null })).toBe("حدثنا إنما الأعمال");
  });

  it("leaves out the numbers the reader hides, the dash after them and the markup, and keeps the book's lines", () => {
    const num = '<رقم_حديث نوع="طبعة_ثانية">5960 </رقم_حديث><رقم_حديث نوع="مطبوع">6186 </رقم_حديث>';
    const text = (content: string) => citedText({ content, book: null });
    expect(text(`<مسألة><رقم_الفقرة ربط="1"/>${num}- <حديث>حدثنا - هو</حديث>. <نه/></مسألة>`)).toBe("حدثنا - هو.");
    expect(text(`<مسألة>باب كذا <نه/>${num}- <حديث>حدثنا</حديث></مسألة>`)).toBe("باب كذا\nحدثنا");
    expect(text(`262 - ( ${num}) - حدثنا`)).toBe("262 - حدثنا");
    expect(text('<رقم_حديث_للعرض نوع="مطبوع"><رقم_حديث نوع="مطبوع">126 </رقم_حديث>/ 1 </رقم_حديث_للعرض>- أخبرنا')).toBe("أخبرنا");
    expect(text("- كذا 12 - كذا")).toBe("- كذا 12 - كذا");
  });

  it("gives the matn alone with the same reference", () => {
    const content = '<سند>حدثنا</سند> <متن نوع="مرفوع">إنما <طرف>الأعمال </طرف>&quot; بالنيات </متن>&quot; . <نه/>';
    expect(citedMatn({ content, book: "صحيح البخاري", number: "1", part: 1, page: 6 })).toBe('إنما الأعمال " بالنيات"\n\n(صحيح البخاري، حديث 1، جزء 1 صفحة 6)');
    expect(citedMatn({ content: "<سند>حدثنا</سند> بمثله", book: "كتاب" })).toBeNull();
  });

  it("takes a matn inside another once, and tells the words left out between two", () => {
    expect(matnOf('قال <متن نوع="مرفوع">أ <متن نوع="موقوف">ب </متن>ج </متن>د')).toBe("أ ب ج");
    expect(matnOf("<متن>أ </متن>، قال : <متن>ب </متن>، <متن>ج </متن>")).toBe("أ … ب، ج");
    // the matn rebuilt after «بمثله» is not in the book
    expect(matnOf('حدثنا بمثله <متن_مخفي نص="كذا" نوع="مرفوع"/>')).toBeNull();
    expect(matnOf(null)).toBeNull();
  });
});

describe("rulingsOf", () => {
  const source = { node_id: 9, book_id: 4, book_title: "جامع الترمذي", part: 1, page: 121, hadith_number: "81 ", link_ids: [] };
  const good = { scholar_name: "الترمذي", scholar_id: 1, text: "هذا حديث حسن صحيح", source, route: null };
  const bad = { ...good, scholar_name: "ابن حجر", text: "إسناده ضعيف", source: { ...source, book_title: "التلخيص الحبير", part: 2, page: 39, hadith_number: null } };
  const said = (s: Partial<Soundness>): Soundness =>
    ({ id: 9, in_sahih: false, origins: [], rulings: [good], others: 0, others_by: null, others_all_object: false, objection: null, more: [], ...s });

  it("quotes each scholar with his source under the reference, both where they differ", () => {
    expect(withRulings("متن\n\n(مرجع)", said({ rulings: [good, bad] }))).toBe(
      "متن\n\n(مرجع)\nالترمذي: «هذا حديث حسن صحيح» (جامع الترمذي، حديث 81، جزء 1 صفحة 121)\nابن حجر: «إسناده ضعيف» (التلخيص الحبير، جزء 2 صفحة 39)",
    );
  });

  it("gives none on another text, none without its source, and never the favourable side alone", () => {
    expect(rulingsOf(null)).toEqual([]);
    expect(rulingsOf(said({ rulings: [{ ...good, route: source }] }))).toEqual([]);
    expect(rulingsOf(said({ rulings: [good, { ...bad, source: { ...source, page: null } }] }))).toEqual([]);
    expect(rulingsOf(said({ objection: source, others: 2 }))).toEqual([]);
    expect(withRulings("متن", said({ rulings: [], others: 3 }))).toBe("متن");
  });
});

describe("takhreejText", () => {
  const bukhari: Narration = {
    id: 5, book_id: 1, title: "صحيح البخاري", author: "البخاري", author_death_year: 256, cited_as: "صحيحه", number: "1 ", part: 1, page: 6, groups: [1], same_words: true,
  };
  const muslim: Narration = { ...bukhari, id: 9, book_id: 2, title: "صحيح مسلم", author: "مسلم", number: "1907", part: 6, page: 48 };

  it("cites a narration by its author, his book, the part and page and the number, each when it is known", () => {
    expect(citation(bukhari)).toBe("البخاري في «صحيحه» (1/6) برقم (1)");
    expect(citation({ ...bukhari, number: null })).toBe("البخاري في «صحيحه» (1/6)");
    expect(citation({ ...bukhari, part: null })).toBe("البخاري في «صحيحه» (6) برقم (1)");
    expect(citation({ ...bukhari, part: null, page: null })).toBe("البخاري في «صحيحه» برقم (1)");
    expect(citation({ ...bukhari, author: null, cited_as: null })).toBe("«صحيح البخاري» (1/6) برقم (1)");
  });

  it("says of which hadith it is, then a narration a line, the hadith itself among them", () => {
    expect(takhreejText([bukhari, muslim], 5, " إنما الأعمال  بالنيات ")).toBe(
      "تخريج حديث «إنما الأعمال بالنيات» (صحيح البخاري، حديث 1)، في موضعين:\n\nالبخاري في «صحيحه» (1/6) برقم (1)\nمسلم في «صحيحه» (6/48) برقم (1907)",
    );
    expect(takhreejText([{ ...bukhari, number: null }], 5, null)).toBe("تخريج حديث (صحيح البخاري)، في موضع واحد:\n\nالبخاري في «صحيحه» (1/6)");
  });

  it("sets those worded otherwise after the others, under a heading", () => {
    const [same, other] = [{ ...bukhari, same_words: true }, { ...bukhari, id: 7, number: "54", same_words: false }];
    expect(takhreejText([other, same, { ...muslim, same_words: true }], 5, "إنما الأعمال")).toBe(
      "تخريج حديث «إنما الأعمال» (صحيح البخاري، حديث 1)، في 3 مواضع:\n\nالبخاري في «صحيحه» (1/6) برقم (1)\nمسلم في «صحيحه» (6/48) برقم (1907)\n\nومنها موضع واحد بلفظ مختلف قليلًا أو كثيرًا، أو لم يُذكر:\n\nالبخاري في «صحيحه» (1/6) برقم (54)",
    );
  });

  it("is in the reader's digits", () => {
    prefs.digits = "arabic";
    try {
      expect(citation(muslim)).toBe("مسلم في «صحيحه» (٦/٤٨) برقم (١٩٠٧)");
    } finally {
      prefs.digits = "latin";
    }
  });
});
