import vue from "@vitejs/plugin-vue";
import type { Plugin } from "vite";
import { defineConfig } from "vitest/config";

/** WebKit loads WOFF2: the other formats of @fontsource and primeicons (woff, eot, ttf, svg: 1.9 MB of the 3.6 MB of
 * assets) are left out of the build, each `src` keeping its WOFF2 alone. */
function woff2Only(): Plugin {
  return {
    name: "woff2-only",
    enforce: "pre",
    transform(code, id) {
      if (!/\.css$/.test(id) || !/node_modules[\\/](@fontsource|primeicons)/.test(id)) return null;
      const out = code
        .replace(/src:\s*url\([^)]*\.eot[^)]*\)\s*;/g, "")
        .replace(/src:([^;]*);/g, (whole, list: string) => {
          const woff2 = list.split(/,(?![^(]*\))/).filter((s) => /format\(\s*["']woff2["']\s*\)/.test(s));
          return woff2.length > 0 ? `src:${woff2.join(",")};` : whole;
        });
      return { code: out, map: null };
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [woff2Only(), vue()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  test: { environment: "jsdom", setupFiles: ["./src/test-setup.ts"] },
});
