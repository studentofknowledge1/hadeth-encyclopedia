import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import PillBar from "./PillBar.vue";

const items = [
  { value: "a", label: "أ" },
  { value: "b", label: "ب" },
  { value: "c", label: "ج" },
];

describe("PillBar", () => {
  it("is one tab stop, and the arrows choose the next pill, the left one first", async () => {
    const w = mount(PillBar, { props: { items, modelValue: "a" } });
    expect(w.findAll("[role=tab]").map((b) => b.attributes("tabindex"))).toEqual(["0", "-1", "-1"]);
    await w.find("[role=tablist]").trigger("keydown", { key: "ArrowLeft" });
    expect(w.emitted("update:modelValue")?.[0]).toEqual(["b"]);
    await w.find("[role=tablist]").trigger("keydown", { key: "ArrowRight" });
    expect(w.emitted("update:modelValue")?.[1]).toEqual(["c"]);
    await w.find("[role=tablist]").trigger("keydown", { key: "End" });
    expect(w.emitted("update:modelValue")?.[2]).toEqual(["c"]);
  });
});
