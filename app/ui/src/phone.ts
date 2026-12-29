// The program on Android, whose window is the system's web view: what is there and nowhere else. The data is not in the
// package: it is fetched once, by the system's own download service (app/src-tauri/src/android.rs), which goes on when the
// program is left; and the Back of the phone is the page's first.
import { isTauri } from "@tauri-apps/api/core";
import { onBackButtonPress } from "@tauri-apps/api/app";
import { ref } from "vue";
import { ANDROID, messageOf, ofWindow } from "./api";
import { card, closeCard } from "./narratorCard";
import { closeRefCard, refCard } from "./refCard";
import { back, moveTabs } from "./router";
import { app } from "./store";
import { closeTermCard, termCard } from "./termCard";
import { canBack, closeTab, HOME, showTab, tabs } from "./tabs";

export { ANDROID };

/** How the fetching of the data's archive stands (`GET /window/fetch`). */
export interface Fetch {
  state: "none" | "running" | "waiting" | "failed" | "here";
  done: number;
  total: number;
  /** why it waits (`wifi`, `network`) or failed, or that it is copied from a file (`copy`) */
  why: string | null;
  /** the free bytes that the rest of the archive and what is made of it need, and what there is */
  needed: number;
  free: number;
}

/** The archive while it is not here: the first screen shows it (FetchScreen.vue). */
export const fetching = ref<Fetch | null>(null);

const pause = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** Asks how it stands, now. */
export async function look(): Promise<Fetch> {
  let now: Fetch;
  try {
    now = await ofWindow<Fetch>("/window/fetch", {}, "GET");
  } catch (e) {
    now = { state: "failed", done: 0, total: 0, why: messageOf(e), needed: 0, free: 0 };
  }
  fetching.value = now;
  return now;
}

/** Until the archive is here, fetched or copied, as the person asks on the first screen. */
export async function untilHere(): Promise<void> {
  while ((await look()).state !== "here") await pause(700);
  fetching.value = null;
}

/** Begins it (`metered`: on a network paid by the amount too), stops it, or takes it from a file the person has. */
export async function fetchData(what: "start" | "stop" | "choose", metered = false): Promise<void> {
  await ofWindow(`/window/fetch/${what}`, what === "start" ? { metered } : {});
  await look();
}

let light: WakeLockSentinel | undefined;
const lit = async (): Promise<void> => {
  light = await navigator.wakeLock.request("screen").catch(() => undefined);
};
const again = (): void => {
  if (document.visibilityState === "visible") void lit();
};

/** The screen stays on while the content is made ready: Android puts a program that is not seen to sleep. It lets go of the
 *  screen by itself when the program is left, and takes it again when it is back. */
export async function awake(on: boolean): Promise<void> {
  if (!ANDROID) return;
  if (on) {
    document.addEventListener("visibilitychange", again);
    await lit();
  } else {
    document.removeEventListener("visibilitychange", again);
    await light?.release();
  }
}

/** Prints the page as it is styled for paper: Android's web view knows no `window.print`, the program asks the system's
 *  print service, whose window shows the pages first. */
export function printPage(): void {
  if (ANDROID) void ofWindow("/window/print").catch((e: unknown) => (app.error = messageOf(e)));
  else window.print();
}

/** The window's event that the printing is over: Android tells `afterprint` of each preview, and is over when the page is back
 *  from the print service's window. */
export const PRINTED = ANDROID ? "focus" : "afterprint";

/** The phone's Back: what is open over the page closes; else a step back in the tab; else the tab closes and the one it was
 *  opened from shows. False when there is nothing of these, and the program is left. */
export function stepOut(): boolean {
  const dialog = [...document.querySelectorAll<HTMLDialogElement>("dialog[open]")].at(-1);
  if (dialog) {
    dialog.close();
    return true;
  }
  if (termCard.term !== null) {
    closeTermCard();
    return true;
  }
  if (card.id !== null) {
    closeCard();
    return true;
  }
  if (refCard.place !== null) {
    closeRefCard();
    return true;
  }
  const over = [...document.querySelectorAll<HTMLElement>("[popover]")].filter((e) => e.matches(":popover-open")).at(-1);
  if (over) {
    over.hidePopover();
    return true;
  }
  if (canBack()) {
    back();
    return true;
  }
  if (tabs.active === HOME) return false;
  const from = tabs.list.filter((t) => t.id !== tabs.active).sort((a, b) => b.used - a.used)[0];
  moveTabs(() => {
    closeTab(tabs.active);
    if (from) showTab(from.id);
  });
  return true;
}

/** Hears the phone's Back; when there is nothing to step out of, the program goes behind the others, as it is. */
export function hearBack(): void {
  if (!ANDROID || !isTauri()) return;
  void onBackButtonPress(() => {
    if (!stepOut()) void ofWindow("/window/leave");
  });
}
