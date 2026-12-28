import { describe, expect, it } from "vitest";
import { absence } from "./absent";

describe("absence", () => {
  const all = { books: 33, book: null, scope: null, narrowed: false };
  it("names all the books only when nothing narrowed the search", () => {
    expect(absence(all)).toBe("لم يرد بهذا اللفظ في كتب الحديث الـ33");
    expect(absence(all, "زخرفون")).toBe("لم يرد «زخرفون» في كتب الحديث الـ33");
    expect(absence({ ...all, books: 1, book: "صحيح مسلم" })).toBe("لم يرد بهذا اللفظ في «صحيح مسلم»");
    expect(absence({ ...all, books: 6, scope: { id: 4, name: "عندي", in: "في «عندي»" } })).toBe("لم يرد بهذا اللفظ في كتب مجال «عندي» (6)");
    expect(absence({ ...all, books: 2, scope: { id: "sahihs", name: "الصحيحان", in: "في الصحيحين" } })).toBe("لم يرد بهذا اللفظ في الصحيحين");
    expect(absence({ ...all, narrowed: true })).toBe("لم يرد بهذا اللفظ ضمن الشروط المختارة");
  });
});
