"""Where WebKit draws Arabic words: on their line's baseline or off it.

WebKit draws a whole word moved by the vertical offset of its last character, so a word ending in a haraka can be drawn
above or below its line while the layout says it is on it (the cure is an invisible U+200C after a
word-final mark, src/text.ts). The layout cannot tell, so the words are found where they are drawn: on a screenshot, each
Arabic word's ink, row by row, is laid on the same word drawn on a canvas on a known baseline; the shift that fits best is
where its baseline is drawn. On one line the words must agree.

    Baseline Spread    css:.text.reading    →    {"px": widest gap in CSS px on one line, "words": the two, "lines": n,
                                                  "final": the measured words that end in a haraka,
                                                  "lam": those that end in لا, a mark on its lam}
"""

from pathlib import Path

from robot.libraries.BuiltIn import BuiltIn

_WORDS = r"""
const [selector] = arguments;
const out = [];
for (const root of document.querySelectorAll(selector)) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const t = walker.currentNode;
    const cs = getComputedStyle(t.parentElement);
    const font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
    for (const m of t.data.matchAll(/\S+/g)) {
      // an Arabic word of three letters or more, or لَا, with the joiner after a final mark when there is one
      const letters = m[0].replace(/[\p{M}\u200c]/gu, "");
      if (!/^[ء-ي\p{M}]{3,}\u200c?$/u.test(m[0]) || (letters.length < 3 && letters !== "لا")) continue;
      const r = document.createRange();
      r.setStart(t, m.index);
      r.setEnd(t, m.index + m[0].replace(/\u200c$/, "").length);
      const rects = r.getClientRects();
      const q = rects[0];
      if (rects.length !== 1 || q.bottom < 0 || q.top > innerHeight || q.left < 0 || q.right > innerWidth) continue;
      out.push({ word: m[0], x: q.left, y: q.top, w: q.width, h: q.height, font });
    }
  }
}
return out;
"""

_SPREAD = r"""
const [png, words, done] = arguments;
const img = new Image();
img.onload = () => {
  const k = img.width / innerWidth;
  const c = document.createElement("canvas");
  c.width = img.width;
  c.height = img.height;
  const g = c.getContext("2d", { willReadFrequently: true });
  g.drawImage(img, 0, 0);
  const data = g.getImageData(0, 0, c.width, c.height).data;
  // dark ink of any hue but saturated ones (marks drawn in colour are left out)
  const profile = (d, width, x0, x1, y0, y1, dark) => {
    const p = [];
    for (let y = y0; y < y1; y++) {
      let n = 0;
      for (let x = x0; x < x1; x++) {
        const i = (y * width + x) * 4;
        const sum = d[i] + d[i + 1] + d[i + 2];
        if (Math.abs(d[i] - d[i + 2]) < 60 && (dark ? sum < 3 * 110 : sum > 3 * 150)) n++;
      }
      p.push(n);
    }
    return p;
  };
  // the page's ground: dark ink on a light ground, or light on dark
  const bg = getComputedStyle(document.body).backgroundColor.match(/\d+/g).slice(0, 3).map(Number);
  const darkInk = bg[0] + bg[1] + bg[2] > 3 * 128;
  const probe = document.createElement("canvas");
  const pg = probe.getContext("2d", { willReadFrequently: true });
  const lines = new Map();
  for (const w of words) {
    const [x0, x1, top] = [Math.round(w.x * k), Math.round((w.x + w.w) * k), Math.round(w.y * k)];
    const page = profile(data, c.width, x0, x1, top, Math.min(c.height, Math.round((w.y + w.h) * k)), darkInk);
    probe.width = Math.max(1, x1 - x0);
    probe.height = 2 * page.length;
    pg.fillStyle = "#fff";
    pg.fillRect(0, 0, probe.width, probe.height);
    pg.font = w.font.replace(/[\d.]+px/, (px) => `${parseFloat(px) * k}px`);
    pg.direction = "rtl";
    pg.textAlign = "right";
    pg.fillStyle = "#000";
    // the probe always ends in the joiner, which keeps a word on its baseline
    pg.fillText(w.word.replace(/\u200c?$/, "\u200c"), probe.width, page.length);
    const own = profile(pg.getImageData(0, 0, probe.width, probe.height).data, probe.width, 0, probe.width, 0, probe.height, true);
    // the shift at which the two differ least, row by row (the largest overlap alone took the wrong strokes of a short
    // word with a shadda, إِلَّا, for its foot)
    let best = Infinity;
    let shift = 0;
    for (let s = 0; s <= page.length; s++) {
      let apart = 0;
      for (let y = 0; y < own.length; y++) apart += Math.abs((page[y - s] ?? 0) - own[y]);
      if (apart < best) [best, shift] = [apart, s];
    }
    const base = (top + page.length - shift) / k;
    const key = Math.round(w.y);
    if (!lines.has(key)) lines.set(key, []);
    lines.get(key).push({ word: w.word, base });
  }
  const final = words.filter((w) => /\p{M}\u200c?$/u.test(w.word)).map((w) => w.word);
  // the measured words that end in لا, its lam with a mark: a font can draw the two as one glyph, the mark after it
  const lam = words.filter((w) => /ل\p{M}+[اأإآ]\u200c?$/u.test(w.word)).map((w) => w.word);
  let worst = { px: 0, words: "", lines: 0, final, lam };
  for (const l of lines.values()) {
    if (l.length < 2) continue;
    worst.lines++;
    const lo = l.reduce((a, b) => (a.base < b.base ? a : b));
    const hi = l.reduce((a, b) => (a.base > b.base ? a : b));
    if (hi.base - lo.base > worst.px) worst = { ...worst, px: hi.base - lo.base, words: `${hi.word} below ${lo.word}` };
  }
  done(worst);
};
img.src = `data:image/png;base64,${png}`;
"""


def baseline_spread_of(driver, selector: str) -> dict:
    """The measure on a Selenium driver (also used outside Robot)."""
    words = driver.execute_script(_WORDS, selector)
    png = driver.get_screenshot_as_base64()
    driver.set_script_timeout(60)
    return driver.execute_async_script(_SPREAD, png, words)


_PLAIN_INK = """
const s = document.createElement("style");
s.textContent = `.text.reading, .text.reading * { color: #000 !important; background: transparent !important;
  text-decoration: none !important; border: none !important; padding: 0 !important; font-weight: 400 !important }
  .text.reading * { font-size: inherit !important } body, .page { background: #fff !important }`;
document.head.append(s);
"""

_USE_FONT = """
const [font, done] = arguments;
const p = JSON.parse(localStorage.getItem("talib.prefs") ?? "{}");
p.textFont = font;
p.fontList = 2; // chosen from the fonts of now (app/ui/src/prefs.ts)
localStorage.setItem("talib.prefs", JSON.stringify(p));
document.documentElement.style.setProperty("--arabic", `"${font}"`);
document.fonts.load(`30px "${font}"`, "اللهُ").then(() => document.fonts.ready).then(() => done());
"""

_WIDTHS = """
return arguments[0].map((w) => {
  const s = document.createElement("span");
  s.dir = "rtl";
  s.style.fontFamily = "var(--text-font)";
  s.style.fontSize = "48px";
  document.body.append(s);
  s.textContent = w;
  const plain = s.getBoundingClientRect().width;
  s.textContent = w + "\u200c";
  const joined = s.getBoundingClientRect().width;
  s.remove();
  return { word: w, plain, joined };
});
"""


# The characters no font of `fonts` has a glyph for: each is drawn with those fonts and then another bundled one after
# them, and with the system's after them; what the fonts have is the same drawing every time. A mark is drawn on a kashida.
_LACKING = r"""
const [fonts, others, chars, weight, done] = arguments;
const c = document.createElement("canvas");
c.width = 260;
c.height = 160;
const g = c.getContext("2d", { willReadFrequently: true });
const list = (last) => [...fonts, last].map((f) => (f === "monospace" ? f : `"${f}"`)).join(", ");
const drawn = (text, family) => {
  g.fillStyle = "#fff";
  g.fillRect(0, 0, c.width, c.height);
  g.fillStyle = "#000";
  g.direction = "rtl";
  g.textAlign = "right";
  g.font = `${weight} 60px ${family}`;
  g.fillText(text, 200, 100);
  return g.measureText(text).width + " " + g.getImageData(0, 0, c.width, c.height).data.filter((_, i) => i % 4 === 0).join();
};
const all = chars.join("");
Promise.all([...fonts, ...others].map((f) => document.fonts.load(`${weight} 60px "${f}"`, all))).then(() => {
  const out = [];
  for (const ch of chars) {
    const text = /\p{M}/u.test(ch) ? `ـ${ch}` : ch;
    const own = drawn(text, list("monospace"));
    if (others.some((f) => drawn(text, list(f)) !== own)) out.push(ch);
  }
  done(out);
}, (e) => done([String(e)]));
"""


class Baseline:
    ROBOT_LIBRARY_SCOPE = "GLOBAL"

    @property
    def _driver(self):
        return BuiltIn().get_library_instance("SeleniumLibrary").driver

    def use_font(self, font: str) -> None:
        """The font of the books' text, as the settings set it, loaded before anything is measured."""
        self._driver.set_script_timeout(30)
        self._driver.execute_async_script(_USE_FONT, font)

    def fonts_offered(self) -> list:
        """The fonts the settings screen (shown) offers, each by the face its button is drawn in."""
        return self._driver.execute_script(
            "return Array.from(document.querySelectorAll('[data-robotframework-id^=\"settings-font-\"]'),"
            " (b) => getComputedStyle(b).fontFamily.replace(/[\"']/g, ''))"
        )

    def characters_of_the_data(self) -> list:
        """Every character of the books' text that is drawn (app/ui/src/fonts/characters.txt; text.ts leaves the
        direction marks out), and those of the app's own words: both sets of digits, a verse's brackets, ﷺ."""
        text = (Path(__file__).parents[2] / "app/ui/src/fonts/characters.txt").read_text(encoding="utf-8")
        chars = [chr(int(line.split(" ")[0][2:], 16)) for line in text.splitlines() if line.startswith("U+")]
        return [c for c in chars if c not in "\u200c\u200d\u200e\u200f"] + list("0123456789٠١٢٣٤٥٦٧٨٩٪٬()[].:﴿﴾ٰٱﷺ")

    def characters_without_a_glyph(self, fonts: list, others: list, chars: list, weight: int) -> list:
        """Those of `chars` that none of `fonts` (bundled ones, in order) has a glyph for; `others` are other bundled
        fonts, to tell a glyph of the system's font by."""
        self._driver.set_script_timeout(60)
        return self._driver.execute_async_script(_LACKING, fonts, others, chars, weight)

    def use_plain_ink(self) -> None:
        """The reader's text drawn plain black on white: the probe sees dark ink only (the reader colours narrators
        and the words of transmission)."""
        self._driver.execute_script(_PLAIN_INK)

    def widths_with_and_without_joiner(self, *words: str) -> list:
        """Each word's width in the text font at 48 px, as stored and with the joiner after it."""
        return self._driver.execute_script(_WIDTHS, list(words))

    def font_list_of(self, css: str) -> str:
        """The computed font list of the element, its names without quotes, comma and space between them."""
        family = self._driver.execute_script("return getComputedStyle(document.querySelector(arguments[0])).fontFamily", css)
        return ", ".join(f.strip().strip('"').strip("'") for f in family.split(","))

    def baseline_spread(self, selector: str) -> dict:
        """The widest gap, in CSS px, between the drawn baselines of two words on one line of the elements matching the
        CSS selector (only words wholly in the window are measured)."""
        return baseline_spread_of(self._driver, selector)
