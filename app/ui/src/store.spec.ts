import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Schemas } from "./api";

const get = vi.fn();
const post = vi.fn();
/** What the store asked to be told when a call finds the content damaged. */
let damagedHook: (() => void) | undefined;
vi.mock("./api", async (original) => ({
  ...(await original<typeof import("./api")>()),
  get: (...a: unknown[]) => get(...a),
  post: (...a: unknown[]) => post(...a),
  whenDamaged: (f: (() => void) | undefined) => {
    damagedHook = f;
  },
}));

type Status = Schemas["Status"];
type Setup = Schemas["Setup"];

const noBuild: Setup = { state: "idle", needed: false, step: null, done: 0, total: 0, error: null, room: null };
const open: Status = { version: "1", build: null, content: true, search: true, user: true, search_pending: false, search_error: null, user_error: null, user_newer: false, setup: noBuild, integrity: null };
const integrity = (state: Schemas["IntegrityState"]): Schemas["Integrity"] => ({ state, source_sha256: "98c7", checked_at: state === "ok" ? "2026-12-20T10:00:00Z" : null, error: null });
const building = (done: number): Setup => ({ state: "building", needed: true, step: "content", done, total: 3, error: null, room: null });
/** Before the first-start build: nothing open, a build needed. */
const unbuilt: Status = { ...open, content: false, search: false, setup: { ...building(0), state: "idle" } };
const during = (setup: Setup): Status => ({ ...unbuilt, setup });

/** GET /v1/status answers these in turn (the last one from then on); POST /v1/setup/start a 202. */
function statuses(...list: (Status | Error)[]): void {
  let i = 0;
  get.mockImplementation((path: string) => {
    expect(path).toBe("/v1/status");
    const s = list[Math.min(i++, list.length - 1)];
    return s instanceof Error ? Promise.reject(s) : Promise.resolve(s);
  });
}

const statusCalls = (): number => get.mock.calls.length;

/** The store is one per window: each test gets a fresh one. */
async function freshStore(): Promise<typeof import("./store")> {
  vi.resetModules();
  return import("./store");
}

describe("store.start", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    get.mockReset();
    post.mockReset();
    post.mockResolvedValue(unbuilt);
  });

  it("opens what the environment names, without a first-start build", async () => {
    statuses(open);
    const { app, start } = await freshStore();
    await start();
    expect(post).not.toHaveBeenCalled();
    expect(app.loaded).toBe(true);
    expect(app.status.content).toBe(true);
    expect(app.appError).toBe("");
  });

  it("asks the status again while the API is starting", async () => {
    const { app, start } = await freshStore();
    const { ApiError } = await import("./api"); // the class the fresh store knows
    statuses(new ApiError(503, "starting", "starting"), new ApiError(503, "starting", "starting"), open);
    const started = start();
    await vi.advanceTimersByTimeAsync(200);
    await started;
    expect(app.status.content).toBe(true);
    expect(app.appError).toBe("");
    expect(statusCalls()).toBe(4); // two 503s, the first status, the status the app goes on with
  });

  it("builds at the first start, polling the progress, then shows the data the server opened", async () => {
    statuses(unbuilt, during(building(1)), during(building(2)), during({ ...building(3), state: "done" }), open);
    const { app, start } = await freshStore();
    const started = start();
    await vi.advanceTimersByTimeAsync(0);
    expect(app.loaded).toBe(true); // the Setup screen shows while it builds
    expect(app.setup?.done).toBe(1);
    await vi.advanceTimersByTimeAsync(250);
    expect(app.setup?.done).toBe(2);
    await vi.advanceTimersByTimeAsync(250);
    await started;
    expect(post).toHaveBeenCalledTimes(1);
    expect(post).toHaveBeenCalledWith("/v1/setup/start", {});
    expect(app.setup).toBeNull();
    expect(app.status.content).toBe(true);
  });

  it("stops on a failed build and leaves its error for the Setup screen", async () => {
    statuses(unbuilt, during({ ...building(1), state: "error", error: "check: table x" }));
    const { app, start } = await freshStore();
    await start();
    expect(app.setup?.state).toBe("error");
    expect(app.setup?.error).toBe("check: table x");
    expect(statusCalls()).toBe(2); // the status is not asked again to show the app
  });

  it("builds again when asked after a failed build, then shows the data", async () => {
    statuses(unbuilt, during({ ...building(1), state: "error", error: "io: No space left on device" }));
    const { app, start } = await freshStore();
    await start();
    expect(app.setup?.state).toBe("error");
    // the Setup screen's «إعادة المحاولة» runs the start again
    statuses(unbuilt, during(building(1)), during({ ...building(3), state: "done" }), open);
    const again = start();
    await vi.advanceTimersByTimeAsync(250);
    await again;
    expect(post).toHaveBeenCalledTimes(2);
    expect(app.setup).toBeNull();
    expect(app.status.content).toBe(true);
    expect(app.appError).toBe("");
  });

  it("shows a build whose state cannot be read as failed, not building forever", async () => {
    statuses(unbuilt, new Error("gone"));
    const { app, start } = await freshStore();
    await start();
    expect(app.setup?.state).toBe("error");
    expect(app.setup?.error).toBe("gone");
  });

  it("waits for the index opening in the background and shows why it failed", async () => {
    statuses(
      { ...open, search: false, search_pending: true },
      { ...open, search: false, search_pending: true },
      { ...open, search: false, search_pending: true },
      { ...open, search: false, search_pending: false, search_error: "bad index" },
    );
    const { app, start } = await freshStore();
    await start();
    expect(app.status.search_pending).toBe(true);
    expect(app.appError).toBe("");
    await vi.advanceTimersByTimeAsync(300);
    expect(app.status.search_pending).toBe(true);
    await vi.advanceTimersByTimeAsync(300);
    expect(app.status.search_pending).toBe(false);
    expect(app.appError).toBe("تعذّر فتح فهرس البحث، فالبحث غير متاح، وسائر البرنامج يعمل. (bad index)");
    expect(statusCalls()).toBe(4);
  });

  it("says why user.db did not open, and the app goes on", async () => {
    statuses({ ...open, user: false, user_error: "user.db is damaged" });
    const { app, start } = await freshStore();
    await start();
    expect(app.loaded).toBe(true);
    expect(app.appError).toContain("user.db is damaged");
  });

  it("says once and plainly that a newer version wrote user.db, and reads none of its lists", async () => {
    statuses({ ...open, user: false, user_error: "schema version 9", user_newer: true });
    const { app, start, guarded, ofUser } = await freshStore();
    const { ApiError, USER_NEWER } = await import("./api");
    await start();
    expect(app.appError).toBe(USER_NEWER);
    const read = vi.fn();
    expect(await ofUser(read)).toEqual([]);
    expect(read).not.toHaveBeenCalled();
    const refused = (): Promise<never> => Promise.reject(new ApiError(503, "user_newer", "schema version 9"));
    await guarded(refused);
    expect(app.error).toBe("");
    // the notice closed, a write that is refused says it again
    app.appError = "";
    await guarded(refused);
    expect(app.error).toBe(USER_NEWER);
  });
});

describe("built data found damaged", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    get.mockReset();
    post.mockReset();
  });

  /** The rebuild the API started: the data closed, its build running, then done and checked. */
  const rebuilding = (setup: Setup): Status => ({ ...unbuilt, setup, integrity: integrity("rebuilding") });

  it("follows the check at start and, when it finds the data damaged, the rebuild with its notice, then shows the data", async () => {
    statuses({ ...open, integrity: integrity("checking") }, { ...open, integrity: integrity("checking") }, rebuilding(building(1)), rebuilding(building(1)), rebuilding({ ...building(3), state: "done" }), { ...open, integrity: integrity("ok") });
    const { app, start } = await freshStore();
    await start();
    expect(app.status.integrity?.state).toBe("checking");
    await vi.advanceTimersByTimeAsync(300);
    // found damaged: the setup screen follows the build the API started, never starting one itself
    expect(app.setup?.state).toBe("building");
    expect(app.status.integrity?.state).toBe("rebuilding");
    await vi.advanceTimersByTimeAsync(250);
    await vi.advanceTimersByTimeAsync(250);
    expect(post).not.toHaveBeenCalled();
    expect(app.setup).toBeNull();
    expect(app.status.content).toBe(true);
    expect(app.status.integrity?.state).toBe("ok");
    expect(app.appError).toBe("");
  });

  it("shows the rebuild when a call answers damaged, and clears that call's error when it is done", async () => {
    statuses({ ...open, integrity: integrity("ok") });
    const { app, start, fail } = await freshStore();
    await start();
    statuses(rebuilding(building(2)), rebuilding(building(2)), rebuilding({ ...building(3), state: "done" }), { ...open, integrity: integrity("ok") });
    fail(new Error("البيانات تالفة، جارٍ إعادة تجهيزها."));
    damagedHook?.();
    damagedHook?.(); // a second call answering damaged meanwhile joins it
    await vi.advanceTimersByTimeAsync(0);
    expect(app.setup?.state).toBe("building");
    await vi.advanceTimersByTimeAsync(250);
    expect(app.setup).toBeNull();
    expect(app.error).toBe("");
    expect(app.status.content).toBe(true);
    expect(post).not.toHaveBeenCalled();
  });

  it("only says it when the data is damaged again in the same run", async () => {
    statuses({ ...open, integrity: integrity("ok") });
    const { app, start, UNVERIFIABLE } = await freshStore();
    await start();
    statuses({ ...open, integrity: integrity("unverifiable") });
    damagedHook?.();
    await vi.advanceTimersByTimeAsync(0);
    expect(app.setup).toBeNull();
    expect(app.appError).toBe(UNVERIFIABLE);
    expect(post).not.toHaveBeenCalled();
  });

  it("leaves a rebuild that failed on the setup screen, its retry a build the person asks for", async () => {
    statuses({ ...open, integrity: integrity("checking") }, rebuilding(building(1)), { ...unbuilt, setup: { ...building(1), state: "error", error: "the built data does not match the packed data's record: content.db" }, integrity: integrity("unverifiable") });
    const { app, start } = await freshStore();
    await start();
    await vi.advanceTimersByTimeAsync(300);
    await vi.advanceTimersByTimeAsync(250);
    expect(app.setup?.state).toBe("error");
    expect(app.status.integrity?.state).toBe("unverifiable");
    expect(post).not.toHaveBeenCalled();
  });
});
