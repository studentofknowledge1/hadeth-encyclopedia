import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { oneClickPerPlace } from "./clicks";
import { goIn, openTab, resetTabs, tabs } from "./tabs";

/** A click of the pointer at a time (ms), as the browser gives it: a press, then the click, each a task of its own. */
async function click(el: Element, at: number, x = 10, y = 10): Promise<void> {
  for (const type of ["mousedown", "click"]) {
    const e = new MouseEvent(type, { bubbles: true, cancelable: true, detail: 1, clientX: x, clientY: y });
    Object.defineProperty(e, "timeStamp", { value: at });
    el.dispatchEvent(e);
  }
  await new Promise((done) => setTimeout(done, 0));
}

describe("a double click", () => {
  let link: HTMLElement;
  let under: HTMLElement;
  const next = vi.fn();
  let stop: () => void;

  beforeEach(() => {
    resetTabs("/node/7");
    document.body.innerHTML = '<a href="#/narrator/4"><b>آدم</b></a><button><i></i></button>';
    link = document.querySelector("a")!;
    under = document.querySelector("button")!;
    link.onclick = () => (openTab("/narrator/4"), false);
    next.mockReset();
    under.onclick = next;
    stop = oneClickPerPlace();
  });
  afterEach(() => stop());

  it("on a link opens one place: what the new screen has under the pointer is not clicked", async () => {
    await click(link.firstElementChild!, 1000);
    await click(under.firstElementChild!, 1150);
    expect(tabs.list).toHaveLength(2);
    expect(next).not.toHaveBeenCalled();
    // a third click of a hurried hand is dropped too, and a click made for itself is not
    await click(under, 1300);
    expect(next).not.toHaveBeenCalled();
    await click(under, 1700);
    expect(next).toHaveBeenCalledTimes(1);
  });

  it("does not hold a click elsewhere on the new screen, nor one that follows a click which showed nothing new", async () => {
    await click(link, 1000);
    await click(under, 1100, 200, 10);
    expect(next).toHaveBeenCalledTimes(1);
    await click(document.body, 3000);
    await click(under, 3100);
    expect(next).toHaveBeenCalledTimes(2);
  });

  it("does not hold the same button pressed twice («التالي», «التالي»)", async () => {
    let at = 7;
    under.onclick = () => goIn(`/node/${++at}`);
    await click(under, 1000);
    await click(under, 1150);
    expect(at).toBe(9);
  });

  it("does not hold a click after a place that something else showed", async () => {
    await click(document.body, 1000);
    goIn("/statistics");
    await click(under, 1100);
    expect(next).toHaveBeenCalledTimes(1);
  });

  it("leaves the clicks of the keyboard and of scripts alone", async () => {
    await click(link, 1000);
    under.click();
    expect(next).toHaveBeenCalledTimes(1);
  });

  it("leaves the tabs' bar alone, where tabs are closed one after the other", async () => {
    const bar = document.createElement("div");
    bar.className = "tabbar";
    bar.innerHTML = '<div class="tab"><button></button></div>';
    document.body.append(bar);
    const close = bar.querySelector("button")!;
    // the tab goes, with its button, and another place shows
    close.onclick = () => (openTab("/narrator/4"), close.parentElement!.remove());
    await click(close, 1000);
    await click(under, 1100);
    expect(next).toHaveBeenCalledTimes(1);
  });
});
