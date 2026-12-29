import { afterEach, describe, expect, it, vi } from "vitest";
import { applyTheme, ar, latin, num, prefs, room, scaleUi, THEMES } from "./prefs";

describe("digits", () => {
  afterEach(() => {
    prefs.digits = "latin";
  });

  it("shows the Arabic digits ٠١٢٣, whatever digits the preferences kept from when they were a setting", async () => {
    localStorage.removeItem("talib.test.digits");
    for (const saved of ["{}", '{"digits":"indic"}', '{"digits":"latin"}']) {
      localStorage.setItem("talib.prefs", saved);
      vi.resetModules();
      expect((await import("./prefs")).prefs.digits).toBe("arabic");
    }
    localStorage.setItem("talib.test.digits", "latin");
    localStorage.setItem("talib.prefs", "{}");
  });

  it("writes the Arabic digits", () => {
    prefs.digits = "arabic";
    expect(ar("جزء 12 صفحة 7")).toBe("جزء ١٢ صفحة ٧");
    expect(ar(null)).toBe("");
  });

  it("groups thousands with the separator of the chosen digits", () => {
    prefs.digits = "arabic";
    expect(num(30087)).toBe("٣٠٬٠٨٧");
    prefs.digits = "latin";
    expect(num(30087)).toBe("30,087");
  });

  it("reads the digits typed, Arabic or Persian, as the Latin ones the numbers are stored with", () => {
    expect(latin(" ١٢٣ ")).toBe("123");
    expect(latin("۴۵")).toBe("45");
    expect(latin("70")).toBe("70");
  });
});

describe("the room on a disk", () => {
  const before = prefs.digits;
  afterEach(() => { prefs.digits = before; });

  it("is in gigabytes to a tenth, or whole megabytes, up for what is needed and down for what there is", () => {
    prefs.digits = "arabic";
    const GB = 2 ** 30;
    expect(room(2 * GB, "up")).toBe("٢ جيغابايت");
    expect(room(2 * GB + 1, "up")).toBe("٢٫١ جيغابايت");
    expect(room(2 * GB - 1, "down")).toBe("١٫٩ جيغابايت");
    expect(room(GB - 1, "up")).toBe("١ جيغابايت");
    expect(room(GB - 1, "down")).toBe("١٬٠٢٣ ميغابايت");
    expect(room(0, "down")).toBe("٠ ميغابايت");
    prefs.digits = "latin";
    expect(room(1_528_102_497, "up")).toBe("1.5 جيغابايت");
  });
});

describe("the note over the chain tree", () => {
  it("stays closed at the next start", async () => {
    for (const [saved, closed] of [["{}", false], ['{"treeNoteClosed":true}', true], ['{"treeNoteClosed":"x"}', false]] as const) {
      localStorage.setItem("talib.prefs", saved);
      vi.resetModules();
      expect((await import("./prefs")).prefs.treeNoteClosed).toBe(closed);
    }
    localStorage.setItem("talib.prefs", "{}");
  });
});

describe("the interface's size", () => {
  afterEach(() => {
    prefs.uiScale = 100;
    prefs.textSize = 28;
  });

  it("is kept from one start to the next; a size out of its range or unknown is the normal one", async () => {
    for (const [saved, size] of [['{"uiScale":130}', 130], ['{"uiScale":500}', 100], ['{"uiScale":"x"}', 100], ["{}", 100]] as const) {
      localStorage.setItem("talib.prefs", saved);
      vi.resetModules();
      expect((await import("./prefs")).prefs.uiScale).toBe(size);
    }
    localStorage.setItem("talib.prefs", "{}");
  });

  it("steps by a tenth between 80% and 150%, and back to 100%", () => {
    scaleUi(1);
    expect(prefs.uiScale).toBe(110);
    for (let i = 0; i < 10; i++) scaleUi(1);
    expect(prefs.uiScale).toBe(150);
    scaleUi(0);
    expect(prefs.uiScale).toBe(100);
    for (let i = 0; i < 10; i++) scaleUi(-1);
    expect(prefs.uiScale).toBe(80);
  });

  it("sizes the root apart from the hadith's text, which keeps its own size in px", () => {
    prefs.uiScale = 130;
    prefs.textSize = 30;
    applyTheme();
    const root = document.documentElement.style;
    expect(root.getPropertyValue("--ui-scale")).toBe("1.3");
    expect(root.getPropertyValue("--reader-size")).toBe("30px");
  });
});

describe("the text's font", () => {
  it("is kept from one start to the next; one no longer offered, or unknown, is the first of the list", async () => {
    const removed = ["Scheherazade New", "Lateef", "Harmattan", "KacstNaskh", "Parastoo", "x"];
    for (const [saved, font] of [["Kitab", "Kitab"], ...removed.map((f) => [f, "Noto Naskh"])]) {
      localStorage.setItem("talib.prefs", JSON.stringify({ textFont: saved }));
      vi.resetModules();
      const { prefs: read, applyTheme: apply } = await import("./prefs");
      expect(read.textFont).toBe(font);
      apply();
      expect(document.documentElement.style.getPropertyValue("--arabic")).toBe(`"${font}"`);
    }
    localStorage.setItem("talib.prefs", "{}");
  });

  it("is the default of now where Amiri was only the default of before; Amiri chosen since is kept", async () => {
    const start = async () => {
      vi.resetModules();
      return import("./prefs");
    };
    // what 0.7.8 kept after the theme alone was changed
    localStorage.setItem("talib.prefs", JSON.stringify({ theme: "dark", textSize: 28, textFont: "Amiri" }));
    const first = await start();
    expect(first.prefs.textFont).toBe("Noto Naskh");
    first.startPrefs();
    first.prefs.textFont = "Amiri";
    await (await import("vue")).nextTick();
    expect((await start()).prefs.textFont).toBe("Amiri");
    localStorage.setItem("talib.prefs", "{}");
  });
});

describe("the theme", () => {
  const start = async (theme?: string) => {
    localStorage.setItem("talib.prefs", JSON.stringify({ theme }));
    vi.resetModules();
    const p = await import("./prefs");
    p.applyTheme();
    return [p.prefs.theme, document.documentElement.dataset.theme];
  };

  it("chosen before stays chosen, the new dark one as the others", async () => {
    for (const theme of ["light", "sepia", "calm", "dark"]) expect(await start(theme)).toEqual([theme, theme]);
    localStorage.setItem("talib.prefs", "{}");
  });

  it("is the system's where none was chosen, or one of a later version, and the system's dark is the dark", async () => {
    const media = globalThis.matchMedia;
    for (const [dark, shown] of [[false, "light"], [true, "dark"]] as const) {
      globalThis.matchMedia = ((q: string) => ({ ...media(q), matches: dark })) as typeof matchMedia;
      for (const kept of [undefined, "auto", "x"]) expect(await start(kept)).toEqual(["auto", shown]);
    }
    globalThis.matchMedia = media;
    localStorage.setItem("talib.prefs", "{}");
  });

  it("is offered from the lightest to the darkest, each with its own name and sign", () => {
    expect(THEMES.map((t) => t.value)).toEqual(["auto", "light", "sepia", "calm", "dark"]);
    expect(new Set(THEMES.map((t) => t.label)).size).toBe(THEMES.length);
    expect(new Set(THEMES.map((t) => t.icon)).size).toBe(THEMES.length);
  });
});
