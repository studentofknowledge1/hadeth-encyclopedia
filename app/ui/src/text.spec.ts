import { afterEach, describe, expect, it, vi } from "vitest";
import { prefs } from "./prefs";
import { copyPlain, JOINER, keepOnLine, onLine, plain, storedDigits } from "./text";

describe("text drawn on its line", () => {
  it("puts a joiner after each mark that ends a word, and only there", () => {
    expect(onLine("قَالَ رَسُولُ اللهِ")).toBe(`قَالَ${JOINER} رَسُولُ${JOINER} اللهِ${JOINER}`);
    expect(onLine("حدثنا سفيان")).toBe("حدثنا سفيان");
    // a shadda and its vowel at the end: one joiner, after both
    expect(onLine("ثُمَّ،")).toBe(`ثُمَّ${JOINER}،`);
    expect(onLine("اللهُ.")).toBe(`اللهُ${JOINER}.`);
  });

  it("puts a joiner after a لا that ends a word when its lam has a mark", () => {
    // drawn as one glyph with the mark after it, it was moved up by the mark's place
    expect(onLine("لَا يُعْضَدُ")).toBe(`لَا${JOINER} يُعْضَدُ${JOINER}`);
    expect(onLine("إِلَّا وَلَا، رَجُلًا")).toBe(`إِلَّا${JOINER} وَلَا${JOINER}، رَجُلًا${JOINER}`);
    // no mark to move it, or not the word's end
    expect(onLine("لا إلا")).toBe("لا إلا");
    expect(onLine("الْإِفْكِ لَاحَ")).toBe(`الْإِفْكِ${JOINER} لَاحَ${JOINER}`);
    expect(onLine(onLine("لَا"))).toBe(`لَا${JOINER}`);
  });

  it("leaves out the direction marks of the data", () => {
    expect(onLine("أَحْيَاءً \u200eوَأَمْوَاتًا")).toBe(`أَحْيَاءً${JOINER} وَأَمْوَاتًا`);
    expect(onLine("\u200fقَوْلُهُ :")).toBe(`قَوْلُهُ${JOINER} :`);
  });

  it("adds nothing twice and gives back the stored text", () => {
    const once = onLine("رَضِيَ اللهُ عَنْهُ");
    expect(onLine(once)).toBe(once);
    expect(plain(once)).toBe("رَضِيَ اللهُ عَنْهُ");
  });

  it("keeps the texts a screen writes on their line, but not a field's", async () => {
    const root = document.createElement("div");
    root.innerHTML = "<p>قَالَ</p><textarea>قَالَ</textarea>";
    document.body.append(root);
    const watch = keepOnLine(root);
    expect(root.querySelector("p")?.textContent).toBe(`قَالَ${JOINER}`);
    const p = document.createElement("p");
    p.textContent = "سَمِعْتُ";
    root.append(p);
    await Promise.resolve();
    expect(p.textContent).toBe(`سَمِعْتُ${JOINER}`);
    // rewritten in place, as Vue does
    (p.firstChild as Text).data = "عُمَرَ";
    await Promise.resolve();
    expect(p.textContent).toBe(`عُمَرَ${JOINER}`);
    expect(root.querySelector("textarea")?.textContent).toBe("قَالَ");
    watch.disconnect();
    root.remove();
  });

  it("walks a batch once: a node inside another added node, a field inside an added node, a node gone again", async () => {
    const root = document.createElement("div");
    document.body.append(root);
    const watch = keepOnLine(root);
    const outer = document.createElement("div");
    root.append(outer);
    const inner = document.createElement("p");
    inner.textContent = "قَالَ";
    outer.append(inner);
    const field = document.createElement("textarea");
    field.textContent = "قَالَ";
    outer.append(field);
    const gone = document.createElement("p");
    gone.textContent = "عَنْ";
    root.append(gone);
    gone.remove();
    await Promise.resolve();
    expect(inner.textContent).toBe(`قَالَ${JOINER}`);
    expect(field.textContent).toBe("قَالَ");
    expect(gone.textContent).toBe("عَنْ");
    // the observer's own writes are not records left for the next batch
    expect(watch.takeRecords()).toHaveLength(0);
    watch.disconnect();
    root.remove();
  });

  it("copies the stored text", () => {
    vi.spyOn(window, "getSelection").mockReturnValue({ toString: () => `قَالَ${JOINER} لَهُ${JOINER}` } as Selection);
    const data = new Map<string, string>();
    const e = { clipboardData: { setData: (k: string, v: string) => data.set(k, v) }, preventDefault: vi.fn() };
    copyPlain(e as unknown as ClipboardEvent);
    expect(data.get("text/plain")).toBe("قَالَ لَهُ");
    expect(e.preventDefault).toHaveBeenCalled();
  });
});

describe("the books' own digits", () => {
  afterEach(() => {
    prefs.digits = "latin";
    vi.restoreAllMocks();
    getSelection()?.removeAllRanges();
    document.body.replaceChildren();
  });

  /** A book's text with a page mark of the app inside it, beside the app's own words. */
  function screen(): HTMLElement {
    const root = document.createElement("div");
    root.innerHTML =
      '<div class="text" data-digits="book">( 1 ) كتاب بدء الوحي <span class="pg" data-digits="app">ص ٦</span>1 - باب</div>' +
      '<p class="own">127.0.0.1</p>';
    document.body.append(root);
    return root;
  }

  it("draws them in the Arabic digits, digit for digit, in the books' text only", async () => {
    prefs.digits = "arabic";
    const root = screen();
    const watch = keepOnLine(root);
    const text = root.querySelector(".text") as HTMLElement;
    expect(text.textContent).toBe("( ١ ) كتاب بدء الوحي ص ٦١ - باب");
    // the app's own words keep theirs: the loopback address of the settings
    expect(root.querySelector(".own")?.textContent).toBe("127.0.0.1");
    // a text the screen writes again, as Vue does
    (text.firstChild as Text).data = "( 22 ) باب";
    await Promise.resolve();
    expect(text.firstChild?.textContent).toBe("( ٢٢ ) باب");
    watch.disconnect();
  });

  it("leaves them Latin under the Latin digits", () => {
    const root = screen();
    keepOnLine(root).disconnect();
    expect(root.querySelector(".text")?.firstChild?.textContent).toBe("( 1 ) كتاب بدء الوحي ");
  });

  it("gives them back Latin, the same length", () => {
    expect(storedDigits("( ١٢ ) باب ٣٤٥")).toBe("( 12 ) باب 345");
    expect(storedDigits("٠١٢٣٤٥٦٧٨٩")).toHaveLength(10);
  });

  it("copies a book's text with its digits as stored and draws it again as it was", () => {
    prefs.digits = "arabic";
    const root = screen();
    keepOnLine(root).disconnect();
    const text = root.querySelector(".text") as HTMLElement;
    const first = text.firstChild as Text;
    const last = text.lastChild as Text;
    // from inside the first number to the end of the second text, selected backwards
    getSelection()?.setBaseAndExtent(last, last.data.length, first, 2);
    const data = new Map<string, string>();
    const e = { clipboardData: { setData: (k: string, v: string) => data.set(k, v) }, preventDefault: vi.fn() };
    copyPlain(e as unknown as ClipboardEvent);
    // the page mark is the app's: its number stays as drawn
    expect(data.get("text/plain")).toBe("1 ) كتاب بدء الوحي ص ٦1 - باب");
    expect(e.preventDefault).toHaveBeenCalled();
    expect(text.textContent).toBe("( ١ ) كتاب بدء الوحي ص ٦١ - باب");
    const sel = getSelection();
    expect([sel?.anchorNode, sel?.anchorOffset, sel?.focusNode, sel?.focusOffset]).toEqual([last, last.data.length, first, 2]);
  });

  it("copies the app's own words as drawn", () => {
    prefs.digits = "arabic";
    const root = screen();
    const own = root.querySelector(".own")?.firstChild as Text;
    own.data = "حديث ٢٢";
    getSelection()?.setBaseAndExtent(own, 0, own, own.data.length);
    const e = { clipboardData: { setData: vi.fn() }, preventDefault: vi.fn() };
    copyPlain(e as unknown as ClipboardEvent);
    // nothing to change: the copy is left to the web view
    expect(e.preventDefault).not.toHaveBeenCalled();
  });
});
