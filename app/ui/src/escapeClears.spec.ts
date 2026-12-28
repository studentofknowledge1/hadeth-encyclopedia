import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it } from "vitest";
import { defineComponent, h, ref, withDirectives, vModelText } from "vue";
import { vEscapeClears } from "./escapeClears";
import { forgetRefCards, refCard } from "./refCard";

const Box = defineComponent({
  setup() {
    const filter = ref("سليمان");
    return () => h("div", [withDirectives(h("input", { "onUpdate:modelValue": (v: string) => (filter.value = v) }), [[vModelText, filter.value], [vEscapeClears]]), h("b", filter.value)]);
  },
});

const escape = (el: Element): KeyboardEvent => {
  const e = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
  el.dispatchEvent(e);
  return e;
};

describe("vEscapeClears", () => {
  afterEach(() => forgetRefCards());

  it("empties a filter box with text on Escape, its model with it", async () => {
    const w = mount(Box);
    const box = w.get("input");
    expect((box.element as HTMLInputElement).value).toBe("سليمان");
    escape(box.element);
    await w.vm.$nextTick();
    expect((box.element as HTMLInputElement).value).toBe("");
    expect(w.get("b").text()).toBe("");
  });

  it("leaves the box while a card is open: that Escape closes the card", async () => {
    const w = mount(Box);
    refCard.place = { node: 1, links: [], book: null, part: null, page: null, number: null };
    const e = escape(w.get("input").element);
    await w.vm.$nextTick();
    expect(w.get("b").text()).toBe("سليمان");
    // the box keeps its text (a search box's own clearing is stopped too)
    expect(e.defaultPrevented).toBe(true);
  });
});
