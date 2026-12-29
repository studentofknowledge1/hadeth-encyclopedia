// What differs on a Mac (keys.ts MAC): Cmd for Ctrl, the keys named so, the menu's keys left to it, and the clipboard.
import { afterEach, describe, expect, it, vi } from "vitest";

vi.hoisted(() => {
  const mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)";
  Object.defineProperty(navigator, "userAgent", { value: mac, configurable: true });
});
import { toClipboardWhenRead } from "./copy";
import { isWebviewKey, KEYS, MAC, named, RESULT_KEYS, shortcutOf } from "./keys";

const key = (k: string, mods: KeyboardEventInit = {}): KeyboardEvent => {
  const e = new KeyboardEvent("keydown", { key: k, ...mods });
  Object.defineProperty(e, "target", { value: document.createElement("input") });
  return e;
};

describe("on a Mac", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("names the keys as its keyboard has them", () => {
    expect(MAC).toBe(true);
    expect([KEYS.search, KEYS["close-tab"], KEYS["ui-bigger"], KEYS.back]).toEqual(["/ أو Cmd+K", "Cmd+W", "Cmd+=", "Option+→"]);
    expect([KEYS["next-tab"], KEYS["previous-tab"]]).toEqual(["Ctrl+Tab", "Ctrl+Shift+Tab"]);
    expect([RESULT_KEYS.next, named("Ctrl++")]).toEqual(["Option+↓", "Cmd++"]);
  });

  it("takes Cmd for a letter and leaves Ctrl to the text; along the tabs it is Ctrl", () => {
    expect(shortcutOf(key("k", { metaKey: true }))).toBe("search");
    expect(shortcutOf(key("w", { metaKey: true }))).toBe("close-tab");
    expect(shortcutOf(key("b", { ctrlKey: true }))).toBeNull();
    expect(shortcutOf(key("Tab", { ctrlKey: true }))).toBe("next-tab");
    expect(shortcutOf(key("Tab", { ctrlKey: true, shiftKey: true }))).toBe("previous-tab");
  });

  it("takes no key of the menu's or the text's", () => {
    for (const e of [key("h", { metaKey: true }), key("ArrowLeft", { altKey: true }), key("f", { ctrlKey: true })]) {
      expect(isWebviewKey(e)).toBe(false);
    }
  });

  it("promises the clipboard at once a text that is still being read", async () => {
    const write = vi.fn(async ([item]: { data: Record<string, Promise<Blob>> }[]) => void (await item?.data["text/plain"]));
    vi.stubGlobal("ClipboardItem", class { constructor(readonly data: Record<string, Promise<Blob>>) {} });
    Object.defineProperty(navigator, "clipboard", { value: { write }, configurable: true });
    let read: (text: string | null) => void = () => undefined;
    const copied = toClipboardWhenRead(new Promise((done) => (read = done)));
    expect(write).toHaveBeenCalledTimes(1);
    read("نص");
    expect(await copied).toBe(true);
    expect(await toClipboardWhenRead(Promise.resolve(null))).toBe(false);
  });
});
