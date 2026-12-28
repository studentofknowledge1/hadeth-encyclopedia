import { describe, expect, it, vi } from "vitest";
import { flushPromises, mount } from "@vue/test-utils";
import { defineComponent, h, ref } from "vue";
import { lineAt, topOfLine, useLine } from "./readingLine";

/** A text laid out in lines of `width` letters, 20 px each (jsdom has no layout): the rect of a range by its letter. */
function laidOut(html: string, width: number, from = 0): HTMLElement {
  const root = document.createElement("div");
  root.innerHTML = html;
  document.body.append(root);
  vi.spyOn(document, "createRange").mockImplementation(() => {
    const at = { node: null as Node | null, offset: 0 };
    return {
      setStart: (node: Node, offset: number) => Object.assign(at, { node, offset }),
      setEnd: () => undefined,
      getBoundingClientRect() {
        let before = 0;
        const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        while (walker.nextNode() && walker.currentNode !== at.node) if (!walker.currentNode.parentElement?.closest(".pg")) before += (walker.currentNode as Text).data.match(/\p{L}/gu)?.length ?? 0;
        before += (at.node as Text).data.slice(0, at.offset).match(/\p{L}/gu)?.length ?? 0;
        const top = from + Math.floor(before / width) * 20;
        return { top, bottom: top + 20 } as DOMRect;
      },
    } as unknown as Range;
  });
  return root;
}

describe("readingLine", () => {
  const html = "<span>أَبَتَ ثج</span> <span class='pg'>ص جزء</span><b>حخد ذرزس</b>، شصض";

  it("tells the line at the top by the letters before it, marks and what the app draws not counted", () => {
    expect(lineAt(laidOut(html, 5), 0)).toBe(0);
    expect(lineAt(laidOut(html, 5), 11)).toBe(5);
    expect(lineAt(laidOut(html, 5, -20), 0)).toBe(5);
    expect(lineAt(laidOut(html, 5), 100)).toBeNull();
    expect(lineAt(laidOut("", 5), 0)).toBeNull();
  });

  it("finds the line of a letter whatever the width, the last for a letter past the end", () => {
    expect(topOfLine(laidOut(html, 5), 10)).toBe(40);
    expect(topOfLine(laidOut(html, 3), 10)).toBe(60);
    expect(topOfLine(laidOut(html, 5), 999)).toBe(40);
    expect(topOfLine(laidOut("", 5), 3)).toBeNull();
  });
});

describe("useLine", () => {
  it("holds the line when what comes later into the text moves its words to other lines, its height the same", async () => {
    // ten letters a line of 20 px; the dots take the room of six letters
    const text = document.createElement("div");
    text.textContent = "ب".repeat(100);
    let dots = 0;
    const box = document.createElement("div");
    vi.spyOn(document, "createRange").mockImplementation(() => {
      let at = 0;
      return {
        setStart: (_: Node, offset: number) => (at = offset),
        setEnd: () => undefined,
        getBoundingClientRect() {
          const top = Math.floor((at + dots) / 10) * 20 - box.scrollTop;
          return { top, bottom: top + 20 } as DOMRect;
        },
      } as unknown as Range;
    });
    let put: ((line: number) => void) | undefined;
    const w = mount(defineComponent({
      setup() {
        ({ put } = useLine({ box: ref(box), text: () => text, line: ref(0), moved: () => undefined }));
        return () => h("div");
      },
    }));
    put?.(35);
    expect(box.scrollTop).toBe(52);
    dots = 6;
    text.append(document.createElement("i"));
    await flushPromises();
    expect(box.scrollTop).toBe(72);
    w.unmount();
  });
});
