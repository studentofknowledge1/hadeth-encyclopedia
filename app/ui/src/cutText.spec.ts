import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { tellCutTexts } from "./cutText";

/** An element with the sizes a layout would give it (the tests' document has none). */
function sized(el: HTMLElement, [scrollWidth, clientWidth]: [number, number], [scrollHeight, clientHeight] = [20, 20]): void {
  for (const [k, value] of Object.entries({ scrollWidth, clientWidth, scrollHeight, clientHeight })) Object.defineProperty(el, k, { value, configurable: true });
}
const enter = (el: Element): boolean => el.dispatchEvent(new Event("pointerover", { bubbles: true }));

describe("cutText", () => {
  let stop: () => void;
  beforeEach(() => (stop = tellCutTexts()));
  afterEach(() => {
    stop();
    document.body.innerHTML = "";
  });

  function draw(html: string): HTMLElement {
    document.body.innerHTML = html;
    return document.querySelector<HTMLElement>(".t")!;
  }

  it("tells the whole of a text cut with «…», also from a part of it, and no more once it fits", () => {
    const el = draw('<p class="t" style="text-overflow: ellipsis">حديث\u200c <b>طويل</b></p>');
    sized(el, [300, 100]);
    enter(el.querySelector("b")!);
    expect(el.title).toBe("حديث طويل");
    sized(el, [100, 100]);
    enter(el);
    expect(el.title).toBe("");
  });

  it("leaves a text that fits, one that says its whole, and one that is not cut with «…»", () => {
    const fits = draw('<p class="t" style="text-overflow: ellipsis">حديث</p>');
    sized(fits, [100, 100]);
    enter(fits);
    expect(fits.title).toBe("");
    const said = draw('<a title="حديث طويل، ت ٢٥٦"><p class="t" style="text-overflow: ellipsis">حديث طويل</p></a>');
    sized(said, [300, 100]);
    enter(said);
    expect(said.title).toBe("");
    const wide = draw('<p class="t">حديث</p>');
    sized(wide, [300, 100]);
    enter(wide);
    expect(wide.title).toBe("");
  });

  it("puts what the text says of itself, or its link, under the whole", () => {
    const own = draw('<p class="t" title="اذهب إليه" style="text-overflow: ellipsis">حديث طويل</p>');
    sized(own, [300, 100]);
    enter(own);
    enter(own);
    expect(own.title).toBe("حديث طويل\nاذهب إليه");
    sized(own, [100, 100]);
    enter(own);
    expect(own.title).toBe("اذهب إليه");
    const link = draw('<a title="اذهب إليه"><p class="t" style="text-overflow: ellipsis">حديث طويل</p></a>');
    sized(link, [300, 100]);
    enter(link);
    expect(link.title).toBe("حديث طويل\nاذهب إليه");
  });
});
