import { beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "./api";
import { type Backup, backupNow, fileName, NOT_A_BACKUP, readBackup, restoreBackup, restored, undoRestore } from "./backup";
import { prefs } from "./prefs";
import { recent } from "./readingPlace";
import { recentNarrators } from "./recentNarrators";
import { pastSearches } from "./searchHistory";
import { readOptions } from "./searchOptions";

const post = vi.fn();
const data = { categories: [], comments: [], scopes: [], settings: {}, import_log: [], saved_at: null, window: null };
vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  get: () => Promise.resolve(data),
  post: (path: string, body: unknown) => post(path, body),
}));

const PLACE = { id: 6, number: "6", title: "كلام", book: "صحيح البخاري", bookId: 1 };
const PARTS = {
  "talib.prefs": JSON.stringify({ theme: "sepia", textSize: 32, uiScale: 120 }),
  "talib.recent": JSON.stringify([PLACE]),
  "talib.searches": JSON.stringify([{ text: "الصلاة", mode: "exact", combine: "nearest", misspell: true }]),
  "talib.searchOptions": JSON.stringify({ mode: "root", v: 2 }),
  "talib.narrators": JSON.stringify([{ id: 3, name: "الأعمش" }]),
};

describe("the backup of the user's data", () => {
  beforeEach(() => {
    localStorage.clear();
    restored.value = null;
    post.mockReset().mockImplementation((path: string) => Promise.resolve(path === "/v1/user/keep" ? { path: "/d/backups/x.json" } : data));
  });

  it("holds what the window keeps, and its restore shows it at once; «تراجع» puts back what was", async () => {
    for (const [k, v] of Object.entries(PARTS)) localStorage.setItem(k, v);
    localStorage.setItem("talib.test.digits", "latin");
    const b = readBackup(JSON.stringify(await backupNow()));
    expect(b.window).toEqual(PARTS);
    localStorage.clear();
    await restoreBackup(b);
    expect([prefs.theme, prefs.textSize, prefs.uiScale]).toEqual(["sepia", 32, 120]);
    expect(recent.items).toEqual([PLACE]);
    expect(pastSearches.items.map((p) => p.text)).toEqual(["الصلاة"]);
    expect(recentNarrators.items.map((n) => n.id)).toEqual([3]);
    expect(readOptions().mode).toBe("root");
    // the present data were written down before they were replaced
    expect(post.mock.calls.map(([path]) => path)).toEqual(["/v1/user/keep", "/v1/user/restore"]);
    await undoRestore();
    expect(recent.items).toEqual([]);
    expect(pastSearches.items).toEqual([]);
    expect(restored.value).toEqual({ kept: "/d/backups/x.json", before: null });
  });

  it("leaves the window's own as it is when the backup has none of it", async () => {
    localStorage.setItem("talib.recent", PARTS["talib.recent"]);
    await restoreBackup(readBackup(JSON.stringify({ categories: [], comments: [], scopes: [] })));
    expect(localStorage.getItem("talib.recent")).toBe(PARTS["talib.recent"]);
  });

  it("refuses a file that is no backup, before the restore or as the API refuses it", async () => {
    for (const text of ["", "{", "null", "[]", '{"categories": []}']) expect(() => readBackup(text)).toThrow(NOT_A_BACKUP);
    localStorage.setItem("talib.recent", PARTS["talib.recent"]);
    post.mockImplementation((path: string) => (path === "/v1/user/keep" ? Promise.resolve({ path: "x" }) : Promise.reject(new ApiError(409, "conflict", "FOREIGN KEY"))));
    await expect(restoreBackup({ ...data, window: {} } as Backup)).rejects.toThrow(NOT_A_BACKUP);
    expect(localStorage.getItem("talib.recent")).toBe(PARTS["talib.recent"]);
    expect(restored.value).toBeNull();
  });

  it("restores nothing when the present data could not be kept first", async () => {
    post.mockRejectedValue(new ApiError(500, "internal", "disk full"));
    await expect(restoreBackup({ ...data, window: {} } as Backup)).rejects.toThrow("disk full");
    expect(post.mock.calls.map(([path]) => path)).toEqual(["/v1/user/keep"]);
  });

  it("names the file by the day", () => {
    expect(fileName(new Date(2026, 0, 5, 23))).toBe("talib-backup-2026-01-05.json");
  });
});
