import { describe, expect, it, vi } from "vitest";
import { place } from "./popover";

/** An element at a place of the window, as high as its content or as its max-height allows. */
function box(top: number, height: number, width = 200): HTMLElement {
  const el = document.createElement("div");
  el.getBoundingClientRect = () => {
    const h = Math.min(height, parseFloat(el.style.maxHeight) || Infinity);
    return { top, height: h, bottom: top + h, left: 300, right: 300 + width, width } as DOMRect;
  };
  return el;
}

describe("popover", () => {
  it("opens under its target, over it when only there is room, and is never higher than the larger room", () => {
    const at = (target: HTMLElement, height: number): [string, string] => {
      const pop = box(0, height);
      place(pop, target);
      return [pop.style.top, pop.style.maxHeight];
    };
    const middle = window.innerHeight / 2;
    expect(at(box(100, 40), 200)).toEqual(["146px", ""]);
    expect(at(box(window.innerHeight - 100, 40), 200)).toEqual([`${window.innerHeight - 306}px`, ""]);
    // no room for it on either side: the larger one, and it scrolls
    const [top, max] = at(box(middle - 100, 40), 5000);
    expect([top, max]).toEqual([`${middle - 54}px`, `${middle + 48}px`]);
    const [over, most] = at(box(middle + 60, 40), 5000);
    expect([over, most]).toEqual(["6px", `${middle + 48}px`]);
    // beside something scrolled out of the window it stays inside
    const [out, high] = at(box(window.innerHeight + 30, 40), 5000);
    expect([out, high]).toEqual(["6px", `${window.innerHeight - 12}px`]);
  });

  it("goes with what it is beside when the window changes its size", () => {
    const pop = box(0, 200);
    let top = 100;
    const target = box(0, 40);
    target.getBoundingClientRect = () => ({ top, bottom: top + 40, right: 500 }) as DOMRect;
    document.body.append(pop, target);
    vi.spyOn(pop, "matches").mockReturnValue(true);
    place(pop, target);
    top = 50;
    window.dispatchEvent(new Event("resize"));
    expect(pop.style.top).toBe("96px");
    pop.remove();
    target.remove();
  });
});
