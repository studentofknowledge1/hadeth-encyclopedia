// What every screen shares: whether the databases are open, and the last error to show.
import { reactive } from "vue";
import { ApiError, get, messageOf, post, whenDamaged, type Schemas } from "./api";
import { ANDROID, awake, untilHere } from "./phone";

type Status = Schemas["Status"];
type Setup = Schemas["Setup"];

/** Nothing open yet, no build. */
export const NOTHING_OPEN: Status = {
  version: "",
  build: null,
  content: false,
  search: false,
  search_pending: false,
  search_error: null,
  user: false,
  user_error: null,
  user_newer: false,
  setup: { state: "idle", needed: false, step: null, done: 0, total: 0, error: null, room: null },
  integrity: null,
};

/** The built data still differs from its record after this run's rebuild: said, not built again. */
export const UNVERIFIABLE = "تعذّر التحقق من البيانات: لا تطابق المصدر حتى بعد إعادة تجهيزها. أعد تشغيل البرنامج، فإن تكرر ذلك فقد يكون القرص معطوبًا.";

export const app = reactive({
  status: { ...NOTHING_OPEN },
  error: "",
  /** An error of the app (its data, the index), not of a screen: it stays until the person closes it. */
  appError: "",
  loaded: false,
  /** The first-start build, while it runs (or why it failed). */
  setup: null as Setup | null,
});

export function fail(e: unknown, ofTheApp = false): void {
  if (ofTheApp) app.appError = messageOf(e);
  // said already, over every screen
  else if (messageOf(e) !== app.appError) app.error = messageOf(e);
}

/** A screen's error is done with: another screen is shown, the person asks again, or closes it. */
export function clearError(): void {
  app.error = "";
}

const pause = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

export async function refreshStatus(): Promise<void> {
  try {
    app.status = await get("/v1/status");
  } catch (e) {
    fail(e, true);
  }
}

/** The status at start: asked again while the app is still setting up its API (503 `starting`). */
async function firstStatus(): Promise<Status> {
  for (;;) {
    try {
      return await get("/v1/status");
    } catch (e) {
      if (!(e instanceof ApiError && e.code === "starting")) throw e;
    }
    await pause(100);
  }
}

/** At start: the app opens what the environment names or the data built at the first start; the first start builds
 * the data first, then the app opens it by itself. */
export async function start(): Promise<void> {
  try {
    const status = await firstStatus();
    app.status.integrity = status.integrity;
    if (!status.content && status.setup.needed) {
      app.loaded = true;
      const begun = status.setup.state === "building";
      if (ANDROID && !begun) {
        app.setup = null;
        await untilHere();
      }
      await runSetup(!begun);
      if (app.setup?.state !== "done") return;
      app.setup = null;
    }
  } catch (e) {
    fail(e, true);
  }
  await refreshStatus();
  if (app.status.user_error) fail(new ApiError(503, app.status.user_newer ? "user_newer" : "user", app.status.user_error), true);
  app.loaded = true;
  void waitForSearch();
  void waitForCheck();
}

/** The first start: builds the shipped data (or follows the build the API started, `start` false), showing its
 * progress, until it is done or failed. */
async function runSetup(start = true): Promise<void> {
  if (start) await post("/v1/setup/start", {});
  void awake(true);
  for (;;) {
    try {
      const status = await get("/v1/status");
      app.setup = status.setup;
      app.status.integrity = status.integrity;
    } catch (e) {
      // the build's state cannot be read: shown as failed, not as building forever
      app.setup = { state: "error", needed: true, step: null, done: 0, total: 0, error: messageOf(e), room: null };
    }
    if (app.setup.state !== "building") break;
    await pause(250);
  }
  void awake(false);
}

/** The built data is checked in the background at start: look again until the check is over; found damaged, it is
 * being built again. */
async function waitForCheck(): Promise<void> {
  while (app.status.integrity?.state === "checking") {
    await pause(300);
    await refreshStatus();
  }
  await damagedData();
}

let recovering = false;

/** Runs `work` unless a recovery already runs (two calls answering damaged at once make one). */
async function recovery(work: () => Promise<void>): Promise<void> {
  if (recovering) return;
  recovering = true;
  try {
    await work();
  } finally {
    recovering = false;
  }
}

/** The API found the built data damaged (its check, or a read): it closed it and builds it again at once, which the
 * setup screen shows with its notice, and the screens come back when it is done; damaged again in this run, it is
 * only said. */
async function followRebuild(): Promise<void> {
  const state = app.status.integrity?.state;
  if (state === "unverifiable") fail(new Error(UNVERIFIABLE), true);
  if (state !== "rebuilding" && state !== "mismatch") return;
  app.setup = app.status.setup;
  // the API started the build: followed, not started again
  await runSetup(false);
  if (app.setup?.state !== "done") return;
  app.setup = null;
  // the error of the read that found the damage is over with it
  clearError();
  await refreshStatus();
  void waitForSearch();
}

const damagedData = (): Promise<void> => recovery(followRebuild);

/** A call answered 503 `damaged`: the status says what the API does about it. */
const onDamaged = (): Promise<void> =>
  recovery(async () => {
    await refreshStatus();
    await followRebuild();
  });

whenDamaged(() => void onDamaged());

/** The index opens in the background: look again until it is ready (or failed). */
async function waitForSearch(): Promise<void> {
  while (app.status.search_pending) {
    await pause(300);
    await refreshStatus();
  }
  // the rest of the app works without the index: said in the person's words, the server's after them
  if (app.status.search_error) fail(new Error(`تعذّر فتح فهرس البحث، فالبحث غير متاح، وسائر البرنامج يعمل. (${app.status.search_error})`), true);
}

/** A list of the user's data that a page shows beside its own content. With a user.db of a newer version there is none to
 *  read: that is said at the start and on the comments' own page, not again on every text. */
export async function ofUser<T>(read: () => Promise<T[]>): Promise<T[]> {
  return app.status.user_newer ? [] : ((await guarded(read)) ?? []);
}

/** Runs a screen's loading and shows its error instead of throwing (`undefined` then). The error stays shown while
 * other calls run (several load side by side); it goes with the screen (App) or the next thing the person asks. */
export async function guarded<T>(work: () => Promise<T>): Promise<T | undefined> {
  try {
    return await work();
  } catch (e) {
    fail(e);
    return undefined;
  }
}
