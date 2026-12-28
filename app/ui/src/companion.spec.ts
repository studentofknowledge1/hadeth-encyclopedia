import { describe, expect, it } from "vitest";
import { tellerOf } from "./companion";
import { matnOf, toldMatn } from "./copy";

const he = (name: string, id = 1) => `<راوي ربط="${id}" نوع="راوي_الحديث">${name} </راوي>`;
const chain = "<سند>حدثنا فلان ، عن نافع ، ";

describe("tellerOf", () => {
  const his = (head: string) => tellerOf(chain + head, "مرفوع");

  it("begins at the Companion, in the words of the text", () => {
    expect(his(`عن ${he("ابن عمر")} رضي الله عنهما قال : قال رسول الله صلى الله عليه وسلم :</سند>`)).toBe("عَنْ ابن عمر رضي الله عنهما قال : قال رسول الله صلى الله عليه وسلم :");
    expect(his(`عن ${he("ابن عمر")}، عن النبي صلى الله عليه وسلم قال :`)).toBe("عَنْ ابن عمر، عن النبي صلى الله عليه وسلم قال :");
  });

  it("joins him by «عن … قال» where the chain heard it from him", () => {
    expect(his(`سمعت ${he("أَبَا هُرَيْرَةَ")} يقول : قال رسول الله صلى الله عليه وسلم :`)).toBe("عَنْ أَبِي هُرَيْرَةَ قَالَ : قال رسول الله صلى الله عليه وسلم :");
    expect(his(`سمع ${he("أَنَسًا")}، يقول :`)).toBe("عَنْ أَنَس، قَالَ :");
    expect(his(`حدثتني ${he("أُمُّ رُومَانَ")} قالت :`)).toBe("عَنْ أُمّ رُومَانَ قالت :");
    expect(his(`قال : قالت ${he("عائشة")} رضي الله عنها :`)).toBe("عَنْ عائشة رضي الله عنها قَالَتْ :");
  });

  it("says nothing where it is not sure", () => {
    const head = `عن ${he("ابن عمر")} قال :`;
    // a saying of his own, or a Follower's, and what is not known to be a hadith
    for (const kind of ["موقوف", "مقطوع", "له_حكم_الرفع", null]) expect(tellerOf(chain + head, kind)).toBeNull();
    // no Companion, or two
    expect(his("عن أبيه قال :")).toBeNull();
    expect(his(`عن ${he("أبي سعيد")} و${he("أنس", 2)} قالا :`)).toBeNull();
    // named only as another's; one name after «أبيه» may be another man's
    expect(his(`عن ${he("أبيه")} قال :`)).toBeNull();
    expect(his(`عن ${he("جدك")} عن النبي صلى الله عليه وسلم قال :`)).toBeNull();
    expect(his(`عن أبيه ${he("العباس")} قال :`)).toBeNull();
    // spoken to, not telling
    expect(his(`عن الأشتر أنه قال ${he("لِعَلِيٍّ")} :`)).toBeNull();
    // someone else's words before the matn
    expect(his(`عن ${he("جابر")} قال عمرو دخل رجل فقال :`)).toBeNull();
    expect(his(`عن ${he("جابر")} قال : <قول نوع="المصنف">زاد فلان </قول>:`)).toBeNull();
  });
});

describe("toldMatn", () => {
  it("is the matn after its teller, the matn itself staying alone for the comparisons", () => {
    const text = `${chain}عن ${he("ابن عمر")} قال : &quot; </سند><متن نوع="مرفوع">نهى عن كذا </متن>&quot; .`;
    expect(toldMatn(text)).toBe('عَنْ ابن عمر قال : " نهى عن كذا"');
    expect(matnOf(text)).toBe("نهى عن كذا");
  });

  it("is the matn alone when two are told in the text", () => {
    expect(toldMatn(`عن ${he("ابن عمر")} قال : <متن نوع="مرفوع">أ </متن>ثم قال فلان <متن نوع="مرفوع">ب </متن>`)).toBe("أ … ب");
  });
});
