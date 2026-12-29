import { afterEach, describe, expect, it } from "vitest";
import { low, narrow, watchSize } from "./phoneSize";

function size(w: number, h: number): void {
  Object.assign(window, { innerWidth: w, innerHeight: h });
  window.dispatchEvent(new Event("resize"));
}

describe("the window of a phone", () => {
  const [w, h] = [window.innerWidth, window.innerHeight];
  let stop = (): void => undefined;
  afterEach(() => {
    size(w, h);
    stop();
  });

  it("is narrow upright and low sideways; a tablet's and a computer's are neither", () => {
    stop = watchSize();
    const of = (...at: [number, number]): [boolean, boolean] => (size(...at), [narrow.value, low.value]);
    expect(of(360, 728)).toEqual([true, false]);
    expect(of(867, 388)).toEqual([false, true]);
    expect(of(600, 880)).toEqual([false, false]);
    expect(of(960, 520)).toEqual([false, false]);
    expect(of(820, 560)).toEqual([false, false]);
  });

  it("is not low for the keyboard on the screen, and is measured afresh when the phone is turned", () => {
    stop = watchSize();
    size(360, 728);
    size(360, 420);
    expect(low.value).toBe(false);
    size(752, 336);
    expect(low.value).toBe(true);
    // a tablet turned with its keyboard open, then closed
    size(960, 260);
    size(960, 520);
    expect(low.value).toBe(false);
  });
});
