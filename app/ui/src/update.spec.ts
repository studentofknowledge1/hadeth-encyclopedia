import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { app } from "./store";
import { ASKED, changesOf, checkAtFirstStart, checkForUpdates, newerThan, numbersOf, RELEASES, update } from "./update";

const NOTES = (changes: string) => `<div dir="rtl">\n\n<!-- changes -->\n${changes}\n<!-- /changes -->\n\n| النظام | الملف |`;
const release = (tag_name: string, more: object = {}) => ({ tag_name, draft: false, prerelease: false, published_at: "2026-12-28T12:11:00Z", body: "", ...more });
const versions = (installed: string, ...tags: string[]) => newerThan(installed, tags.map((t) => release(t))).map((r) => r.version);

describe("the versions published", () => {
  it("are told from the tags that are none", () => {
    expect(numbersOf("v1.0.10")).toEqual([1, 0, 10]);
    expect(numbersOf("1.2.3")).toEqual([1, 2, 3]);
    for (const none of ["data-1", "v1.0", "v1.0.0-beta", "1.0.0.1", ""]) expect(numbersOf(none)).toBeNull();
  });

  it("are compared as numbers, the newest first whatever the order they come in", () => {
    expect(versions("1.0.0", "v1.0.9", "data-1", "v1.0.10", "v1.0.0", "v0.9.9")).toEqual(["1.0.10", "1.0.9"]);
    expect(versions("1.9.9", "v1.10.0", "v2.0.0")).toEqual(["2.0.0", "1.10.0"]);
  });

  it("are none newer for the latest one, or for a build that is not published yet", () => {
    expect(versions("1.0.1", "v1.0.1", "v1.0.0")).toEqual([]);
    expect(versions("1.1.0", "v1.0.9")).toEqual([]);
  });

  it("leave out drafts and trials", () => {
    expect(newerThan("1.0.0", [release("v1.0.0"), release("v1.0.1", { draft: true }), release("v1.0.2", { prerelease: true })])).toEqual([]);
  });

  it("are not taken for «up to date» when the answer names none, or this version is not known", () => {
    for (const answer of [null, {}, { message: "rate limit" }, [], [release("data-1")], [null, 3]]) expect(() => newerThan("1.0.0", answer)).toThrow();
    expect(() => newerThan("", [release("v1.0.0")])).toThrow();
  });

  it("may lack a day and notes", () => {
    expect(newerThan("1.0.0", [{ tag_name: "v1.0.1" }])).toEqual([{ version: "1.0.1", day: null, changes: [] }]);
  });
});

describe("the changes of a version", () => {
  it("are what stands between the marks, as headings, lists and paragraphs", () => {
    expect(changesOf(NOTES("\r\n### البحث\r\n- أسرع\r\n  من قبل\r\n- أوضح\r\n\r\nسطر\r\nوتتمته\r\n\r\nوآخر"))).toEqual([
      { kind: "heading", text: "البحث" },
      { kind: "list", items: ["أسرع من قبل", "أوضح"] },
      { kind: "text", text: "سطر وتتمته" },
      { kind: "text", text: "وآخر" },
    ]);
  });

  it("are none without the marks", () => {
    expect(changesOf("- شيء\n| النظام | الملف |")).toEqual([]);
  });

  // CHANGELOG.md, scripts/release-notes.sh and this window have to agree; and the version being built has its section
  it("are found in the notes that a release gets", () => {
    const { version } = JSON.parse(readFileSync("package.json", "utf8")) as { version: string };
    const notes = execFileSync("../../scripts/release-notes.sh", [version], { encoding: "utf8" });
    const text = JSON.stringify(changesOf(notes));
    expect(changesOf(notes).length).toBeGreaterThan(0);
    expect(notes).toContain("SHA256SUMS");
    expect(text).not.toMatch(/SHA256SUMS|\*\*|<|\|/);
  });
});

describe("the check", () => {
  const fetched = vi.fn();
  const answers = (...tags: string[]) => fetched.mockResolvedValue(new Response(JSON.stringify(tags.map((t) => release(t)))));
  beforeEach(() => {
    vi.stubGlobal("fetch", fetched.mockReset());
    localStorage.removeItem(ASKED);
    app.status.version = "1.0.0";
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("asks the one address the window may ask, with nothing of the person's", async () => {
    answers("v1.0.0");
    await checkForUpdates();
    expect(update.state).toBe("latest");
    expect(fetched).toHaveBeenCalledOnce();
    const [address, how] = fetched.mock.calls[0] as [string, RequestInit];
    expect(address).toBe(RELEASES);
    expect(how).toEqual({ signal: expect.any(AbortSignal), credentials: "omit", referrerPolicy: "no-referrer" });
    const csp = readFileSync("../src-tauri/tauri.conf.json", "utf8");
    expect(/connect-src ([^;"]*)/.exec(csp)?.[1]?.split(" ")).toContain(new URL(RELEASES).origin);
  });

  it("says that it failed for no network, a refusal and an answer that cannot be read, and may be asked again", async () => {
    for (const failure of [
      () => Promise.reject(new TypeError("Load failed")),
      () => Promise.resolve(new Response("[]", { status: 403 })),
      () => Promise.resolve(new Response(JSON.stringify([release("v1.0.0")]), { status: 429 })),
      () => Promise.resolve(new Response("<html>")),
    ]) {
      fetched.mockImplementationOnce(failure);
      await checkForUpdates();
      expect(update.state).toBe("failed");
    }
    answers("v1.0.1");
    await checkForUpdates();
    expect(update.state).toBe("newer");
  });

  it("gives up after ten seconds", async () => {
    vi.useFakeTimers();
    fetched.mockImplementation((_, { signal }: RequestInit) => new Promise((_, no) => signal?.addEventListener("abort", () => no(new Error("aborted")))));
    const asked = checkForUpdates();
    await vi.advanceTimersByTimeAsync(9_900);
    expect(update.state).toBe("checking");
    await vi.advanceTimersByTimeAsync(200);
    await asked;
    expect(update.state).toBe("failed");
  });

  it("is made once by itself, on the first start, whatever comes of it", async () => {
    answers("v1.0.1");
    expect(await checkAtFirstStart()).toBe(true);
    expect(await checkAtFirstStart()).toBe(false);
    expect(fetched).toHaveBeenCalledOnce();
    localStorage.removeItem(ASKED);
    fetched.mockRejectedValue(new TypeError("Load failed"));
    expect(await checkAtFirstStart()).toBe(false);
    expect(await checkAtFirstStart()).toBe(false);
    expect(fetched).toHaveBeenCalledTimes(2);
  });
});
