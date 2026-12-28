/// <reference types="node" />
// The themes' colours as style.css has them: every text legible on every ground it can stand on (WCAG 2.2: 4.5:1), the
// edges and signs of the calm theme too (3:1), its grades' dots as easily told apart as in the dark theme, also by an eye
// that takes red for green, and no colour of the calm theme left to the light theme's. The three older themes have pairs under 4.5:1,
// written here with what they measure, so that a later change of a colour can only better them. What is really on what
// ground is read in the window by e2e/shell/ui/calm-theme-ui.robot.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { THEMES } from "./prefs";

const css = readFileSync("src/style.css", "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
type Tokens = Record<string, string>;

/** The tokens a `:root` block sets itself, for the light theme the first of the file. */
function own(theme: string): Tokens {
  const selector = theme === "light" ? ":root" : `:root[data-theme="${theme}"]`;
  const from = css.indexOf(`${selector} {`);
  expect(from, theme).toBeGreaterThan(-1);
  const block = css.slice(from, css.indexOf("}", from));
  return Object.fromEntries([...block.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1] as string, (m[2] as string).trim()]));
}

function all(theme: string): Tokens {
  const t: Tokens = { ...own("light"), ...own(theme) };
  for (const [name, value] of Object.entries(t)) {
    const other = /^var\(--([\w-]+)\)$/.exec(value)?.[1];
    if (other !== undefined) t[name] = t[other] ?? value;
  }
  return t;
}

type Rgb = [number, number, number];
/** A colour in linear light. */
function linear(hex: string): Rgb {
  expect(hex).toMatch(/^#[0-9a-f]{6}(fd)?$/);
  return [1, 3, 5].map((i) => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  }) as Rgb;
}
const luminance = ([r, g, b]: Rgb): number => 0.2126 * r + 0.7152 * g + 0.0722 * b;
function contrast(a: string, b: string): number {
  const [x, y] = [luminance(linear(a)), luminance(linear(b))];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}
/** How far apart two colours look: their distance in OKLab, as seen by an eye (Machado et al. 2009). */
const EYES: Record<string, Rgb[]> = {
  usual: [[1, 0, 0], [0, 1, 0], [0, 0, 1]],
  "without red (protan)": [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
  "without green (deutan)": [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]],
};
function oklab(hex: string, eye: Rgb[]): Rgb {
  const c = linear(hex);
  const [r, g, b] = eye.map((m) => Math.max(0, m[0] * c[0] + m[1] * c[1] + m[2] * c[2])) as Rgb;
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [
    0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
  ];
}
const apart = (a: string, b: string, eye: Rgb[]): number => {
  const [x, y] = [oklab(a, eye), oklab(b, eye)];
  return Math.hypot(x[0] - y[0], x[1] - y[1], x[2] - y[2]);
};

const TEXTS = ["text", "text-2", "muted", "accent", "formula", "good", "warn", "bad"];
const GROUNDS = ["bg", "surface", "surface-2", "reader-bg", "matn-bg", "accent-soft", "mark", "passage-bg", "selection"];
/** What the older themes have under 4.5:1. */
const KNOWN: Record<string, Record<string, number>> = {
  light: {
    "muted on surface-2": 4.24, "muted on accent-soft": 4.17, "muted on mark": 4.02, "muted on passage-bg": 4.16, "muted on selection": 4.17,
    "accent on mark": 4.39, "formula on mark": 4.35,
    "good on surface-2": 4.25, "good on accent-soft": 4.17, "good on mark": 4.03, "good on passage-bg": 4.17, "good on selection": 4.17,
    "warn on surface-2": 4.25, "warn on accent-soft": 4.18, "warn on mark": 4.03, "warn on passage-bg": 4.18, "warn on selection": 4.18,
  },
  dark: {
    "muted on mark": 3.22, "formula on mark": 4.06, "bad on accent-soft": 4.48, "bad on mark": 3.12, "bad on selection": 4.48,
    "on-bad on bad": 2.77,
  },
  sepia: {
    "muted on bg": 4.22, "muted on surface-2": 3.92, "muted on matn-bg": 4.08, "muted on accent-soft": 3.85, "muted on mark": 3.74,
    "muted on passage-bg": 4.05, "muted on selection": 3.85,
    "accent on surface-2": 4.42, "accent on accent-soft": 4.34, "accent on mark": 4.22, "accent on selection": 4.34, "formula on mark": 4.43,
    "good on bg": 4.04, "good on surface": 4.45, "good on surface-2": 3.75, "good on reader-bg": 4.3, "good on matn-bg": 3.9,
    "good on accent-soft": 3.68, "good on mark": 3.58, "good on passage-bg": 3.87, "good on selection": 3.68,
    "warn on bg": 4.05, "warn on surface": 4.46, "warn on surface-2": 3.75, "warn on reader-bg": 4.31, "warn on matn-bg": 3.9,
    "warn on accent-soft": 3.69, "warn on mark": 3.59, "warn on passage-bg": 3.88, "warn on selection": 3.69,
  },
};

describe("the colours of the themes", () => {
  const themes = THEMES.map((t) => t.value).filter((t) => t !== "auto");

  it.each(themes)("%s: every text is legible on every ground", (theme) => {
    const t = all(theme);
    const pairs = [...TEXTS.flatMap((text) => GROUNDS.map((ground) => [text, ground])), ["accent-text", "accent"], ["on-bad", "bad"]];
    const faults = pairs.flatMap(([text, ground]) => {
      const is = contrast(t[text as string] as string, t[ground as string] as string);
      const least = KNOWN[theme]?.[`${text} on ${ground}`] ?? 4.5;
      return is < least - 0.005 ? [`${text} on ${ground}: ${is.toFixed(2)}, at least ${least}`] : [];
    });
    expect(faults).toEqual([]);
  });

  it("calm: every colour is its own, none left to the light theme's", () => {
    const colours = Object.entries(own("light")).filter(([, v]) => /#|rgb|var\(--(border|accent-soft)\)/.test(v)).map(([name]) => name);
    expect(colours.filter((name) => name !== "shadow" && !(name in own("calm")))).toEqual([]);
    expect(css).toMatch(/:root\[data-theme="calm"\] \{[^}]*color-scheme: dark;/);
  });

  it("calm: quieter than the dark theme: its page is no blacker, its text no whiter, and comfortably apart", () => {
    const [calm, dark] = [all("calm"), all("dark")];
    const light = (hex: string | undefined): number => luminance(linear(hex as string));
    expect(light(calm["reader-bg"])).toBeGreaterThan(light(dark["reader-bg"]));
    expect(light(calm.text)).toBeLessThan(light(dark.text));
    const page = contrast(calm.text as string, calm["reader-bg"] as string);
    expect(page).toBeGreaterThan(10);
    expect(page).toBeLessThan(12);
  });

  it("calm: edges and signs are seen on the grounds they stand on", () => {
    const t = all("calm");
    for (const ground of ["bg", "surface", "surface-2", "reader-bg"]) {
      for (const sign of ["edge", "accent", "tree-ray", "tree-glow", "g-companion", "g-thiqa", "g-saduq", "g-lesser", "g-majhul", "g-weak"]) {
        expect(contrast(t[sign] as string, t[ground] as string), `${sign} on ${ground}`).toBeGreaterThanOrEqual(3);
      }
    }
    expect(contrast(t.knob as string, t.edge as string)).toBeGreaterThanOrEqual(3);
    expect(contrast(t.knob as string, t.accent as string)).toBeGreaterThanOrEqual(3);
    expect(contrast(t["passage-line"] as string, t["passage-bg"] as string)).toBeGreaterThanOrEqual(3);
    expect(contrast(t.text as string, t["g-none"] as string)).toBeGreaterThanOrEqual(4.5);
  });

  it.each(Object.keys(EYES))("calm: the grades' dots are as easily told apart as in the dark theme, by an eye %s", (eye) => {
    const dots = ["companion", "thiqa", "saduq", "lesser", "majhul", "weak", "rejected"].map((g) => `g-${g}`);
    const [calm, dark] = [all("calm"), all("dark")];
    const between = (t: Tokens, a: string, b: string): number => apart(t[a] as string, t[b] as string, EYES[eye] as Rgb[]);
    const pairs = dots.flatMap((a, i) => dots.slice(i + 1).map((b) => [a, b] as const));
    const nearest = (t: Tokens): number => Math.min(...pairs.map(([a, b]) => between(t, a, b)));
    // the two that are the nearest are no nearer, and none has lost more than an eighth of its distance
    expect(nearest(calm)).toBeGreaterThanOrEqual(nearest(dark));
    for (const [a, b] of pairs) expect(between(calm, a, b) / between(dark, a, b), `${a}, ${b}`).toBeGreaterThan(0.865);
    // the black dot is apart from the ground by its ring
    for (const ground of ["surface", "bg", "reader-bg"]) {
      for (const a of dots) expect(between(calm, a, ground), `${a} on ${ground}`).toBeGreaterThanOrEqual(Math.min(0.2, between(dark, a, ground)));
    }
  });

  it("are the light theme's on paper, for both dark themes", () => {
    const screen = css.indexOf("@media screen {");
    let depth = 0;
    let end = css.indexOf("{", screen);
    do depth += css[end] === "{" ? 1 : css[end] === "}" ? -1 : 0;
    while (depth > 0 && ++end < css.length);
    for (const theme of ["dark", "calm"]) {
      const at = [...css.matchAll(new RegExp(`\\[data-theme="${theme}"\\]`, "g"))].map((m) => m.index);
      expect(at.length, theme).toBe(1);
      expect(at[0]).toBeGreaterThan(screen);
      expect(at[0]).toBeLessThan(end);
    }
  });
});
