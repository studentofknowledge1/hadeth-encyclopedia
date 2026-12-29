// «التحقق من التحديثات»: whether a version newer than this one is published, asked of GitHub (its API lets any page read the
// releases). Asked when the person presses the button, and once by itself, on the first start; at no other time. Nothing of
// the person's goes with it: no account, no cookie, no header of ours, not even this version, which is compared here.
import { reactive } from "vue";
import { ANDROID } from "./phone";
import { app } from "./store";

export const RELEASES = "https://api.github.com/repos/studentofknowledge1/hadeth-encyclopedia/releases?per_page=30";
const TIME_LIMIT = 10_000;
/** Set once the first start has asked, whatever came of it. */
export const ASKED = "talib.updateAsked";

/** A piece of a version's changes, shown as text. */
export type Piece = { kind: "heading" | "text"; text: string } | { kind: "list"; items: string[] };
export interface Release {
  version: string;
  /** when it was published, or null */
  day: string | null;
  changes: Piece[];
}

export const update = reactive({
  state: "checking" as "checking" | "latest" | "newer" | "failed",
  /** the versions newer than this one, the newest first */
  newer: [] as Release[],
});

/** The numbers of a version («v1.0.10» or «1.0.10»), or null for a name that is none («data-1», «v2.0.0-beta»). */
export function numbersOf(version: string): number[] | null {
  return /^v?\d+\.\d+\.\d+$/.test(version) ? version.replace("v", "").split(".").map(Number) : null;
}

/** Above 0 when `a` is the newer. */
function compare(a: number[], b: number[]): number {
  const i = a.findIndex((n, at) => n !== b[at]);
  return i < 0 ? 0 : (a[i] as number) - (b[i] as number);
}

/** The changes in a release's notes: what stands between the two marks scripts/release-notes.sh writes. */
export function changesOf(notes: string): Piece[] {
  const between = /<!-- changes -->([\s\S]*?)<!-- \/changes -->/.exec(notes)?.[1] ?? "";
  const pieces: Piece[] = [];
  let open = false; // the line before goes on in this one
  for (const line of between.split("\n").map((l) => l.trim())) {
    const last = pieces.at(-1);
    const [, mark, text] = /^(#+|[-*])\s+(.*)$/.exec(line) ?? [];
    if (line === "") {
      open = false;
    } else if (mark !== undefined && text !== undefined) {
      if (mark.startsWith("#")) pieces.push({ kind: "heading", text });
      else if (last?.kind === "list") last.items.push(text);
      else pieces.push({ kind: "list", items: [text] });
      open = !mark.startsWith("#");
    } else if (open && last?.kind === "list") {
      last.items.push(`${last.items.pop() ?? ""} ${line}`);
    } else if (open && last?.kind === "text") {
      last.text += ` ${line}`;
    } else {
      pieces.push({ kind: "text", text: line });
      open = true;
    }
  }
  return pieces;
}

/** The versions in GitHub's answer that are newer than `installed`, the newest first. Throws for an answer that names no
 *  version at all, or when `installed` is none: that is not «up to date». */
export function newerThan(installed: string, answer: unknown): Release[] {
  const mine = numbersOf(installed);
  if (mine === null || !Array.isArray(answer)) throw new Error("nothing to compare");
  const published = (answer as (Record<string, unknown> | null)[]).flatMap((r) => {
    const numbers = typeof r?.tag_name === "string" ? numbersOf(r.tag_name) : null;
    if (r === null || numbers === null || r.draft === true || r.prerelease === true) return [];
    const day = typeof r.published_at === "string" && !Number.isNaN(Date.parse(r.published_at)) ? r.published_at : null;
    return [{ numbers, version: numbers.join("."), day, changes: typeof r.body === "string" ? changesOf(r.body) : [] }];
  });
  if (published.length === 0) throw new Error("no version published");
  return published
    .filter((r) => compare(r.numbers, mine) > 0)
    .sort((a, b) => compare(b.numbers, a.numbers))
    .map(({ version, day, changes }) => ({ version, day, changes }));
}

async function ask(): Promise<void> {
  update.state = "checking";
  const late = new AbortController();
  const timer = setTimeout(() => late.abort(), TIME_LIMIT);
  try {
    const answer = await fetch(RELEASES, { signal: late.signal, credentials: "omit", referrerPolicy: "no-referrer" });
    if (!answer.ok) throw new Error(String(answer.status));
    update.newer = newerThan(app.status.version, await answer.json());
    update.state = update.newer.length > 0 ? "newer" : "latest";
  } catch {
    update.state = "failed";
  } finally {
    clearTimeout(timer);
  }
}

let asking: Promise<void> | null = null;

/** Asks GitHub; a call while one is under way waits for that one. */
export function checkForUpdates(): Promise<void> {
  return (asking ??= ask().finally(() => (asking = null)));
}

/** The one check nobody asked for: true when it found a newer version. A profile that had it answers false at once. */
export async function checkAtFirstStart(): Promise<boolean> {
  // on Android the store it came from says so, and the first start has asked for the network once
  if (ANDROID) return false;
  try {
    if (localStorage.getItem(ASKED) !== null) return false;
    await checkForUpdates();
    localStorage.setItem(ASKED, "1");
  } catch {
    // no storage to remember it in: it would be asked at every start
    return false;
  }
  return update.state === "newer";
}
