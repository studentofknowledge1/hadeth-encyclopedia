import { mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { byId, choose, optionsOf } from "../test-helpers";
import OptionPicker from "./OptionPicker.vue";

const BOOKS = ["صحيح البخاري", "صحيح مسلم", "سنن أبي داود", "سنن الترمذي", "سنن النسائي", "سنن ابن ماجه", "موطأ مالك", "مسند أحمد", "سنن الدارمي"];
const options = BOOKS.map((label, i) => ({ value: i + 1, label }));

describe("OptionPicker", () => {
  const hide = vi.fn();
  beforeEach(() => {
    hide.mockReset();
    HTMLElement.prototype.hidePopover = hide;
  });
  const show = (few = false) =>
    mount(OptionPicker<number | null>, { props: { modelValue: null, options: few ? options.slice(0, 3) : options, label: "الكتاب", placeholder: "اختر الكتاب", ids: "book" }, attachTo: document.body });

  it("says what is chosen, or what to choose, and picks by a click", async () => {
    const w = show();
    expect(w.get(byId("book")).text()).toBe("اختر الكتاب");
    await choose(w, "book", "سنن أبي داود");
    expect(w.emitted("update:modelValue")).toEqual([[3]]);
    expect(hide).toHaveBeenCalled();
    await w.setProps({ modelValue: 3 });
    expect(w.get(byId("book")).text()).toBe("سنن أبي داود");
    expect(w.get('[aria-selected="true"]').text()).toBe("سنن أبي داود");
  });

  it("filters a long list without the hamza, and picks the first by Enter, a form around it not sent", async () => {
    const w = show();
    const find = w.get(byId("book-find"));
    await find.setValue("ابي داود");
    expect(optionsOf(w, "book")).toEqual(["سنن أبي داود"]);
    const enter = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, cancelable: true });
    find.element.dispatchEvent(enter);
    expect(enter.defaultPrevented).toBe(true);
    expect(w.emitted("update:modelValue")).toEqual([[3]]);
    await find.setValue("ككك");
    expect(w.find(byId("book-none")).exists()).toBe(true);
  });

  it("walks the options by the arrows, round its ends; Escape closes the list alone and picks nothing", async () => {
    const w = show(true);
    expect(w.find(byId("book-find")).exists()).toBe(false);
    const list = w.get(byId("book-list"));
    await list.trigger("keydown", { key: "ArrowUp" });
    expect(w.get("li.on").text()).toBe("سنن أبي داود");
    await list.trigger("keydown", { key: "ArrowDown" });
    await list.trigger("keydown", { key: "ArrowDown" });
    expect(w.get("li.on").text()).toBe("صحيح مسلم");
    const heard = vi.fn();
    document.body.addEventListener("keydown", heard);
    await list.trigger("keydown", { key: "Escape" });
    document.body.removeEventListener("keydown", heard);
    expect(heard).not.toHaveBeenCalled();
    expect(hide).toHaveBeenCalled();
    expect(w.emitted("update:modelValue")).toBeUndefined();
  });
});
