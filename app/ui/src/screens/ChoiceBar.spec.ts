import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import ChoiceBar from "./ChoiceBar.vue";

const options = [
  { value: "light", label: "فاتح" },
  { value: "dark", label: "داكن" },
  { value: "Noto Naskh", label: "نسخ", font: "Noto Naskh" },
];

describe("ChoiceBar", () => {
  it("marks the chosen one, and a click chooses another", async () => {
    const w = mount(ChoiceBar, { props: { options, modelValue: "light", ids: "theme" } });
    expect(w.findAll("[role=radio]").map((b) => b.attributes("aria-checked"))).toEqual(["true", "false", "false"]);
    await w.find('[data-robotframework-id="theme-dark"]').trigger("click");
    expect(w.emitted("update:modelValue")?.[0]).toEqual(["dark"]);
  });

  it("names each choice by its value, a space made a dash, and draws a font in its own face", () => {
    const w = mount(ChoiceBar, { props: { options, modelValue: "light", ids: "font" } });
    const naskh = w.find('[data-robotframework-id="font-Noto-Naskh"]');
    expect(naskh.exists()).toBe(true);
    expect(naskh.attributes("style")).toContain("Noto Naskh");
  });

  it("is one tab stop, and the arrows choose the next, the left one first", async () => {
    const w = mount(ChoiceBar, { props: { options, modelValue: "light" } });
    expect(w.findAll("[role=radio]").map((b) => b.attributes("tabindex"))).toEqual(["0", "-1", "-1"]);
    await w.find("[role=radiogroup]").trigger("keydown", { key: "ArrowLeft" });
    expect(w.emitted("update:modelValue")?.[0]).toEqual(["dark"]);
    await w.find("[role=radiogroup]").trigger("keydown", { key: "ArrowRight" });
    expect(w.emitted("update:modelValue")?.[1]).toEqual(["Noto Naskh"]);
    await w.find("[role=radiogroup]").trigger("keydown", { key: "Home" });
    expect(w.emitted("update:modelValue")?.[2]).toEqual(["light"]);
  });
});
