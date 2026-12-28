/// <reference types="node" />
// Every character the window draws in the books' text is in a bundled font, none left to the system's fonts, which
// differ from machine to machine: where a system font has a word's last letter, its mark and a character the chosen
// font lacks, WebKit draws those in it, cut from the word; where none has it, a box. Read from the font files the app
// ships and the font list of style.css, checked against every character of the data (src/fonts/characters.txt, kept
// complete by crates/talib-core/tests/characters_real.rs) and the joiner of src/text.ts.
import { readdirSync, readFileSync } from "node:fs";
import { inflateSync } from "node:zlib";
import { describe, expect, it } from "vitest";
import { FONTS } from "./fonts";
import { JOINER, onLine } from "./text";

/** The code points a TrueType or WOFF font's cmap maps to a glyph (formats 4 and 12, Unicode subtables). */
function cmap(font: Buffer): Set<number> {
  const tables = new Map<string, Buffer>();
  if (font.toString("latin1", 0, 4) === "wOFF") {
    for (let i = 0, n = font.readUInt16BE(12); i < n; i++) {
      const at = 44 + i * 20;
      const [offset, comp, orig] = [font.readUInt32BE(at + 4), font.readUInt32BE(at + 8), font.readUInt32BE(at + 12)];
      const data = font.subarray(offset, offset + comp);
      tables.set(font.toString("latin1", at, at + 4), comp < orig ? inflateSync(data) : data);
    }
  } else {
    for (let i = 0, n = font.readUInt16BE(4); i < n; i++) {
      const at = 12 + i * 16;
      const [offset, length] = [font.readUInt32BE(at + 8), font.readUInt32BE(at + 12)];
      tables.set(font.toString("latin1", at, at + 4), font.subarray(offset, offset + length));
    }
  }
  const t = tables.get("cmap") as Buffer;
  const out = new Set<number>();
  for (let i = 0, n = t.readUInt16BE(2); i < n; i++) {
    const [platform, encoding, offset] = [t.readUInt16BE(4 + i * 8), t.readUInt16BE(6 + i * 8), t.readUInt32BE(8 + i * 8)];
    if (!(platform === 0 || (platform === 3 && (encoding === 1 || encoding === 10)))) continue;
    const s = t.subarray(offset);
    if (s.readUInt16BE(0) === 4) {
      const segs = s.readUInt16BE(6) / 2;
      const [ends, starts, deltas, ranges] = [14, 16 + segs * 2, 16 + segs * 4, 16 + segs * 6];
      for (let k = 0; k < segs; k++) {
        const [end, start, delta, range] = [
          s.readUInt16BE(ends + k * 2),
          s.readUInt16BE(starts + k * 2),
          s.readInt16BE(deltas + k * 2),
          s.readUInt16BE(ranges + k * 2),
        ];
        for (let c = start; c <= end && c !== 0xffff; c++) {
          const g = range ? s.readUInt16BE(ranges + k * 2 + range + (c - start) * 2) : c;
          if (range && !g) continue;
          if ((g + delta) & 0xffff) out.add(c);
        }
      }
    } else if (s.readUInt16BE(0) === 12) {
      for (let k = 0, n = s.readUInt32BE(12); k < n; k++) {
        const [start, end, glyph] = [s.readUInt32BE(16 + k * 12), s.readUInt32BE(20 + k * 12), s.readUInt32BE(24 + k * 12)];
        for (let c = start; c <= end; c++) if (glyph + c - start) out.add(c);
      }
    }
  }
  return out;
}

/** A bundled @fontsource font's code points for one weight: the files src/fonts.ts loads, each face within its range. */
function fontsource(family: string, weight: number): Set<number> {
  const pkg = family.toLowerCase().replace(/ /g, "-");
  const dir = `node_modules/@fontsource/${pkg}`;
  const loaded = readFileSync("src/fonts.ts", "utf8");
  const out = new Set<number>();
  // the weight's file (every subset, each in its unicode-range) or a subset's own file
  for (const file of [`${weight}.css`, `arabic-${weight}.css`, `latin-${weight}.css`]) {
    if (!loaded.includes(`@fontsource/${pkg}/${file}"`)) continue;
    const css = readFileSync(`${dir}/${file}`, "utf8");
    for (const face of css.matchAll(/@font-face\s*{([^}]*)}/g)) {
      const body = face[1] as string;
      const file = (body.match(/url\(\.\/files\/([^)]+)\.woff2\)/) as RegExpMatchArray)[1];
      // a subset's own file has no unicode-range: all of it counts
      const ranges = (body.match(/unicode-range:\s*([^;]+);/)?.[1] ?? "U+0-10FFFF")
        .split(",")
        .map((r) => r.trim().slice(2).split("-").map((h) => parseInt(h, 16)));
      for (const c of cmap(readFileSync(`${dir}/files/${file}.woff`))) {
        if (ranges.some(([a, b = a]) => (a as number) <= c && c <= (b as number))) out.add(c);
      }
    }
  }
  return out;
}

/** The files of src/fonts/bundled.css: each family's file by the weights its rule gives it. */
const ours = Array.from(readFileSync("src/fonts/bundled.css", "utf8").matchAll(/@font-face\s*{([^}]*)}/g), ([, body = ""]) => ({
  family: (body.match(/font-family:\s*"([^"]+)"/) as RegExpMatchArray)[1] as string,
  weights: (body.match(/font-weight:\s*([\d ]+);/) as RegExpMatchArray)[1]?.split(" ").map(Number) as number[],
  chars: cmap(readFileSync(`src/fonts/${(body.match(/url\("\.\/([^"]+)"\)/) as RegExpMatchArray)[1]}`)),
}));
function covered(family: string, weight: number): Set<number> {
  const file = ours.find((f) => f.family === family && weight >= Math.min(...f.weights) && weight <= Math.max(...f.weights));
  return file?.chars ?? fontsource(family, weight);
}
const covers: Record<string, Record<400 | 700, Set<number>>> = Object.fromEntries(
  FONTS.map((f) => [f, { 400: covered(f, 400), 700: covered(f, 700) }]),
);

/** style.css's font list for the books' text, var(--arabic) being the chosen font. */
const families = (readFileSync("src/style.css", "utf8").match(/--text-font:\s*([^;]+);/) as RegExpMatchArray)[1]
  .split(",")
  .map((f) => f.trim().replace(/^"|"$/g, ""));

/** Every character of the data as the screen draws it (src/text.ts leaves the direction marks out), with the first
 * place it is found. */
const data = new Map(
  readFileSync("src/fonts/characters.txt", "utf8")
    .split("\n")
    .filter((l) => l.startsWith("U+"))
    .map((l) => {
      const [hex, , ...at] = l.split(" ");
      return [String.fromCodePoint(parseInt((hex as string).slice(2), 16)), at.join(" ")] as const;
    })
    .filter(([ch]) => onLine(ch) !== ""),
);

/** Every character the app's own words are written with (a screen's file, the quoted texts of a module, their comments
 * left out), but the arrows: they are only in the names of keys in the titles, which the system draws. */
const own = new Map(
  (readdirSync("src", { recursive: true }) as string[])
    .filter((f) => /\.(vue|ts)$/.test(f) && !/\.spec\.ts$|openapi\.ts$|samples\.ts$/.test(f))
    .flatMap((f) => {
      const text = readFileSync(`src/${f}`, "utf8").replace(/\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->|(^|\s)\/\/.*$/gm, " ");
      const words = f.endsWith(".vue") ? text : Array.from(text.matchAll(/"[^"\n]*"|`[^`]*`/g), ([w]) => w).join(" ");
      return Array.from(words.matchAll(/[^\u0000-\u007f\u200e\u200f\u2190-\u2193]/gu), ([ch]) => [ch, f] as const);
    }),
);

const hex = (ch: string) => `U+${(ch.codePointAt(0) as number).toString(16).toUpperCase().padStart(4, "0")}`;
/** A mark or a format character, or a letter that joins: drawn in another font than its word's, it is cut from it. */
const inWord = (ch: string) => /[\p{M}\p{Cf}ؠ-يٮ-ۓە]/u.test(ch);

/** What a font of the list lacks: in-word characters the chosen font must have, the others some font of the list. */
function lacking(chars: Map<string, string>): string[] {
  const out: string[] = [];
  for (const font of FONTS) {
    for (const weight of [400, 700] as const) {
      const list = families.map((f) => (f === "var(--arabic)" ? font : f));
      for (const [ch, where] of chars) {
        const c = ch.codePointAt(0) as number;
        if (inWord(ch) && !covers[font]?.[weight].has(c)) out.push(`${font} ${weight} lacks ${hex(ch)} (${where})`);
        else if (!list.some((f) => covers[f]?.[weight].has(c))) out.push(`${list.join(", ")} ${weight}: none has ${hex(ch)} (${where})`);
      }
    }
  }
  return out;
}

describe("the bundled fonts", () => {
  it("draw the books' text in the chosen font, then bundled fonts only", () => {
    expect(families[0]).toBe("var(--arabic)");
    for (const f of families.slice(1)) expect(FONTS as readonly string[]).toContain(f);
  });

  it("each have the joiner drawn after a word-final mark", () => {
    for (const font of FONTS) {
      for (const w of [400, 700] as const) expect(covers[font]?.[w].has(JOINER.codePointAt(0) as number), `${font} ${w}`).toBe(true);
    }
  });

  it("draw every character of the data", () => {
    expect(data.size).toBeGreaterThan(50);
    expect(lacking(data)).toEqual([]);
  });

  it("draw every character of the app's own words", () => {
    expect(own.size).toBeGreaterThan(50);
    expect(lacking(own)).toEqual([]);
  });
});
