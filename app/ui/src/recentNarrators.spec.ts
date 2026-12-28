import { beforeEach, describe, expect, it } from "vitest";
import { forgetNarrators, keepNarrator, recentNarrators } from "./recentNarrators";

describe("recentNarrators", () => {
  beforeEach(() => forgetNarrators());

  it("keeps the narrators opened, the last first, each once, eight at most", () => {
    keepNarrator({ id: 1, name: "أبو بكر" });
    keepNarrator({ id: 2, name: "عمر" });
    keepNarrator({ id: 1, name: "أبو بكر الصديق" });
    expect(recentNarrators.items).toEqual([{ id: 1, name: "أبو بكر الصديق" }, { id: 2, name: "عمر" }]);
    for (let i = 10; i < 20; i++) keepNarrator({ id: i, name: `راو ${i}` });
    expect(recentNarrators.items).toHaveLength(8);
    expect(recentNarrators.items[0]?.id).toBe(19);
  });

  it("keeps them in the webview's storage, from one start to the next; a nameless one is not kept", async () => {
    keepNarrator({ id: 5, name: "  الأعمش ", died: "148" });
    keepNarrator({ id: 6, name: " " });
    expect(JSON.parse(localStorage.getItem("talib.narrators") ?? "[]")).toEqual([{ id: 5, name: "الأعمش", died: "148" }]);
    const { vi } = await import("vitest");
    vi.resetModules();
    const again = await import("./recentNarrators");
    expect(again.recentNarrators.items).toEqual([{ id: 5, name: "الأعمش", died: "148" }]);
  });

  it("drops what it cannot read from the storage", async () => {
    const { vi } = await import("vitest");
    localStorage.setItem("talib.narrators", JSON.stringify([{ id: 3, name: "عثمان" }, { id: "x" }, null, "y"]));
    vi.resetModules();
    expect((await import("./recentNarrators")).recentNarrators.items).toEqual([{ id: 3, name: "عثمان" }]);
    localStorage.setItem("talib.narrators", "{not json");
    vi.resetModules();
    expect((await import("./recentNarrators")).recentNarrators.items).toEqual([]);
  });
});
