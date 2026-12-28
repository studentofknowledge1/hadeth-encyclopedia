import { flushPromises, mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import NarratorName from "./NarratorName.vue";

vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get: () => Promise.resolve([{ id: 7, grade: { grade: "thiqa", rank: 2, by: "ibn_hajar", from: null } }]),
}));
const open = vi.fn();
vi.mock("../router", () => ({ open: (p: string) => open(p) }));

describe("NarratorName", () => {
  it("is a link to his entry with the dot of his grade, and opens it", async () => {
    const w = mount(NarratorName, { props: { id: 7, name: "مالك" }, slots: { default: "<small> · ٣</small>" }, attrs: { class: "entry" } });
    await flushPromises();
    expect(w.attributes("href")).toBe("#/narrator/7");
    expect(w.classes()).toContain("entry");
    expect(w.find(".gdot").attributes("data-grade")).toBe("thiqa");
    expect(w.text()).toBe("مالك · ٣");
    await w.trigger("click");
    expect(open).toHaveBeenCalledWith("/narrator/7");
  });

  it("has no dot for a scholar whose words follow", async () => {
    const w = mount(NarratorName, { props: { id: 7, name: "مالك", speaker: true } });
    await flushPromises();
    expect(w.attributes("href")).toBe("#/narrator/7");
    expect(w.find(".gdot").exists()).toBe(false);
  });

  it("leaves the click to the screen that marks the one opened", async () => {
    const mine = vi.fn();
    open.mockClear();
    const w = mount(NarratorName, { props: { id: 7, name: "مالك", onOpen: mine } });
    await w.trigger("click");
    expect(mine).toHaveBeenCalledWith(7);
    expect(open).not.toHaveBeenCalled();
  });

  it("is the name alone for a scholar with no record of ours", async () => {
    expect(mount(NarratorName, { props: { id: null, name: "ثعلب" } }).element.tagName).toBe("SPAN");
    const w = mount(NarratorName, { props: { id: 13636, name: "ثعلب النحوي" } });
    await flushPromises();
    expect(w.element.tagName).toBe("SPAN");
    expect(w.text()).toBe("ثعلب النحوي");
  });
});
