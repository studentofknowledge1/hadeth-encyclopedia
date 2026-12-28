import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import BookPicker from "./BookPicker.vue";
import type { Schemas } from "../api";

const books = ["صحيح البخاري", "صحيح مسلم", "سنن أبي داود", "جامع الترمذي", "سنن النسائي"].map(
  (title, i) => ({ book_id: i + 1, title }) as Schemas["BookListing"],
);

const picker = (chosen: number[]) =>
  mount(BookPicker, {
    props: { options: books, placeholder: "اختر الكتب", modelValue: chosen, "onUpdate:modelValue": () => undefined },
  });

describe("BookPicker", () => {
  it("shows the placeholder, the titles chosen, or past three how many", () => {
    expect(picker([]).find(".picker-button").text()).toBe("اختر الكتب");
    expect(picker([1, 2]).find(".picker-button").text()).toBe("صحيح البخاري، صحيح مسلم");
    expect(picker([1, 2, 3, 4]).find(".picker-button").text()).toBe("الكتب المختارة: 4");
  });

  it("lists the books as checkboxes, narrowed by the filter, and a check adds the book to the choice", async () => {
    const w = picker([2]);
    expect(w.findAll("li")).toHaveLength(5);
    await w.find(".picker-pop input:not([type])").setValue("سنن");
    expect(w.findAll("li").map((li) => li.text())).toEqual(["سنن أبي داود", "سنن النسائي"]);
    await w.find("li input[type=checkbox]").setValue(true);
    expect(w.emitted("update:modelValue")?.[0]).toEqual([[2, 3]]);
    await w.find(".picker-pop input:not([type])").setValue("لا كتاب بهذا");
    expect(w.text()).toContain("لا نتائج");
  });
});
