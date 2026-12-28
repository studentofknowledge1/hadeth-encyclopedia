import { flushPromises, mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import { reactive } from "vue";
import { prefs } from "../prefs";
import type { Branch, Leafy } from "../tree";
import TreeLevel from "./TreeLevel.vue";

const branch = (id: number, label: string, leaf: boolean, children?: Branch<Leafy>[]): Branch<Leafy> => ({
  item: { id, is_leaf: leaf },
  label,
  open: children !== undefined,
  children,
});

describe("TreeLevel", () => {
  it("is one tab stop, names the branch its fold opens, and moves with the arrows", async () => {
    const items = [branch(1, "أ", false), branch(2, "ب", true)];
    const w = mount(TreeLevel, { props: { items, chosen: null, depth: 0 }, attachTo: document.body });
    const labels = w.findAll(".tree-label");
    expect(labels.map((l) => l.attributes("tabindex"))).toEqual(["0", "-1"]);
    expect(w.find(".fold").attributes("aria-label")).toBe("افتح أ");
    expect(w.find(".fold").attributes("tabindex")).toBe("-1");
    (labels[0]?.element as HTMLElement).focus();
    await labels[0]?.trigger("keydown", { key: "ArrowDown" });
    expect(document.activeElement).toBe(labels[1]?.element);
    await labels[0]?.trigger("keydown", { key: "ArrowLeft" });
    expect((w.emitted("toggle")?.[0]?.[0] as Branch<Leafy>).item.id).toBe(1);
    w.unmount();
  });

  it("reads a long level a page at a time, and turns to the page of the item chosen", async () => {
    const items = Array.from({ length: 160 }, (_, i) => branch(i + 1, "ب" + i, true));
    const w = mount(TreeLevel, { props: { items, chosen: null, depth: 0 } });
    const labels = () => w.findAll(".tree-label").map((l) => l.text());
    expect(labels()).toHaveLength(50);
    const pager = () => w.find('[data-robotframework-id="reference-tree-pager"]');
    expect(pager().find(".pager-status").text()).toBe("الصفحة 1 من 4 | 1–50 من 160");
    expect(pager().element.closest("li")?.getAttribute("role")).toBe("none");
    await pager().find("[data-page='4']").trigger("click");
    expect(labels()).toEqual(items.slice(150).map((b) => b.label));
    // an item chosen from elsewhere (a link, the trail): the level shows its page
    await w.setProps({ chosen: 77 });
    expect(pager().find(".pager-current").text()).toBe("2");
    expect(w.find(".row.chosen").text()).toBe("ب76");
    // another list starts again from its first page
    await w.setProps({ chosen: null, items: items.slice(0, 120) });
    expect(pager().find(".pager-current").text()).toBe("1");
  });

  it("shows at every level the page of the path to the item chosen, opened after it was chosen, and lets a page turned by hand be", async () => {
    // Bukhari 5185 (node 8032): its kitab is row 67 of 97 under the book, its bab row 81 of 125 under the kitab
    const babs = Array.from({ length: 125 }, (_, i) => branch(1000 + i, "باب " + i, false));
    const kitabs = Array.from({ length: 97 }, (_, i) => branch(100 + i, "كتاب " + i, false));
    const items = reactive([branch(1, "الكتاب", false, kitabs)]);
    const w = mount(TreeLevel, { props: { items, chosen: null, depth: 0 } });
    const currents = () => w.findAll(".pager-current").map((p) => p.text());
    expect(currents()).toEqual(["1"]);
    // the text is chosen first, then the path to it opened a level at a time (BookViewer's openPath)
    await w.setProps({ chosen: 8032 });
    const kitab = items[0]!.children![66]!;
    kitab.children = babs;
    kitab.open = true;
    const bab = kitab.children[80]!;
    bab.children = [branch(8031, "حديث", true), branch(8032, "حديث آخر", true)];
    bab.open = true;
    await flushPromises();
    expect(currents()).toEqual(["2", "2"]);
    expect(w.find(".row.chosen").text()).toBe("حديث آخر");
    expect(w.findAll(".tree-label").map((l) => l.text())).toContain("كتاب 66");
    // a level turned by hand stays where it was put, also when another branch is opened or closed
    await w.findAll(".pager")[0]!.find("[data-page='1']").trigger("click");
    const k3 = items[0]!.children![3]!;
    k3.children = [branch(9000, "باب", true)];
    k3.open = true;
    await flushPromises();
    expect(currents()[0]).toBe("1");
    // until another item is chosen: its path's page again
    await w.setProps({ chosen: 8031 });
    expect(currents()).toEqual(["2", "2"]);
    expect(w.find(".row.chosen").text()).toBe("حديث");
  });

  it("says a book's heading in the app's digits in its tooltip and its fold's name, as it is drawn", async () => {
    const heading = "( 1 ) كتاب بدء الوحي";
    const items = [branch(5, heading, false)];
    const tips = (w: ReturnType<typeof mount>) => [w.find(".tree-label").attributes("title"), w.find(".fold").attributes("aria-label")];
    prefs.digits = "arabic";
    try {
      const w = mount(TreeLevel, { props: { items, chosen: null, depth: 0, oneLine: true, book: true } });
      expect(w.attributes("data-digits")).toBe("book");
      expect(tips(w)).toEqual(["( ١ ) كتاب بدء الوحي", "افتح ( ١ ) كتاب بدء الوحي"]);
      // the label itself is left to text.ts, which draws every text marked as the books'
      expect(w.find(".tree-label").text()).toBe(heading);
      // the digits as they change
      prefs.digits = "latin";
      await w.vm.$nextTick();
      expect(tips(w)).toEqual([heading, `افتح ${heading}`]);
      prefs.digits = "arabic";
      // a nested level is the book's as well
      const nested = mount(TreeLevel, {
        props: { items: [branch(1, "كتاب", false, [branch(2, "باب 3", true)])], chosen: null, depth: 0, oneLine: true, book: true },
      });
      expect(nested.findAll(".tree-label").map((l) => l.attributes("title"))).toEqual(["كتاب", "باب ٣"]);
      expect(nested.findAll("[data-digits]")).toHaveLength(1);
      // a tree that is not a book's says its labels as they are
      const other = mount(TreeLevel, { props: { items, chosen: null, depth: 0, oneLine: true } });
      expect(other.attributes("data-digits")).toBeUndefined();
      expect(tips(other)).toEqual([heading, `افتح ${heading}`]);
    } finally {
      prefs.digits = "latin";
    }
  });
});
