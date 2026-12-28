import { describe, expect, it } from "vitest";
import { GRADE_LABEL, gradeLabel, verdictText } from "./grade";

describe("GRADE_LABEL", () => {
  it("says what the colour means for his hadith (the legend)", () => {
    expect(GRADE_LABEL.saduq).toBe("صدوق، حسن الحديث");
    expect(GRADE_LABEL.lesser).toBe("يعتبر به، حسن بمتابعة");
    expect(GRADE_LABEL.rejected).toBe("متروك أو متهم بالكذب أو كذاب");
  });
});

describe("verdictText", () => {
  it("names the grade, its Taqrib rank and whose words it was read from", () => {
    expect(verdictText({ grade: "thiqa", rank: 2, by: "ibn_hajar", from: null })).toBe("ثقة، المرتبة الثانية في التقريب");
    expect(verdictText({ grade: "saduq", rank: 4, by: "dhahabi", from: null })).toContain("على قول الذهبي");
  });

  it("names the book a compiler outside the Taqrib is graded from", () => {
    expect(verdictText({ grade: "saduq", rank: null, by: "ibn_hajar", from: "lisan" })).toBe("صدوق، حسن الحديث، على قول ابن حجر في لسان الميزان");
    expect(verdictText({ grade: "thiqa", rank: null, by: "dhahabi", from: "siyar" })).toBe("ثقة، على قول الذهبي في سير أعلام النبلاء");
  });

  it("tells a narrator the Taqrib does not name from one it names without a rank", () => {
    expect(verdictText({ grade: "none", rank: null, by: null, from: null })).toBe("لم يذكره ابن حجر في التقريب");
    expect(verdictText(undefined)).toBe("لم يذكره ابن حجر في التقريب");
    expect(verdictText({ grade: "none", rank: null, by: "ibn_hajar", from: null })).toBe("ذكره ابن حجر في التقريب بلا مرتبة");
    expect(gradeLabel({ grade: "none", rank: null, by: "ibn_hajar", from: null })).toBe("ذكره ابن حجر في التقريب بلا مرتبة");
    expect(gradeLabel({ grade: "weak", rank: 8, by: "ibn_hajar", from: null })).toBe(GRADE_LABEL.weak);
  });
});
