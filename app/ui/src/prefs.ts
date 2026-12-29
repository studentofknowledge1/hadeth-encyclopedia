// The reader's preferences: theme, font and size of the text, size of the interface. Kept in the webview's storage (a
// convenience, not data).
import { reactive, watch } from "vue";
import { FONTS, type TextFont } from "./fonts";

/** The themes, from the lightest to the darkest, as the settings list them and the top bar's button goes through them.
 *  "calm" is the warm dark for long reading; "auto", the system's choice, is the light or the dark. */
export const THEMES = [
  { value: "auto", icon: "pi-desktop", label: "حسب النظام" },
  { value: "light", icon: "pi-sun", label: "فاتح" },
  { value: "sepia", icon: "pi-book", label: "ورقي" },
  { value: "calm", icon: "pi-lightbulb", label: "داكن هادئ" },
  { value: "dark", icon: "pi-moon", label: "داكن" },
] as const;
export type Theme = (typeof THEMES)[number]["value"];
/** The side menu (nav.ts): folded to its icons once the person starts working ("auto"), or folded from the start ("rail")
 *  as its toggle last left it; an "open" kept by an older version is read as "auto". */
export type NavChoice = "auto" | "rail";
/** The Arabic digits ٠١٢٣ (what the reader always sees) or the Latin 0123: a test hook, not a setting. The test suites
 * store `talib.test.digits = "latin"` (a key of its own) to compare the screens' numbers with talib-cli's. A `digits`
 * kept in the preferences from when it was a setting is ignored: the reader sees the Arabic digits. */
export type Digits = "arabic" | "latin";

const KEY = "talib.prefs";
export const TEST_DIGITS = "talib.test.digits";

interface Prefs {
  theme: Theme;
  digits: Digits;
  /** The text size of the hadith in px. */
  textSize: number;
  /** The font of the books' text. */
  textFont: TextFont;
  /** The size of everything but the hadith's text, in percent of the normal (`UI_SCALE`): menus, tabs, lists, cards,
   *  dialogs, the chain tree's names. The root's font size (style.css): the sizes are in rem. */
  uiScale: number;
  nav: NavChoice;
  /** The note over the chain tree on a phone (ChainTreeScreen.vue) was closed: it stays so. */
  treeNoteClosed: boolean;
}

/** The interface's sizes, in percent: a tenth at a time (Ctrl+= and Ctrl+-), Ctrl+0 the normal. */
export const UI_SCALE = { min: 80, max: 150, step: 10, normal: 100 } as const;

function uiScaleOf(v: unknown): number {
  return typeof v === "number" && Number.isInteger(v) && v >= UI_SCALE.min && v <= UI_SCALE.max ? v : UI_SCALE.normal;
}

function stored(): Partial<Prefs> {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Prefs>;
  } catch {
    return {};
  }
}

/** The number of the fonts' list the choice was made from. Every change of a preference keeps them all, so a font kept
 *  before 0.8.0 (no number) can be Amiri only because it was the default: it is then the default of now. */
const FONT_LIST = 2;

function textFontOf({ textFont, fontList }: Partial<Prefs> & { fontList?: number }): TextFont {
  const offered = FONTS.includes(textFont as TextFont) && !(textFont === "Amiri" && fontList === undefined);
  return offered ? (textFont as TextFont) : FONTS[0];
}

function testDigits(): Digits {
  try {
    return localStorage.getItem(TEST_DIGITS) === "latin" ? "latin" : "arabic";
  } catch {
    return "arabic";
  }
}

/** What is kept, each the default when it is missing or unknown. */
function readPrefs(): Prefs {
  const saved = stored();
  return {
    // one this version does not know (kept by a later one) is the system's
    theme: THEMES.find((t) => t.value === saved.theme)?.value ?? "auto",
    digits: testDigits(),
    textSize: typeof saved.textSize === "number" ? saved.textSize : 28,
    textFont: textFontOf(saved),
    uiScale: uiScaleOf(saved.uiScale),
    nav: saved.nav === "rail" ? "rail" : "auto",
    treeNoteClosed: saved.treeNoteClosed === true,
  };
}

export const prefs = reactive<Prefs>(readPrefs());

/** Reads what is kept again (a backup restored: backup.ts). */
export function loadPrefs(): void {
  Object.assign(prefs, readPrefs());
}

/** The interface a step bigger (1), smaller (-1), or back to its normal size (0), within its range. */
export function scaleUi(by: 1 | -1 | 0): void {
  const next = by === 0 ? UI_SCALE.normal : prefs.uiScale + by * UI_SCALE.step;
  prefs.uiScale = Math.min(UI_SCALE.max, Math.max(UI_SCALE.min, next));
}

const ARABIC = "٠١٢٣٤٥٦٧٨٩";

/** Digits of a text or number in the Arabic ٠١٢٣ (the Latin 0123 only under the test hook, see `Digits`). */
export function ar(value: string | number | null | undefined): string {
  if (value === null || value === undefined) return "";
  const s = String(value);
  return prefs.digits === "arabic" ? s.replace(/\d/g, (d) => ARABIC[Number(d)] ?? d) : s;
}

/** Digits as typed (the Arabic ٠١٢٣, the Persian ۰۱۲۳ too) as the Latin 0123 the numbers are stored with, trimmed. */
export function latin(value: string): string {
  return value.replace(/[٠-٩۰-۹]/g, (d) => String(d.charCodeAt(0) & 0xf)).trim();
}

/** A count with the thousands separator of its digits. */
export function num(value: number | null | undefined): string {
  if (value === null || value === undefined) return "";
  const grouped = Math.trunc(value)
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/g, prefs.digits === "arabic" ? "٬" : ",");
  return ar(grouped);
}

/** The bytes of a disk's room, as Windows and the installer count them (1024 at each step): gigabytes to a tenth, less
 * than one in whole megabytes. Up for what is needed, down for what there is: the two never read as enough. */
export function room(bytes: number, round: "up" | "down"): string {
  const whole = round === "up" ? Math.ceil : Math.floor;
  const mb = whole(bytes / 2 ** 20);
  if (mb < 1024) return `${num(mb)} ميغابايت`;
  const tenths = whole((bytes * 10) / 2 ** 30);
  const point = prefs.digits === "arabic" ? "٫" : ".";
  return `${num(Math.trunc(tenths / 10))}${tenths % 10 ? point + ar(tenths % 10) : ""} جيغابايت`;
}

/** The theme that is shown now (`auto` follows the system). */
export function shownTheme(): Exclude<Theme, "auto"> {
  if (prefs.theme !== "auto") return prefs.theme;
  try {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  } catch {
    return "light";
  }
}

export function applyTheme(): void {
  document.documentElement.dataset.theme = shownTheme();
  document.documentElement.style.setProperty("--reader-size", `${prefs.textSize}px`);
  document.documentElement.style.setProperty("--ui-scale", String(prefs.uiScale / 100));
  document.documentElement.style.setProperty("--arabic", `"${prefs.textFont}"`);
}

export function startPrefs(): void {
  applyTheme();
  watch(prefs, () => {
    applyTheme();
    try {
      localStorage.setItem(KEY, JSON.stringify({ ...prefs, digits: undefined, fontList: FONT_LIST }));
    } catch {
      /* the storage may be blocked: the choice then lasts until the app closes */
    }
  });
  try {
    window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", applyTheme);
  } catch {
    /* no system theme to follow */
  }
}
