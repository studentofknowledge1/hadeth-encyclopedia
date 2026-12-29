import { flushPromises, mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { app } from "../store";
import type { AskedWord } from "../wordAt";
import ContextMenu from "./ContextMenu.vue";

const get = vi.hoisted(() => vi.fn());
const on = vi.hoisted(() => ({ android: false }));
vi.mock("../api", async (original) => ({
  ...(await original<typeof import("../api")>()),
  get,
  get ANDROID() {
    return on.android;
  },
}));

const writeText = vi.fn(() => Promise.resolve());
const readText = vi.fn(() => Promise.resolve("منقول"));

/** A right click on an element: whether the webview's own menu was kept away, and the choices of ours. */
async function rightClick(el: Element): Promise<{ kept: boolean; choices: string[] }> {
  const e = new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: 300, clientY: 200 });
  el.dispatchEvent(e);
  await flushPromises();
  return { kept: e.defaultPrevented, choices: choices().map((b) => b.querySelector("span")!.textContent! + (b.disabled ? " (off)" : "")) };
}
const choices = (): HTMLButtonElement[] => [...document.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')];
const choose = async (label: string): Promise<void> => {
  choices().find((b) => b.textContent!.includes(label))!.click();
  await flushPromises();
};

describe("the right click", () => {
  beforeEach(() => {
    writeText.mockClear();
    readText.mockClear();
    Object.defineProperty(navigator, "clipboard", { value: { writeText, readText }, configurable: true });
    // jsdom types nothing: what the browser does with a text inserted
    document.execCommand = vi.fn((what: string, _ui?: boolean, text = "") => {
      const f = document.activeElement as HTMLInputElement;
      f.setRangeText(what === "delete" ? "" : text, f.selectionStart ?? 0, f.selectionEnd ?? 0, "end");
      return true;
    });
    document.body.innerHTML = '<p>إنما الأعمال</p><a href="#/node/1">رابط</a><input value="كلمة أخرى"><input type="range">';
    window.getSelection()?.removeAllRanges();
    app.error = "";
    mount(ContextMenu, { attachTo: document.body });
  });

  it("never shows the webview's menu, and nothing where there is nothing to do", async () => {
    for (const what of ["p", "a", "input[type=range]"]) {
      expect(await rightClick(document.querySelector(what)!)).toEqual({ kept: true, choices: [] });
    }
  });

  it("copies the text selected under it", async () => {
    const p = document.querySelector("p")!;
    window.getSelection()!.selectAllChildren(p);
    expect(await rightClick(document.querySelector("a")!)).toEqual({ kept: true, choices: [] });
    expect((await rightClick(p)).choices).toEqual(["نسخ"]);
    await choose("نسخ");
    expect(writeText).toHaveBeenCalledWith("إنما الأعمال");
    expect(choices()).toEqual([]);
  });

  it("leaves the text selected and the box to the system's own bar on Android", async () => {
    on.android = true;
    const p = document.querySelector("p")!;
    window.getSelection()!.selectAllChildren(p);
    expect(await rightClick(p)).toEqual({ kept: false, choices: [] });
    expect(await rightClick(document.querySelector("input")!)).toEqual({ kept: false, choices: [] });
    on.android = false;
  });

  it("cuts, copies, pastes and selects all in a box", async () => {
    const box = document.querySelector("input")!;
    box.focus();
    box.setSelectionRange(0, 0);
    expect((await rightClick(box)).choices).toEqual(["قص (off)", "نسخ (off)", "لصق", "تحديد الكل"]);
    await choose("تحديد الكل");
    expect(box.selectionEnd).toBe(box.value.length);
    box.setSelectionRange(0, 4);
    expect((await rightClick(box)).choices).toEqual(["قص", "نسخ", "لصق", "تحديد الكل"]);
    await choose("قص");
    expect(writeText).toHaveBeenLastCalledWith("كلمة");
    expect(box.value).toBe(" أخرى");
    await rightClick(box);
    await choose("لصق");
    expect(box.value).toBe("منقول أخرى");
  });

  it("says the key when the clipboard is not given", async () => {
    readText.mockRejectedValueOnce(new Error("no"));
    await rightClick(document.querySelector("input")!);
    await choose("لصق");
    expect(app.error).toContain("Ctrl+V");
  });

  it("is drawn in the dialog open, whose outside takes no click, and goes by Escape and a click outside", async () => {
    const d = document.createElement("dialog");
    d.open = true;
    d.innerHTML = "<textarea>نص</textarea>";
    document.body.append(d);
    await rightClick(d.querySelector("textarea")!);
    expect(d.querySelector('[role="menu"]')).not.toBeNull();
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true }));
    await flushPromises();
    expect(choices()).toEqual([]);
    await rightClick(document.querySelector("input")!);
    expect(choices()).toHaveLength(4);
    document.querySelector("p")!.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
    await flushPromises();
    expect(choices()).toEqual([]);
  });

  describe("on a word of a book's text", () => {
    /** The caret of a point is at the letter `at` of the text; the word is drawn under it. */
    const pointAt = (node: Text, at: number): void => {
      document.caretRangeFromPoint = () => {
        const r = document.createRange();
        r.setStart(node, at);
        return r;
      };
      Range.prototype.getBoundingClientRect = () => new DOMRect(280, 190, 40, 20);
    };
    const asked: AskedWord[] = [];
    let text: HTMLElement;
    beforeEach(() => {
      asked.length = 0;
      document.body.insertAdjacentHTML("beforeend", '<div class="text"><b>الجَوَّاظُ وَلَا الْجَعْظَرِيُّ .</b> <span class="term" data-tag="غريب">فيفصم</span><a class="who">آدم</a></div>');
      text = document.querySelector(".text")!;
      text.addEventListener("meaning", (e) => asked.push((e as CustomEvent<AskedWord>).detail));
      get.mockReset().mockImplementation((path: string, p: { q?: string; item?: number }) =>
        Promise.resolve(
          path === "/v1/trees/{tree}/search" ?
            { total: 1, found_as: null, hits: p.q === "الْجَعْظَرِيُّ" ? [{ item: { id: 1, link_id: 0 } }, { item: { id: 2, link_id: 2105 } }] : [] }
          : [{ id: p.item }],
        ),
      );
    });
    afterEach(() => Reflect.deleteProperty(document, "caretRangeFromPoint"));

    it("asks the lexicon for its meaning, a word the text does not mark", async () => {
      const b = text.querySelector("b")!;
      pointAt(b.firstChild as Text, 22);
      expect((await rightClick(b)).choices).toEqual(["معناها في المعجم"]);
      expect(get).toHaveBeenCalledWith("/v1/trees/{tree}/search", { tree: "lexicon-1", q: "الْجَعْظَرِيُّ", word: true, limit: 10 });
      await choose("معناها");
      expect(asked[0]?.word).toBe("الْجَعْظَرِيُّ");
      expect(await asked[0]?.read()).toEqual([{ id: 2105 }]);
    });

    it("says so when the lexicon has not the word, and offers nothing on a name or a mark", async () => {
      const b = text.querySelector("b")!;
      pointAt(b.firstChild as Text, 2);
      expect((await rightClick(b)).choices).toEqual(["«الجَوَّاظُ» ليست في معجم الغريب (off)"]);
      pointAt(b.firstChild as Text, b.textContent!.length);
      expect((await rightClick(b)).choices).toEqual([]);
      const who = text.querySelector(".who")!;
      pointAt(who.firstChild as Text, 1);
      expect((await rightClick(who)).choices).toEqual([]);
    });

    it("opens a marked word as a click on it does", async () => {
      const term = text.querySelector<HTMLElement>(".term")!;
      const click = vi.fn();
      term.onclick = click;
      pointAt(term.firstChild as Text, 1);
      expect((await rightClick(term)).choices).toEqual(["معناها في المعجم"]);
      await choose("معناها");
      expect(click).toHaveBeenCalledOnce();
      expect(get).not.toHaveBeenCalled();
    });
  });
});
