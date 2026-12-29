// The only way to the app: the `/v1` API (crates/talib-api), typed by its OpenAPI description (openapi.ts, generated
// from crates/talib-api/openapi.json by `npm run api:types`). In the app the calls go through the `talib://` scheme
// (app/src-tauri/src/lib.rs); in a browser to `/v1` on the page's own origin.
import { convertFileSrc, invoke, isTauri } from "@tauri-apps/api/core";
import type { components, paths } from "./openapi";

/** The program on Android, whose window is the system's web view (phone.ts). */
export const ANDROID = /\bAndroid\b/.test(navigator.userAgent);

/** The shapes of the API's answers and requests. */
export type Schemas = components["schemas"];

/** An answer other than 2xx: the API's `{error, message}`; `unreachable` when there was no answer at all. */
export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
  }
}

/** user.db was written by a newer version: nothing of it is lost, and this version does not open it. */
export const USER_NEWER = "بياناتك (التعليقات والتصنيفات والمجالات) كتبها إصدار أحدث من هذا البرنامج، وهي محفوظة لم ينقص منها شيء. حدّث البرنامج لتراها.";

/** The message a person can read, from anything a call can reject with. */
export function messageOf(e: unknown): string {
  if (e instanceof ApiError) {
    const known: Record<string, string> = {
      starting: "التطبيق يبدأ. أعد المحاولة بعد لحظات.",
      no_content: "لم يُجهَّز محتوى الموسوعة بعد.",
      setup: "تعذّر تجهيز محتوى الموسوعة.",
      no_search: "فهرس البحث غير جاهز بعد، وهو يُجهَّز في الخلفية. أعد المحاولة بعد لحظات.",
      user: "تعذّر فتح بياناتك الشخصية (التعليقات والمجالات).",
      content: "تعذّرت قراءة قاعدة المحتوى.",
      damaged: "البيانات تالفة، جارٍ إعادة تجهيزها.",
      search: "تعذّر إتمام البحث.",
      not_found: "لم يوجد المطلوب.",
      bad_request: "الطلب غير صالح.",
      conflict: "تعذّر إجراء التغيير.",
      name_taken: "الاسم مستعمل؛ اختر اسمًا آخر.",
      cycle: "لا يوضع تصنيف تحت نفسه ولا تحت تصنيف من داخله.",
      internal: "حدث خطأ داخلي في التطبيق.",
    };
    // `user` is 503 when user.db is not open, 500 when a read or a write of it failed
    // the person can do something about it, and the reason in English adds nothing
    if (e.code === "user_newer") return USER_NEWER;
    const text = e.code === "user" && e.status !== 503 ? "تعذّر حفظ بياناتك الشخصية (التعليقات والمجالات) أو قراءتها." : known[e.code];
    return text === undefined ? e.message : `${text} (${e.message})`;
  }
  return e instanceof Error ? e.message : String(e);
}

/** A record that may be missing: null for a 404 `not_found`, any other error as it is. */
export async function orNull<T>(answer: Promise<T>): Promise<T | null> {
  try {
    return await answer;
  } catch (e) {
    if (e instanceof ApiError && e.code === "not_found") return null;
    throw e;
  }
}

/** Where the API is: the scheme's origin in the app (`talib://localhost`, `http://talib.localhost` on Windows), the
 * page's own origin in a browser. */
function apiBase(): string {
  return isTauri() ? convertFileSrc("", "talib").replace(/\/$/, "") : "";
}

let base: string | undefined;

/** Sets the API's origin (tests). */
export function setBase(origin: string | undefined): void {
  base = origin;
}

type Method = "get" | "post";
type Op<P extends keyof paths, M extends Method> = paths[P] extends { [K in M]: infer O } ? O : never;
type PathOf<M extends Method> = { [P in keyof paths]: [Op<P, M>] extends [never] ? never : P }[keyof paths];
/** The path or query parameters of an operation (`{}` when it has none). */
type In<O, K extends "path" | "query"> = O extends { parameters: { [k in K]: infer A } } ? A : O extends { parameters: { [k in K]?: infer A } } ? ([NonNullable<A>] extends [never] ? object : NonNullable<A>) : object;
export type Params<P extends keyof paths, M extends Method = "get"> = In<Op<P, M>, "path"> & In<Op<P, M>, "query">;
type Json<R> = R extends { content: { "application/json": infer T } } ? T : never;
/** An operation's answer: its 200, 201 or 202. */
export type Answer<P extends keyof paths, M extends Method = "get"> =
  Op<P, M> extends { responses: infer R } ? (R extends { 200: infer A } ? Json<A> : R extends { 201: infer A } ? Json<A> : R extends { 202: infer A } ? Json<A> : never) : never;
type Body<P extends keyof paths> = Op<P, "post"> extends { requestBody: { content: { "application/json": infer B } } } ? B : never;
/** The parameters as an argument: optional when every one of them is. */
type ParamArg<P extends keyof paths> = object extends Params<P> ? [params?: Params<P>] : [params: Params<P>];

/** The URL of a route: `{name}` in the path replaced by its value, the other values as the query (unset ones left
 * out). */
export function url(path: string, params: Record<string, unknown> = {}): string {
  const query = new URLSearchParams();
  const filled = path.replace(/\{(\w+)\}/g, (_, k: string) => encodeURIComponent(String(params[k])));
  for (const [k, v] of Object.entries(params)) {
    if (v !== null && v !== undefined && !path.includes(`{${k}}`)) query.set(k, String(v));
  }
  const q = query.toString();
  return `${(base ??= apiBase())}${filled}${q ? `?${q}` : ""}`;
}

let onDamaged: (() => void) | undefined;

/** What to do when a call finds the content damaged (503 `damaged`): the store shows the rebuild the API started. */
export function whenDamaged(f: (() => void) | undefined): void {
  onDamaged = f;
}

/** The answer to a request. Android's web view hands the scheme a request without its body, so a POST goes to the same
 *  routes by the program's one command (`post` in app/src-tauri/src/lib.rs). */
async function answerTo(target: string, init?: RequestInit): Promise<Response> {
  if (!(ANDROID && isTauri() && init?.method === "POST")) return fetch(target, init);
  const { pathname, search } = new URL(target);
  const [status, text] = await invoke<[number, string]>("post", { path: pathname + search, body: init.body ?? "" });
  return new Response(text, { status });
}

async function send<T>(target: string, init?: RequestInit): Promise<T> {
  // no answer at all (the browser's own words, as "Failed to fetch"): `unreachable`
  const r = await answerTo(target, init).catch((e: unknown) => {
    throw new ApiError(0, "unreachable", e instanceof Error ? e.message : String(e));
  });
  if (!r.ok) {
    const body = (await r.json().catch(() => ({}))) as Partial<Schemas["ErrorBody"]>;
    if (body.error === "damaged") onDamaged?.();
    throw new ApiError(r.status, body.error ?? "http", body.message ?? r.statusText);
  }
  return (await r.json()) as T;
}

/** A GET of the API: `get("/v1/nodes/{id}", { id })`. */
export function get<P extends PathOf<"get">>(path: P, ...[params]: ParamArg<P>): Promise<Answer<P>> {
  return send(url(path, params as Record<string, unknown> | undefined));
}

/** A POST of the API, its body as JSON. */
export function post<P extends PathOf<"post">>(path: P, body: Body<P>): Promise<Answer<P, "post">> {
  return send(url(path), { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
}

/** Saves a text as a file where the person says, in the system's own dialog (app/src-tauri/src/lib.rs, the window's
 *  alone); where it was saved, null when they closed the dialog. */
export async function saveFile(name: string, text: string): Promise<string | null> {
  const r = await send<{ path: string | null }>(url("/window/save", { name }), { method: "POST", headers: { "Content-Type": "application/json" }, body: text });
  return r.path;
}

/** What the window alone may ask of the program (app/src-tauri/src), not the API's other callers. */
export function ofWindow<T>(path: string, params: Record<string, unknown> = {}, method: "GET" | "POST" = "POST"): Promise<T> {
  return send(url(path, params), { method });
}
