// The program's keyboard shortcuts, wherever the keyboard is (App.vue). Each is a Ctrl or Alt combination, or a key
// that is not typed in a box, so that none takes a letter typed, in Arabic or not; the letters are found by the key's
// place too (`code`), as an Arabic layout gives Ctrl+W as «ص». Each is shown where its action is: the quick search's
// placeholder, the tabs', the back and forward buttons' and the side menu's toggle's titles.

/** Whether this is a Mac, whose Cmd is what Ctrl is elsewhere, and whose Ctrl and Option with a letter or an arrow are the
 *  system's own in a box typed in. */
export const MAC = /Macintosh/.test(navigator.userAgent);

/** Keys as this machine's keyboard has them, from their names elsewhere; along the tabs it is Ctrl on a Mac too. */
export const named = (keys: string): string => (MAC ? keys.replace(/Ctrl(?!\+(Shift\+)?Tab)/g, "Cmd").replace(/Alt/g, "Option") : keys);

export type Shortcut =
  | "search"
  | "close-tab"
  | "next-tab"
  | "previous-tab"
  | "back"
  | "forward"
  | "ui-bigger"
  | "ui-smaller"
  | "ui-normal"
  | "toggle-nav";

/** What each shortcut does, as the titles say it (the keys as written on them). */
export const KEYS: Record<Shortcut, string> = {
  search: named("/ أو Ctrl+K"),
  "close-tab": named("Ctrl+W"),
  "next-tab": named("Ctrl+Tab"),
  "previous-tab": named("Ctrl+Shift+Tab"),
  back: named("Alt+→"),
  forward: named("Alt+←"),
  "ui-bigger": named("Ctrl+="),
  "ui-smaller": named("Ctrl+-"),
  "ui-normal": named("Ctrl+0"),
  "toggle-nav": named("Ctrl+B"),
};

/** The step in the tab's history a mouse's side button asks: its back button (the DOM's button 3) back, its forward
 *  button (4) forward, as Alt+→ and Alt+←; null for another button. */
export function mouseStepOf(e: MouseEvent): "back" | "forward" | null {
  return e.button === 3 ? "back" : e.button === 4 ? "forward" : null;
}

/** The keys of the result bar of a hit opened from a list (ResultBar.vue): Alt+↑ and Alt+↓, free of the reader's
 *  arrows (a text before or after) and of the tab's history (Alt+→ and Alt+←). */
export const RESULT_KEYS = { next: named("Alt+↓"), previous: named("Alt+↑") };

/** The step among the results a key pressed asks (not while typing in a box), or null. */
export function resultStepOf(e: KeyboardEvent): 1 | -1 | null {
  if (!e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || typing(e)) return null;
  return e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : null;
}

function typing(e: KeyboardEvent): boolean {
  const t = e.target as HTMLElement | null;
  return t !== null && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
}

/** The letter key pressed, by its value or, on another layout than the Latin, by its place. */
const letter = (e: KeyboardEvent, l: string): boolean => e.key.toLowerCase() === l || e.code === `Key${l.toUpperCase()}`;

/** The shortcut a key pressed is, or null. */
export function shortcutOf(e: KeyboardEvent): Shortcut | null {
  const alongTabs = e.key === "Tab" || e.code === "Tab" || e.key === "PageDown" || e.key === "PageUp";
  const ctrl = e.metaKey || (e.ctrlKey && (!MAC || alongTabs));
  if (ctrl && !e.altKey) {
    if (letter(e, "k")) return "search";
    if (letter(e, "w")) return "close-tab";
    if (letter(e, "b")) return "toggle-nav";
    // Shift+Tab comes from WebKitGTK as the key «Unidentified» (GTK's ISO_Left_Tab): found by its place
    if (e.key === "Tab" || e.code === "Tab") return e.shiftKey ? "previous-tab" : "next-tab";
    if (e.key === "PageDown") return "next-tab";
    if (e.key === "PageUp") return "previous-tab";
    // the interface's size: by the key, the keypad's, or the key's place (another layout's characters there)
    if (e.key === "=" || e.key === "+" || e.code === "Equal" || e.code === "NumpadAdd") return "ui-bigger";
    if (e.key === "-" || e.code === "Minus" || e.code === "NumpadSubtract") return "ui-smaller";
    if (e.key === "0" || e.code === "Digit0" || e.code === "Numpad0") return "ui-normal";
    return null;
  }
  if (e.altKey && !ctrl && !e.shiftKey && !typing(e)) {
    if (e.key === "ArrowRight") return "back";
    if (e.key === "ArrowLeft") return "forward";
    return null;
  }
  if (!ctrl && !e.altKey && e.key === "/" && !typing(e)) return "search";
  return null;
}

/** The letters that, with Ctrl, are WebView2's own: its find bar (F, G), a reload that loses the person's place (R),
 *  Edge's downloads, history, favourites and new windows (J, H, D, N, T), its files (O, S) and the page's source (U).
 *  Ctrl+P is left to it: the hadith is printed by it, as by the reader's button. */
const WEBVIEW_LETTERS = ["f", "g", "r", "j", "h", "d", "n", "t", "o", "s", "u"];

/** Its keys alone, with Ctrl or Shift or neither: find (F3), reload (F5), caret browsing (F7), and the keyboards' own
 *  browser keys. */
const WEBVIEW_KEYS = ["F3", "F5", "F7", "BrowserBack", "BrowserForward", "BrowserRefresh", "BrowserSearch", "BrowserHome"];

/** Whether a key pressed is the webview's own and not the program's: on Windows it opened Edge's English find bar or
 *  downloads, reloaded the page, or stepped in the webview's own history, which is not the tabs' (Alt+← in a box typed
 *  in, where it is no shortcut of ours). App.vue takes them from it. A Mac's web view has none of them: there they are the
 *  menu's (Cmd+H hides the program) and the text's (Option+← goes a word on). */
export function isWebviewKey(e: KeyboardEvent): boolean {
  if (MAC) return false;
  if (WEBVIEW_KEYS.includes(e.key)) return true;
  if (e.altKey && !e.ctrlKey && !e.metaKey) return e.key === "ArrowLeft" || e.key === "ArrowRight";
  // AltGr is Ctrl+Alt, and types
  return (e.ctrlKey || e.metaKey) && !e.altKey && WEBVIEW_LETTERS.some((l) => letter(e, l));
}
