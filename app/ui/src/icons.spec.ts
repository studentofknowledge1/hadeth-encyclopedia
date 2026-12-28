/// <reference types="node" />
// Every icon named in the window's code (`pi-…`) is in the icon font installed: a name it lacks is drawn as nothing. The font
// stays at PrimeIcons 7, the last under the MIT licence: from 8 on it needs a licence key, which a GPL program cannot carry.
import { readdirSync, readFileSync } from "node:fs";
import { expect, it } from "vitest";

const CSS = readFileSync("node_modules/primeicons/primeicons.css", "utf8");
const NAMES = new Set(Array.from(CSS.matchAll(/\.(pi-[a-z0-9-]+)(?=[\s:{])/g), (m) => m[1]));

it("draws every icon it names", () => {
  const used = readdirSync("src", { recursive: true, encoding: "utf8" })
    .filter((f) => /\.(vue|ts)$/.test(f) && !f.endsWith(".spec.ts"))
    .flatMap((f) => Array.from(readFileSync(`src/${f}`, "utf8").matchAll(/(?<![\w-])pi-[a-z0-9-]+/g), (m) => `${m[0]} in ${f}`));
  expect(used.length).toBeGreaterThan(100);
  expect(used.filter((u) => !NAMES.has(u.split(" ")[0] as string))).toEqual([]);
});

it("is under the MIT licence", () => {
  expect(readFileSync("node_modules/primeicons/LICENSE", "utf8")).toMatch(/^MIT License/);
});

it("goes into the packages with its licence, as the fonts do", () => {
  // the packages carry what bundle.resources names; the copies in src/fonts are the npm packages' own texts
  const { resources } = (JSON.parse(readFileSync("../src-tauri/tauri.conf.json", "utf8")) as { bundle: { resources: Record<string, string> } }).bundle;
  const fonts = readdirSync("src/fonts").filter((f) => /-(OFL|GPL|MIT)\.txt$/.test(f)).map((f) => `../ui/src/fonts/${f}`);
  expect(fonts).toHaveLength(5);
  expect(Object.keys(resources).sort()).toEqual(["../../LICENSE", ...fonts].sort());
  expect(readFileSync("src/fonts/PrimeIcons-MIT.txt", "utf8")).toBe(readFileSync("node_modules/primeicons/LICENSE", "utf8"));
  expect(readFileSync("src/fonts/Amiri-OFL.txt", "utf8")).toBe(readFileSync("node_modules/@fontsource/amiri/LICENSE", "utf8"));
});
