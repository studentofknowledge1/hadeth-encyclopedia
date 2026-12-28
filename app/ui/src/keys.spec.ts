import { describe, expect, it } from "vitest";
import { isWebviewKey, shortcutOf } from "./keys";

const key = (k: string, mods: Partial<Pick<KeyboardEvent, "ctrlKey" | "metaKey" | "altKey" | "shiftKey">> = {}, tag = "BODY"): KeyboardEvent => {
  const target = document.createElement(tag);
  const e = new KeyboardEvent("keydown", { key: k, ...mods });
  Object.defineProperty(e, "target", { value: target });
  return e;
};

describe("shortcutOf", () => {
  it("puts the cursor in the quick search by / (not while typing) and Ctrl+K", () => {
    expect(shortcutOf(key("/"))).toBe("search");
    expect(shortcutOf(key("/", {}, "INPUT"))).toBeNull();
    expect(shortcutOf(key("k", { ctrlKey: true }, "INPUT"))).toBe("search");
    expect(shortcutOf(key("K", { ctrlKey: true }))).toBe("search");
  });

  it("closes the tab shown by Ctrl+W, while typing too", () => {
    expect(shortcutOf(key("w", { ctrlKey: true }))).toBe("close-tab");
    expect(shortcutOf(key("w", { ctrlKey: true }, "INPUT"))).toBe("close-tab");
    expect(shortcutOf(key("w"))).toBeNull();
  });

  it("goes along the tabs by Ctrl+Tab and Ctrl+PageDown, back by Ctrl+Shift+Tab and Ctrl+PageUp", () => {
    expect(shortcutOf(key("Tab", { ctrlKey: true }))).toBe("next-tab");
    expect(shortcutOf(key("PageDown", { ctrlKey: true }))).toBe("next-tab");
    expect(shortcutOf(key("Tab", { ctrlKey: true, shiftKey: true }))).toBe("previous-tab");
    expect(shortcutOf(key("PageUp", { ctrlKey: true }, "INPUT"))).toBe("previous-tab");
    expect(shortcutOf(key("Tab"))).toBeNull();
    // as WebKitGTK gives Ctrl+Shift+Tab
    const e = new KeyboardEvent("keydown", { key: "Unidentified", code: "Tab", ctrlKey: true, shiftKey: true });
    Object.defineProperty(e, "target", { value: document.body });
    expect(shortcutOf(e)).toBe("previous-tab");
  });

  it("steps back by Alt+→ and forward by Alt+← (the page runs right to left), not while typing", () => {
    expect(shortcutOf(key("ArrowRight", { altKey: true }))).toBe("back");
    expect(shortcutOf(key("ArrowLeft", { altKey: true }))).toBe("forward");
    expect(shortcutOf(key("ArrowRight", { altKey: true }, "INPUT"))).toBeNull();
    expect(shortcutOf(key("ArrowRight"))).toBeNull();
    expect(shortcutOf(key("ArrowRight", { altKey: true, ctrlKey: true }))).toBeNull();
  });

  it("takes no Arabic letter typed: the letters of the keys named type on their own", () => {
    // on an Arabic layout Ctrl+K and Ctrl+W come as the key's Arabic letter (ن، ص): they are found by the key's place
    const e = new KeyboardEvent("keydown", { key: "ص", code: "KeyW", ctrlKey: true });
    Object.defineProperty(e, "target", { value: document.body });
    expect(shortcutOf(e)).toBe("close-tab");
    expect(shortcutOf(key("ص"))).toBeNull();
    expect(shortcutOf(key("ن"))).toBeNull();
  });

  it("sizes the interface by Ctrl+= (or Ctrl++), Ctrl+- and Ctrl+0, while typing too, by the key or its place", () => {
    expect(shortcutOf(key("=", { ctrlKey: true }))).toBe("ui-bigger");
    expect(shortcutOf(key("+", { ctrlKey: true, shiftKey: true }))).toBe("ui-bigger");
    expect(shortcutOf(key("-", { ctrlKey: true }, "INPUT"))).toBe("ui-smaller");
    expect(shortcutOf(key("0", { ctrlKey: true }))).toBe("ui-normal");
    expect(shortcutOf(key("="))).toBeNull();
    expect(shortcutOf(key("0"))).toBeNull();
    expect(shortcutOf(key("-", { altKey: true }))).toBeNull();
    // the keypad's, and a layout whose keys give other characters there (found by the key's place)
    for (const [k, code, action] of [["+", "NumpadAdd", "ui-bigger"], ["-", "NumpadSubtract", "ui-smaller"], ["٠", "Digit0", "ui-normal"], ["Unidentified", "Equal", "ui-bigger"]] as const) {
      const e = new KeyboardEvent("keydown", { key: k, code, ctrlKey: true });
      Object.defineProperty(e, "target", { value: document.body });
      expect(shortcutOf(e)).toBe(action);
    }
  });
  it("folds and unfolds the side menu by Ctrl+B, while typing too, by the key or its place", () => {
    expect(shortcutOf(key("b", { ctrlKey: true }))).toBe("toggle-nav");
    expect(shortcutOf(key("B", { ctrlKey: true }, "INPUT"))).toBe("toggle-nav");
    const e = new KeyboardEvent("keydown", { key: "لا", code: "KeyB", ctrlKey: true });
    Object.defineProperty(e, "target", { value: document.body });
    expect(shortcutOf(e)).toBe("toggle-nav");
    expect(shortcutOf(key("b"))).toBeNull();
    expect(shortcutOf(key("b", { ctrlKey: true, altKey: true }))).toBeNull();
  });
});

describe("isWebviewKey", () => {
  it("takes the webview's find bar, reload, downloads and own history, also in a box and on an Arabic layout", () => {
    for (const k of ["F3", "F5", "F7", "BrowserBack"]) expect(isWebviewKey(key(k)), k).toBe(true);
    expect(isWebviewKey(key("F5", { ctrlKey: true }))).toBe(true);
    for (const k of ["f", "g", "r", "j", "h", "u", "s"]) {
      expect(isWebviewKey(key(k, { ctrlKey: true }, "INPUT")), k).toBe(true);
      expect(isWebviewKey(key(k.toUpperCase(), { ctrlKey: true, shiftKey: true })), k).toBe(true);
    }
    expect(isWebviewKey(new KeyboardEvent("keydown", { key: "ب", code: "KeyF", ctrlKey: true }))).toBe(true);
    expect(isWebviewKey(key("ArrowLeft", { altKey: true }, "INPUT"))).toBe(true);
  });

  it("leaves what is typed, the keys of a text edited, and the printing", () => {
    for (const k of ["f", "ArrowLeft", "Enter", "F1"]) expect(isWebviewKey(key(k, {}, "INPUT")), k).toBe(false);
    for (const k of ["a", "c", "v", "x", "z", "y", "p", "ArrowLeft"]) {
      expect(isWebviewKey(key(k, { ctrlKey: true }, "INPUT")), k).toBe(false);
    }
    expect(isWebviewKey(key("f", { ctrlKey: true, altKey: true }, "INPUT"))).toBe(false);
  });
});
