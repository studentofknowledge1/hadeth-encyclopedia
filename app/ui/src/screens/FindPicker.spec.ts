import { flushPromises, mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import { filterable } from "../arabic";
import { byId } from "../test-helpers";
import FindPicker from "./FindPicker.vue";

interface Item {
  id: number;
  name: string;
  where: string;
}
const items: Item[] = [
  { id: 1, name: "زياد بن سليم", where: "أ" },
  { id: 2, name: "سليمان بن زياد", where: "ب" },
  { id: 3, name: "سليمان بن زياد الحضرمي", where: "ج" },
  { id: 4, name: "أبو هريرة", where: "د" },
];

function picker(load = vi.fn(() => Promise.resolve(filterable(items, (i) => i.name)))) {
  const w = mount(FindPicker<Item>, {
    props: { load, ids: "p", label: "راوٍ", placeholder: "ابحث…", keyOf: (i: Item) => i.id, textOf: (i: Item) => i.name, subOf: (i: Item) => i.where, max: 2 },
    attachTo: document.body,
  });
  return { w, load };
}
const input = (w: ReturnType<typeof picker>["w"]) => w.find(byId("p-find"));
const shown = (w: ReturnType<typeof picker>["w"]) => w.findAll(byId("p-option")).map((o) => o.find(".name").text());

describe("FindPicker", () => {
  it("reads its items once, when first used, and shows nothing before a word is typed", async () => {
    const { w, load } = picker();
    expect(load).not.toHaveBeenCalled();
    await input(w).trigger("focus");
    await input(w).trigger("focus");
    await flushPromises();
    expect(load).toHaveBeenCalledTimes(1);
    expect(w.find(byId("p-options")).exists()).toBe(false);
    w.unmount();
  });

  it("shows what was typed first, as many as it may, with where each is and how many more were found", async () => {
    const { w } = picker();
    await input(w).setValue("سليمان بن زياد");
    await flushPromises();
    expect(shown(w)).toEqual(["سليمان بن زياد", "سليمان بن زياد الحضرمي"]);
    expect(w.find(byId("p-option")).text()).toContain("ب");
    expect(w.find(byId("p-more")).exists()).toBe(false);
    await input(w).setValue("زياد");
    expect(shown(w)).toEqual(["زياد بن سليم", "سليمان بن زياد"]);
    expect(w.find(byId("p-more")).text()).toContain("1");
    expect(input(w).attributes("aria-expanded")).toBe("true");
    w.unmount();
  });

  it("takes the row under the pointer when the pointer moves, not when the list opens under it", async () => {
    const { w } = picker();
    await input(w).setValue("سليمان");
    await flushPromises();
    const second = () => w.findAll(byId("p-option"))[1]!;
    // what the webview tells of after the layout: the pointer entered the row, at the place it was
    await second().trigger("mouseenter");
    await second().trigger("mousemove", { clientX: 40, clientY: 90 });
    await second().trigger("mousemove", { clientX: 40, clientY: 90 });
    expect(second().attributes("aria-selected")).toBe("false");
    await second().trigger("mousemove", { clientX: 41, clientY: 90 });
    expect(second().attributes("aria-selected")).toBe("true");
    await input(w).trigger("keydown", { key: "Enter" });
    expect(w.emitted("pick")?.[0]).toEqual([items[2]]);
    w.unmount();
  });

  it("picks with the keyboard: the first by Enter, the next by the arrows; then is empty for the next", async () => {
    const { w } = picker();
    await input(w).setValue("سليمان");
    await flushPromises();
    await input(w).trigger("keydown", { key: "Enter" });
    expect(w.emitted("pick")?.[0]).toEqual([items[1]]);
    expect((input(w).element as HTMLInputElement).value).toBe("");
    expect(w.find(byId("p-options")).exists()).toBe(false);
    await input(w).setValue("سليمان");
    await input(w).trigger("keydown", { key: "ArrowDown" });
    expect(input(w).attributes("aria-activedescendant")).toBe(w.findAll(byId("p-option"))[1]?.attributes("id"));
    await input(w).trigger("keydown", { key: "Enter" });
    expect(w.emitted("pick")?.[1]).toEqual([items[2]]);
    w.unmount();
  });

  it("closes on Escape, empties on a second Escape, and picks with the pointer", async () => {
    const { w } = picker();
    await input(w).setValue("هريرة");
    await flushPromises();
    await input(w).trigger("keydown", { key: "Escape" });
    expect(w.find(byId("p-options")).exists()).toBe(false);
    expect((input(w).element as HTMLInputElement).value).toBe("هريرة");
    await input(w).trigger("keydown", { key: "Escape" });
    expect((input(w).element as HTMLInputElement).value).toBe("");
    await input(w).setValue("ابو هريره");
    await w.find(byId("p-option")).trigger("click");
    expect(w.emitted("pick")?.[0]).toEqual([items[3]]);
    w.unmount();
  });

  it("says when nothing is found", async () => {
    const { w } = picker();
    await input(w).setValue("لا شيء");
    await flushPromises();
    expect(w.find(byId("p-none")).exists()).toBe(true);
    w.unmount();
  });
});
